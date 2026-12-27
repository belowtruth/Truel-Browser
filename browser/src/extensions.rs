use crate::{*,com::*,win::*,model::*};
use std::{process::{Command,Stdio},os::windows::process::CommandExt,ptr::null_mut,path::Path};
impl App{
 pub unsafe fn prepare(&mut self,v:&View){
   let Some(p)=v.profile()else{return};
   self.profile=Some(p);
   self.privacy();
   self.list();
   if self.prefs.auto {
      self.prefs.auto=false;
      self.prefs.save();
      if !test_mode(){self.fetch()}
   }
 }
 pub unsafe fn privacy(&self){
    if let Some(p)=self.profile.as_ref().and_then(|p|p.query(0xb188e659_5685_4e05_bdba_fc640e0f1992)){
       p.set(14,if self.prefs.strict{3}else{2});
       trace(&format!("tracking {}",p.number(13)));
    }
 }
 unsafe fn profile7(&self)->Option<Com>{self.profile.as_ref()?.query(0x7b4c7906_a1aa_4cb4_b723_db09f813d541)}
 pub unsafe fn list(&self){
    if let Some(p)=self.profile7(){
      let cb=callback(0xfce16a1c_f107_4601_8b75_fc4940ae25d0,|hr,ptr|{
         let mut list=Vec::new();
         if hr as i32>=0&&!ptr.is_null(){
           for i in 0..number(ptr,3){
              let mut raw=null_mut();let hr=call!(ptr,4,i32=>i,*mut Raw=>&mut raw);
              if let Some(v)=Com::owned(hr,raw){
                 if !matches!(v.text(4).as_str(),"Microsoft Clipboard Extension"|"Microsoft Edge PDF Viewer"){list.push(v);}
              }
           }
         }
         queue(Event::Extensions(list))
      });call!(p.0,23,Raw=>cb.0);
    }
 }
 pub unsafe fn add_ext(&self,path:&Path){
    let Some(p)=self.profile7()else{self.notice("Actualizá WebView2 para usar extensiones.");return};
    let cb=callback(0xdf1aab27_82b9_4ab6_aae8_017a49398c14,move|hr,obj|{
      trace(&format!("Extensión: {:08X}",hr as i32));
      if hr as i32>=0&&!obj.is_null(){
         queue(Event::Notice(format!("Se instaló {}.",read(obj,4))));
      }else{queue(Event::Notice(format!("WebView2 rechazó la extensión ({:08X}).",hr as i32)))}
      queue(Event::Command("list".into()));
    });
    let hr=call!(p.0,22,*const u16=>wide(&path.to_string_lossy()).as_ptr(),Raw=>cb.0);
    if hr<0{self.notice(&format!("No se pudo abrir esa carpeta ({hr:08X})."))}
 }
 pub unsafe fn edit_ext(&self,id:&str,remove:bool){
   let Some(ext)=self.extensions.iter().find(|e|e.text(3)==id)else{return};
   let cb=done(if remove{0x8e41909a_9b18_4bb1_8cdf_930f467a50be}else{0x30c186ce_7fad_421f_a3bc_a8eaf071ddb8},|hr|{
     if hr<0{queue(Event::Notice("No se pudo modificar la extensión.".into()))}queue(Event::Command("list".into()));
   });
   if remove{
     if dialog(&format!("¿Quitar {} del perfil de Truel?",clean(&ext.text(4))),true){call!(ext.0,5,Raw=>cb.0);}
   }else{call!(ext.0,7,i32=>(ext.number(6)==0)as i32,Raw=>cb.0);}
 }
 pub unsafe fn erase(&mut self){
   if !dialog("¿Borrar las cookies, la caché y el historial del perfil? Se cerrarán tus sesiones en los sitios. Tus favoritos se conservan.",true){return}
   self.prefs.history.clear();self.closed.clear();self.prefs.save();
   if let Some(p)=self.profile.as_ref().and_then(|v|v.query(0xfa740d4b_5eae_4344_a8ad_74be31925397)){
     let cb=done(0xe9710a06_1d1d_49b2_8234_226f35846ae5,|hr|queue(Event::Notice(if hr>=0{"Datos del perfil borrados."}else{"No se pudieron borrar todos los datos."}.into())));
     if call!(p.0,12,Raw=>cb.0)<0{self.notice("No se pudieron borrar los datos de WebView2.")}
   }
 }
 pub fn fetch(&mut self){
    if self.downloading||self.profile.is_none(){return}
    self.downloading=true;
    let dir=self.prefs.root.clone();
    std::thread::spawn(move||{
       let ok=unpack(&dir).is_ok();
       unsafe{PostMessageW(main_hwnd(),FETCH,ok as usize,0);}
    });
 }
}

// Unmodified upstream Chromium bundle. The ZIP is compiled into the executable.
// Only unpack the pinned asset, never a file selected by a web page.
const UBOL:&[u8]=include_bytes!("../assets/ubol.zip");
fn unpack(root:&Path)->std::io::Result<()>{
 use std::io::Write;
 let target=root.join("ubol");
 if target.join("manifest.json").is_file() && target.join("dashboard.html").is_file(){
    return Ok(())
 }
 let tmp=root.join(format!("ubol-stage-{}",std::process::id()));
 fs::create_dir(&tmp)?;
 let result=(||{
    let path=tmp.join("extension.zip");
    let folder=tmp.join("extracted");
    fs::create_dir(&folder)?;
    let mut f=fs::File::create_new(&path)?;
    f.write_all(UBOL)?;
    drop(f);
    let tar=Path::new(&std::env::var_os("SystemRoot").unwrap_or("C:\\Windows".into())).join(r"System32\tar.exe");
    let status=Command::new(tar).current_dir(&tmp).args(["-xf","extension.zip","-C","extracted"])
        .creation_flags(0x08000000).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status()?;
    if !status.success()||!folder.join("manifest.json").is_file()||!folder.join("dashboard.html").is_file(){
        return Err(std::io::Error::other("No se pudo extraer la extensión"))
    }
    fs::rename(folder,&target)
 })();
 let _=fs::remove_dir_all(tmp);
 result
}
#[cfg(test)]
#[test]
fn packaged_extension(){
 let root=std::env::temp_dir().join(format!("truel-package-{}",std::process::id()));
 fs::create_dir(&root).unwrap();
 unpack(&root).unwrap();
 let m=fs::read_to_string(root.join("ubol/manifest.json")).unwrap();
 assert!(m.contains("declarative_net_request") && m.contains("2026.1223.54"));
 assert!(root.join("ubol/rulesets/main/easylist.json").is_file());
 assert!(root.join("ubol/LICENSE.txt").is_file());
 fs::remove_dir_all(root).unwrap();
}
