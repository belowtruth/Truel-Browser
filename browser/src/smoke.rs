//! Optional integration exercise, debug builds only. Uses its own local profile.
use super::*;
use std::sync::atomic::AtomicU32;
static TIMER:AtomicU32=AtomicU32::new(0);
unsafe fn js(web:&Com,code:&str){
 let cb=callback(0x49511172_cc67_4bca_9923_137112f4c4cc, |_,p|{
  if p.is_null(){return}
  let w=p as *const u16;let mut n=0;while *w.add(n)!=0 && n<512{n+=1}
  trace(&String::from_utf16_lossy(std::slice::from_raw_parts(w,n)));
 });
 call!(web.0,29,*const u16=>wide(code).as_ptr(),Raw=>cb.0);
}
pub unsafe fn tick(app:&mut App){
 let t=TIMER.fetch_add(1,Ordering::Relaxed);
 if t>33{app.command("quit");return}
 if !app.ready {return}
 let shell=&app.shell.as_ref().unwrap().web;
 match t{
  5=>{js(shell,"[document.title,document.getElementById('clock').textContent,document.querySelectorAll('.tab').length]");snap(shell,"home");}
  7=>js(shell,"document.querySelector('[data-do=\"new\"]').click()"),
  8=>js(shell,"document.querySelector('[data-do=\"panel appearance\"]').click()"),
  9=>{snap(shell,"theme");js(shell,"[document.querySelectorAll('.tab').length,document.querySelector('aside').hidden]");}
  10=>js(shell,"document.querySelector('[data-do=\"panel none\"]').click()"),
  11=>if let Some(port)=option_env!("TRUEL_HTTP_TEST_PORT"){app.command(&format!("go http://127.0.0.1:{port}/"))},
  15=>{if let Some(v)=app.current(){js(&v.web,"[document.title,typeof window.chrome?.webview]");snap(&v.web,"visit");}trace(&format!("título: {}",app.active().title));}
  16=>if app.current().is_some(){app.command("go http://127.0.0.1:38761/second.html")},
  18=>{trace(&format!("atrás disponible: {}",app.active().back));app.command("back")}
  20=>{trace(&format!("adelante disponible: {}",app.active().fwd));app.command("forward")}
  22=>{trace(&format!("título: {}",app.active().title));app.command("close")}
  23=>{trace(&format!("pestañas: {}",app.tabs.len()));app.command("panel extensions")}
  24=>{snap(shell,"extensions");trace(&format!("filtro: {}",app.count));}
  25=>app.command("quit"),
  _=>{}
 }
 app.state();
}
pub unsafe fn step(_: &mut App,s:&str){trace(s)}
#[link(name="shlwapi")]
extern "system"{fn SHCreateStreamOnFileEx(path:*const u16,mode:u32,attr:u32,create:i32,template:Raw,out:*mut Raw)->i32;}
unsafe fn snap(web:&Com,name:&str){
 let path=PathBuf::from(std::env::var_os("TRUEL_TEST_DIR").unwrap()).join(format!("{name}.png"));
 let mut raw=std::ptr::null_mut();
 let hr=SHCreateStreamOnFileEx(wide(&path.to_string_lossy()).as_ptr(),0x1011,0,1,std::ptr::null_mut(),&mut raw);
 if let Some(s)=Com::owned(hr,raw){
  let cb=done(0x697e05e9_3d8f_45fa_96f4_8ffe1ededaf5,|hr|trace(&format!("captura {hr:X}")));
  call!(web.0,30,i32=>0,Raw=>s.0,Raw=>cb.0);
 }
}

