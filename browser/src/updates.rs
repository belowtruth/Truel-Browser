//! Truel Windows x64 update channel. Only normal windows may use it.
//! Both HTTPS locations are fixed. The manifest cannot specify a URL or command.
use crate::{model::Prefs, win::{post, wide}};
use std::{
    fs::{self, File}, io::{self, Write},
    os::windows::{ffi::OsStrExt, fs::OpenOptionsExt, io::AsRawHandle},
    path::Path, ptr::{null, null_mut},
    sync::{mpsc, Arc, Mutex, atomic::{AtomicBool, Ordering}}, time::Duration,
};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const FINISHED: u32 = 0x8033;
static INSTALLING: Mutex<()> = Mutex::new(());
const LIMIT: usize = 64 * 1024 * 1024;
const INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);
const RETRY: &str = "No se pudo verificar la actualización. Podés volver a intentarlo.";
const INSTALL_ERROR: &str = "Windows no permitió el reemplazo. Descargá la versión nueva desde el sitio de Truel.";

pub fn show_notes(p: &Prefs) -> bool {
    !p.private && fs::read_to_string(p.root.join("novedades.txt"))
        .map_or(true, |s| s.trim() != VERSION)
}
pub fn seen(p: &Prefs) {
    if !p.private { let _ = fs::write(p.root.join("novedades.txt"), VERSION); }
}
fn due(p: &Prefs) -> bool {
    !p.private && p.updates && fs::metadata(p.root.join("ultima-consulta.txt"))
        .and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok())
        .is_none_or(|age| age >= INTERVAL)
}

#[derive(Default)]
pub struct Updates {
    pub message: String,
    pub installed: bool,
    worker: Option<mpsc::Receiver<Outcome>>,
    cancelled: Arc<AtomicBool>,
}
enum Outcome { Current, Installed(String), Failed(&'static str) }
impl Updates {
    pub fn busy(&self) -> bool { self.worker.is_some() }
    pub fn start(&mut self, p: &Prefs, manual: bool) {
        if p.private || self.busy() || self.installed || (!manual && !due(p)) { return }
        if cfg!(debug_assertions) {
            self.message = "Las compilaciones de prueba no se actualizan.".into();
            return
        }
        let (tx,rx) = mpsc::channel();
        self.cancelled = Arc::new(AtomicBool::new(false));
        let cancel = self.cancelled.clone();
        let root = p.root.clone();
        self.message = "Buscando actualizaciones…".into();
        self.worker = Some(rx);
        std::thread::spawn(move || {
            let result = run(&cancel).unwrap_or_else(Outcome::Failed);
            if !cancel.load(Ordering::Acquire) && matches!(result, Outcome::Current | Outcome::Installed(_)) {
                let _ = fs::write(root.join("ultima-consulta.txt"), VERSION);
            }
            let _ = tx.send(result);
            post(FINISHED);
        });
    }
    pub fn cancel(&self) { self.cancelled.store(true, Ordering::Release); }
    pub fn shutdown(&self) {
        self.cancel();
        // Don't exit halfway through a file replacement. No network I/O under this lock.
        drop(INSTALLING.lock().unwrap_or_else(|e| e.into_inner()));
    }
    pub fn finish(&mut self) -> bool {
        let Some(rx) = &self.worker else { return false };
        let Ok(result) = rx.try_recv() else { return false };
        self.worker = None;
        self.message = match result {
            Outcome::Installed(v) => {
                self.installed = true;
                format!("Truel {v} está listo. Cerrá y volvé a abrir el navegador.")
            }
            _ if self.cancelled.load(Ordering::Acquire) => "Actualización cancelada.".into(),
            Outcome::Current => "Tenés la última versión.".into(),
            Outcome::Failed(s) => s.into(),
        };
        self.installed
    }
}

fn version(s: &str) -> Option<[u16;3]> {
    let mut fields = s.split('.');
    let mut parts = [0;3];
    for part in &mut parts {
        let value = fields.next()?;
        *part = value.parse().ok()?;
        if value != part.to_string() { return None }
    }
    fields.next().is_none().then_some(parts)
}
struct Manifest<'a> { tag: &'a str, size: usize, digest: &'a str }
impl<'a> Manifest<'a> {
    fn parse(text: &'a str) -> Option<Self> {
        let fields: Vec<_> = text.split_ascii_whitespace().collect();
        let ["truel-windows-x64", tag, len, digest] = fields.as_slice() else { return None };
        version(tag)?;
        let size = len.parse().ok()?;
        if !(1024..=LIMIT).contains(&size) || digest.len()!=64 ||
           !digest.bytes().all(|c| c.is_ascii_hexdigit()) { return None }
        Some(Self { tag, size, digest })
    }
    fn matches(&self, exe: &[u8]) -> bool {
        if exe.len()!=self.size || !exe.starts_with(b"MZ") || exe.len()<64 { return false }
        let offset = u32::from_le_bytes(exe[60..64].try_into().unwrap()) as usize;
        exe.get(offset..offset+6)==Some(b"PE\0\0\x64\x86") &&
            sha256(exe).is_some_and(|d| d.eq_ignore_ascii_case(self.digest))
    }
}
fn run(cancel: &AtomicBool) -> Result<Outcome, &'static str> {
    let raw = get("raw.githubusercontent.com","/belowtruth/Truel-Browser/refs/heads/main/downloads/update.txt",256).ok_or(RETRY)?;
    let m = Manifest::parse(std::str::from_utf8(&raw).map_err(|_|RETRY)?).ok_or(RETRY)?;
    if version(m.tag).ok_or(RETRY)? <= version(VERSION).ok_or(RETRY)? { return Ok(Outcome::Current) }
    if cancel.load(Ordering::Acquire) { return Err(RETRY) }
    let bytes = get("belowtruth.github.io","/Truel-Browser/downloads/Truel.exe",m.size).ok_or(RETRY)?;
    if !m.matches(&bytes) || cancel.load(Ordering::Acquire) { return Err(RETRY) }
    let _lock = INSTALLING.lock().map_err(|_|INSTALL_ERROR)?;
    if cancel.load(Ordering::Acquire) { return Err(RETRY) }
    let current = std::env::current_exe().map_err(|_| INSTALL_ERROR)?;
    replace(&current, &bytes, cancel).map_err(|_|INSTALL_ERROR)?;
    Ok(Outcome::Installed(m.tag.into()))
}

type Handle = *mut std::ffi::c_void;
#[link(name="bcrypt")]
extern "system" {
    fn BCryptHash(alg:usize,secret:*const u8,secret_len:u32,input:*const u8,len:u32,output:*mut u8,out_len:u32)->i32;
}
fn sha256(input:&[u8]) -> Option<String> {
    let mut out = [0u8;32];
    let len = u32::try_from(input.len()).ok()?;
    // BCRYPT_SHA256_ALG_HANDLE, Windows 10 or later.
    if unsafe { BCryptHash(0x41,null(),0,input.as_ptr(),len,out.as_mut_ptr(),32) }<0 { return None }
    Some(out.iter().map(|b|format!("{b:02x}")).collect())
}

#[link(name="winhttp")]
extern "system" {
    fn WinHttpOpen(agent:*const u16,access:u32,proxy:*const u16,bypass:*const u16,flags:u32)->Handle;
    fn WinHttpSetTimeouts(session:Handle,resolve:i32,connect:i32,send:i32,receive:i32)->i32;
    fn WinHttpConnect(session:Handle,server:*const u16,port:u16,reserved:u32)->Handle;
    fn WinHttpOpenRequest(conn:Handle,method:*const u16,path:*const u16,version:*const u16,referer:*const u16,accept:*const *const u16,flags:u32)->Handle;
    fn WinHttpSetOption(request:Handle,option:u32,value:*const u32,len:u32)->i32;
    fn WinHttpSendRequest(request:Handle,headers:*const u16,n:u32,body:Handle,len:u32,total:u32,context:usize)->i32;
    fn WinHttpReceiveResponse(request:Handle,reserved:Handle)->i32;
    fn WinHttpQueryHeaders(request:Handle,info:u32,name:*const u16,buf:*mut u32,len:*mut u32,index:*mut u32)->i32;
    fn WinHttpReadData(request:Handle,data:*mut u8,len:u32,read:*mut u32)->i32;
    fn WinHttpCloseHandle(handle:Handle)->i32;
}
struct Http(Handle);
impl Http {
    fn new(h:Handle)->Option<Self>{ if h.is_null(){None}else{Some(Self(h))} }
}
impl Drop for Http {
    fn drop(&mut self){ unsafe{WinHttpCloseHandle(self.0);} }
}
fn get(host:&str,path:&str,max:usize)->Option<Vec<u8>> {
    // Windows TLS validation. No browser profile, authentication, cookies or redirects.
    unsafe {
        let session=Http::new(WinHttpOpen(wide("Truel Update").as_ptr(),4,null(),null(),0))?;
        if WinHttpSetTimeouts(session.0,5000,5000,10000,20000)==0{return None}
        let conn=Http::new(WinHttpConnect(session.0,wide(host).as_ptr(),443,0))?;
        let req=Http::new(WinHttpOpenRequest(conn.0,wide("GET").as_ptr(),wide(path).as_ptr(),
            null(),null(),null(),0x00800000))?;
        let mut code=0;
        let mut size=4;
        if WinHttpSetOption(req.0,63,&7,4)==0 ||
           WinHttpSendRequest(req.0,null(),0,null_mut(),0,0,0)==0 ||
           WinHttpReceiveResponse(req.0,null_mut())==0 ||
           WinHttpQueryHeaders(req.0,0x20000000|19,null(),&mut code,&mut size,null_mut())==0 ||
           code!=200 {return None}
        let mut result=Vec::new();
        let mut buf=[0u8;32768];
        loop {
            let mut count=0u32;
            if WinHttpReadData(req.0,buf.as_mut_ptr(),buf.len() as u32,&mut count)==0{return None}
            if count==0{return Some(result)}
            if result.len()+count as usize>max{return None}
            result.extend_from_slice(&buf[..count as usize]);
        }
    }
}

#[link(name="kernel32")]
extern "system" {
    fn MoveFileW(from:*const u16,to:*const u16)->i32;
    fn SetFileInformationByHandle(file:Handle,class:u32,info:*mut u8,len:u32)->i32;
}
fn move_new(from:&Path,to:&Path) -> io::Result<()> {
    let src:Vec<_>=from.as_os_str().encode_wide().chain([0]).collect();
    let dst:Vec<_>=to.as_os_str().encode_wide().chain([0]).collect();
    if unsafe{MoveFileW(src.as_ptr(),dst.as_ptr())}==0{return Err(io::Error::last_os_error())}
    Ok(())
}
fn replace(current:&Path, bytes:&[u8], cancel:&AtomicBool) -> io::Result<()> {
    if !current.is_absolute() || !current.symlink_metadata()?.is_file() {
        return Err(io::Error::other("Invalid target"))
    }
    let temp=current.with_extension(format!("{}.update",std::process::id()));
    // Keep exclusive access to the new file until the rename succeeds.
    let mut f=File::options().create_new(true).write(true).share_mode(0)
        .access_mode(0x40000000 | 0x00010000).open(&temp)?;
    let result=(||{
        f.write_all(bytes)?;
        f.sync_all()?;
        let name:Vec<u16>=current.as_os_str().encode_wide().collect();
        // FILE_RENAME_INFO on Windows x64, no overwrite. FileName starts at byte 20.
        let len=20+2*name.len();
        let mut info=vec![0u64;len.div_ceil(8)];
        let buf=unsafe{std::slice::from_raw_parts_mut(info.as_mut_ptr().cast::<u8>(),len)};
        buf[16..20].copy_from_slice(&((name.len()*2) as u32).to_ne_bytes());
        for (i,c) in name.iter().enumerate(){buf[20+i*2..22+i*2].copy_from_slice(&c.to_ne_bytes());}
        if cancel.load(Ordering::Acquire){return Err(io::Error::other("Cancelled"))}
        // Windows allows a running executable to be renamed. Preserve a backup.
        let backup=current.with_extension(format!("exe.v{VERSION}.bak"));
        move_new(current,&backup)?;
        if unsafe{SetFileInformationByHandle(f.as_raw_handle(),3,buf.as_mut_ptr(),len as u32)}==0 {
            let err=io::Error::last_os_error();
            move_new(&backup,current)?;
            return Err(err)
        }
        Ok(())
    })();
    drop(f);
    if result.is_err(){let _=fs::remove_file(temp);}
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::private::Session;
    fn scratch() -> Session { Session::new(&std::env::temp_dir()).unwrap() }

    #[test]
    fn migration_and_release_notes() {
        let s=scratch();
        let path=s.path.clone();
        fs::write(path.join("preferencias.txt"),"theme\tPapel\nremember\ttrue\nauto\tfalse\n").unwrap();
        let mut p=Prefs::load(path.clone());
        assert!(show_notes(&p) && due(&p));
        seen(&p);
        assert!(!show_notes(&p));
        fs::write(path.join("novedades.txt"),"0.1.0").unwrap();
        assert!(show_notes(&p));
        fs::write(path.join("ultima-consulta.txt"),VERSION).unwrap();
        assert!(!due(&p));
        p.set("updates","false");
        p.save();
        let restored=Prefs::load(path);
        assert!(restored.remember && restored.theme=="Papel" && !restored.auto && !restored.updates);
    }
    #[test]
    fn no_private_updates(){
        let s=scratch();
        let p=Prefs::isolated(s.path.clone());
        let mut u=Updates::default();
        u.start(&p,true);
        assert!(!u.busy() && u.message.is_empty() && !show_notes(&p) && !due(&p));
        seen(&p);assert!(!s.path.join("novedades.txt").exists());
    }
    #[test]
    fn version_order_and_channel_input(){
        assert!(version("0.10.0")>version("0.9.1"));
        for bad in ["v1.2.3","-1.0.0","1.0.0-beta","1.0.0/other","1.0","01.0.0","1.0.65536"] {
            assert!(version(bad).is_none());
        }
        let sum="c".repeat(64);
        for data in [
            format!("other 1.0.0 10000 {sum}"),
            format!("truel-windows-x64 1.0.0 99999999 {sum}"),
            format!("truel-windows-x64 1.0.0 10000 {sum} https://example.invalid"),
            "truel-windows-x64 1.0.0 10000 partial".into()
        ] { assert!(Manifest::parse(&data).is_none()); }
    }
    #[test]
    fn windows_sha256_and_integrity(){
        assert_eq!(sha256(b"abc").unwrap(),"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        let mut exe=fs::read(std::env::current_exe().unwrap()).unwrap();
        let text=format!("truel-windows-x64 1.2.3 {} {}\n",exe.len(),sha256(&exe).unwrap());
        let m=Manifest::parse(&text).unwrap();
        assert!(m.matches(&exe));
        exe[666]^=1;assert!(!m.matches(&exe));assert!(!m.matches(&exe[..1024]));
    }
    #[test]
    fn backup_and_cancel(){
        let s=scratch();
        let file=s.path.join("Truel.exe");
        fs::write(&file,b"first version").unwrap();
        assert!(replace(&file,b"next version",&AtomicBool::new(true)).is_err());
        assert_eq!(fs::read(&file).unwrap(),b"first version");
        replace(&file,b"next version",&AtomicBool::new(false)).unwrap();
        assert_eq!(fs::read(&file).unwrap(),b"next version");
        assert_eq!(fs::read(file.with_extension(format!("exe.v{VERSION}.bak"))).unwrap(),b"first version");
    }
    #[test]
    fn never_overwrite_a_backup(){
        let s=scratch();
        let file=s.path.join("Truel.exe");
        let backup=file.with_extension(format!("exe.v{VERSION}.bak"));
        fs::write(&file,b"current").unwrap();
        fs::write(&backup,b"previous").unwrap();
        assert!(replace(&file,b"new",&AtomicBool::new(false)).is_err());
        assert_eq!(fs::read(file).unwrap(),b"current");
        assert_eq!(fs::read(backup).unwrap(),b"previous");
    }
}
