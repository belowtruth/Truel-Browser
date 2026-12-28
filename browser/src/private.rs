//! One process and one fresh WebView2 environment per private window.
use super::*;
use std::{io, path::Path, sync::OnceLock, time::Duration};
static PRIVATE: OnceLock<bool> = OnceLock::new();
pub fn set_mode(active:bool) { PRIVATE.set(active).unwrap(); }
pub fn enabled()->bool { PRIVATE.get().copied().unwrap_or(false) }

pub fn allowed(cmd:&str,arg:&str)->bool {
    match cmd {
        "panel"=>matches!(arg,"menu"|"none"|"privacy"),
        "ready"|"new"|"private"|"go"|"address"|"select"|"next"|"prev"|"index"|
        "close"|"move"|"back"|"forward"|"reload"|"stop"|"min"|"max"|"quit"|"escape"|"fullscreen"=>true,
        _=>false,
    }
}

#[link(name="ole32")]
extern "system" { fn CoCreateGuid(guid:*mut u128)->i32; }
pub struct Session {pub path:PathBuf}
impl Session {
    pub fn new(parent:&Path)->io::Result<Self>{
        let mut id=0u128;
        if !parent.is_absolute() || unsafe{CoCreateGuid(&mut id)}<0 {
            return Err(io::Error::other("private session"))
        }
        let path=parent.join(format!("Truel-{id:032x}"));
        fs::create_dir(&path)?;
        let s=Self{path};
        let profile=s.path.join("Motor/EBWebView/WV2Profile_privado");
        fs::create_dir_all(&profile)?;
        fs::write(profile.join("Preferences"),r#"{"profile":{"default_content_setting_values":{"cookies":2,"automatic_downloads":2,"file_system_write_guard":2,"notifications":2,"geolocation":2,"media_stream_camera":2,"media_stream_mic":2},"cookie_controls_mode":1},"credentials_enable_service":false,"autofill":{"profile_enabled":false,"credit_card_enabled":false},"spellcheck":{"use_spelling_service":false},"enable_referrers":false,"net":{"network_prediction_options":2}}"#)?;
        let test=s.path.join("Check");
        fs::create_dir(&test)?;
        fs::write(test.join("index.html"),"<html><head><title>Truel check</title><link rel=icon href=data:,></head></html>")?;
        Ok(s)
    }
}
impl Drop for Session {
    fn drop(&mut self){
        for _ in 0..80 {
            match fs::remove_dir_all(&self.path) {
                Ok(())=>return,
                Err(e) if e.kind()==io::ErrorKind::NotFound=>return,
                _=>std::thread::sleep(Duration::from_millis(100))
            }
        }
        if !test_mode(){dialog("Windows no pudo eliminar por completo la carpeta temporal de esta ventana privada.",false);}
    }
}

pub const FAILED:&str="No se pudieron verificar las protecciones de la ventana privada. Actualizá WebView2. Truel no abrirá tus búsquedas en el perfil normal.";
pub const PROBE:u64=u64::MAX;
const CHECK_HOST:&str="truel-check.invalid";
const CHECK_URL:&str="https://truel-check.invalid/index.html";

#[link(name="kernel32")]
extern "system" {
    fn OpenProcess(access:u32,inherit:i32,pid:u32)->H;
    fn WaitForSingleObject(handle:H,millis:u32)->u32;
    fn CloseHandle(handle:H)->i32;
}
pub unsafe fn process(view:&View)->Option<H>{
    let id=view.web.number(37) as u32;
    let h=OpenProcess(0x00100000,0,id); // SYNCHRONIZE only
    (h!=0).then_some(h)
}
pub unsafe fn wait_for_exit(h:H){
    WaitForSingleObject(h,6000);
    CloseHandle(h);
}
pub unsafe fn matches_folder(env:&Com,root:&Path)->bool{
    let Some(e)=env.query(0x43c22296_3bbd_43a4_9c00_5c0df6dd29a2) else{return false};
    let path=e.text(15);
    matches!((fs::canonicalize(root.join("Motor")),fs::canonicalize(path)),(Ok(a),Ok(b)) if a==b)
}

// Chromium preferences can change. Test a local virtual HTTPS origin before
// displaying the UI. Never use a user URL or a network request for this check.
pub unsafe fn probe(ctrl:Com,root:&Path)->Option<View>{
    let web=ctrl.get(25)?;
    let view=View{ctrl,web};
    let p=view.profile()?;
    if p.number(4)!=1 || !p.text(3).eq_ignore_ascii_case("Privado"){return None}
    view.ctrl.set(4,0);
    let mapping=view.web.query(0xa0d6df20_3b92_416d_aa0c_437a9c727857)?;
    let folder=wide(root.join("Check").to_str()?);
    if call!(mapping.0,71,*const u16=>wide(CHECK_HOST).as_ptr(),*const u16=>folder.as_ptr(),i32=>0)<0{return None}
    view.web.listen(15,0xd33a35bf_1c49_4f98_93ab_006e0533fe1c,|w,a|{
        if number(a,3)!=1 || read(w,4)!=CHECK_URL {queue(Event::Checked(false));return}
        let js=r#"(() => {
          if (document.title !== 'Truel check' || !isSecureContext) return false;
          document.cookie = 'truelcheck=1; Path=/; Secure; SameSite=Strict';
          if (document.cookie !== '') return false;
          try { localStorage.setItem('check','1'); return false; }
          catch(e) { return e.name === 'SecurityError'; }
        })()"#;
        let cb=callback(0x49511172_cc67_4bca_9923_137112f4c4cc,|hr,out|{
            let answer=wide("true");
            let ok=hr as i32>=0 && !out.is_null() && answer.iter().enumerate().all(|(i,c)|*out.cast::<u16>().add(i)==*c);
            queue(Event::Checked(ok))
        });
        if call!(w,29,*const u16=>wide(js).as_ptr(),Raw=>cb.0)<0 {queue(Event::Checked(false))}
    })?;
    if view.web.put_text(5,CHECK_URL)<0{return None}
    Some(view)
}

pub fn secure(url:&str)->bool{
    url.get(..8).is_some_and(|s|s.eq_ignore_ascii_case("https://")) && http(url)
}

pub unsafe fn prepare_page(ctrl:Com,id:u64){
    if let Some(web)=ctrl.get(25) {
        let cb=callback(0xb99369f3_9b11_47b5_bc6f_8e7895fcea17,move|hr,_|{
            queue(Event::Ready(id,hr as i32,if hr as i32>=0{Some(ctrl.clone())}else{None}))
        });
        let js=wide(include_str!("../ui/private.js"));
        if call!(web.0,27,*const u16=>js.as_ptr(),Raw=>cb.0)>=0{return}
    }
    queue(Event::Ready(id,-1,None))
}
fn require(hr:i32)->Option<()>{
    if hr<0{trace(&format!("protección no disponible: {hr:X}"));None}else{Some(())}
}
pub unsafe fn protect(web:&Com,settings:&Com,profile:&Com,shell:bool)->Option<()>{
    let strict=profile.query(0xb188e659_5685_4e05_bdba_fc640e0f1992)?;
    require(strict.set(14,3))?;
    if strict.number(13)!=3{return None}
    for slot in [8,10,12,14,16]{require(settings.set(slot,0))?}
    let autofill=settings.query(0xcb56846c_4168_4d53_b04f_03b6d6796ff2)?;
    require(autofill.set(26,0))?;
    require(autofill.set(28,0))?;
    require(settings.query(0xfdb5ab74_af33_4854_84f0_0a631deb5eba)?.set(24,0))?;
    require(settings.query(0x488dc902_35ef_42d2_bc7d_94b65c4bc49c)?.set(34,3))?;
    // DownloadStarting and SaveAsUIShowing are independent events.
    web.query(0x20d02d59_6df2_42dc_bd06_f98a694b1302)?.listen(75,0xefedc989_c396_41ca_83f7_07f845a55724,|_,a|{
        call!(a,5,i32=>1);call!(a,9,i32=>1);
        queue(Event::Notice("Descarga bloqueada en la ventana privada.".into()));
    })?;
    web.query(0xb5a86092_df50_5b4f_a17b_6c8f8b40b771)?.listen(128,0x6baa177e_3a2e_5ccf_9a13_fad676cd0522,|_,a|{
        call!(a,4,i32=>1);call!(a,6,i32=>1);
        queue(Event::Notice("Guardar archivos está desactivado.".into()));
    })?;
    if shell{return Some(())}
    web.listen(23,0x15e1c6a3_c72a_4df3_91d7_d097fbec6bfd,|_,a|{
        if let Some(v)=Com::retain(a).query(0xe61670bc_3dce_4177_86d2_c629ae3cb6ac){v.set(12,0);}
        call!(a,7,i32=>2);
    })?;
    // Refuse external applications, OS credentials, client certificates and invalid TLS.
    web.query(0x7a626017_28be_49b2_b865_3ba2b3522d90)?.listen(117,0x74f712e0_8165_43a9_a13f_0cce597e75df,|_,a|{call!(a,7,i32=>1);})?;
    web.query(0xb1690564_6f5a_4983_8e48_31d1143fecdb)?.listen(96,0x58b4d6c2_18d4_497e_b39b_9a96533fa278,|_,a|{call!(a,7,i32=>1);})?;
    web.query(0xbedb11b8_d63c_11eb_b8bc_0242ac130003)?.listen(77,0xd7175ba2_bcc3_11eb_8529_0242ac130003,|_,a|{call!(a,11,i32=>1);call!(a,13,i32=>1);})?;
    web.query(0x6daa4f10_4a90_4753_8898_77c5df534165)?.listen(106,0x969b3a26_d85e_4795_8199_fef57344da22,|_,a|{call!(a,7,i32=>1);})?;
    if let Some(v)=web.query(0x00fbe33b_8c07_517c_aa23_0ddd4b5f6fa0){
        v.listen(133,0xe24ff05a_1db5_59d9_89f3_3c864268db4a,|_,a|{call!(a,4,i32=>1);})?;
    }
    web.listen(17,0xe79908bf_2d5d_4968_83db_263fea2c1da3,|_,a|{
        let url=read(a,3);
        if !secure(&url) && !matches!(url.as_str(),"about:blank"|"about:srcdoc"){call!(a,8,i32=>1);}
    })?;
    Some(())
}

pub unsafe fn filter(web:&Com,env:Com)->Option<()>{
    let w=web.query(0xdb75dfc7_a857_4632_a398_6969dde26c0a)?;
    require(call!(w.0,123,*const u16=>wide("*").as_ptr(),i32=>0,u32=>7))?;
    web.listen(55,0xab00b74c_15f1_4646_80e8_e76341d25d71,move|_,a|{
        if let Some(request)=Com::retain(a).get(3){
            let url=request.text(3);
            if !http(&url) && !url.starts_with("file:"){return}
            if secure(&url) && !blocked(&url) {
                if let Some(h)=request.get(9){
                    h.put_text(7,"Cookie");
                    h.put_text(7,"Referer");
                    call!(h.0,6,*const u16=>wide("Sec-GPC").as_ptr(),*const u16=>wide("1").as_ptr());
                    return
                }
            }
        }
        let mut resp=std::ptr::null_mut();
        let hr=call!(env.0,4,Raw=>std::ptr::null_mut(),i32=>403,*const u16=>wide("Blocked").as_ptr(),*const u16=>wide("Content-Type: text/plain\r\nCache-Control: no-store").as_ptr(),*mut Raw=>&mut resp);
        if let Some(r)=Com::owned(hr,resp){call!(a,5,Raw=>r.0);queue(Event::Blocked);}
    })
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn private_commands(){
        for cmd in ["pref","erase","fav","folder","downloads","reopen","install","tools","ubol","notes-seen","check-updates"] {
            assert!(!allowed(cmd,""));
        }
        for panel in ["history","favorites","extensions","changes","downloads"] {assert!(!allowed("panel",panel))}
        assert!(allowed("panel","privacy"));
        assert!(allowed("go","https://example.org/"));
    }
    #[test]
    fn https_only(){
        for u in ["http://localhost","file:///test","https:///bad","blob:https://example.org/a","https://?","javascript:alert(1)"] {assert!(!secure(u))}
        assert!(secure("HTTPS://example.org/"));
    }
    #[test]
    fn isolated_preferences(){
        let s=Session::new(&std::env::temp_dir()).unwrap();
        let mut p=Prefs::isolated(s.path.clone());
        p.set("remember","true");p.set("updates","true");p.set("filter","false");p.save();
        assert!(p.filter && !p.remember && !p.updates && !p.auto);
        assert!(!s.path.join("preferencias.txt").exists());
    }
    #[test]
    fn separate_cleanup(){
        let one=Session::new(&std::env::temp_dir()).unwrap();
        let two=Session::new(&std::env::temp_dir()).unwrap();
        let path=one.path.clone();drop(one);
        assert!(!path.exists());assert!(two.path.exists());
    }
}
