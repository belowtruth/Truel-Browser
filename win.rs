#![allow(non_snake_case)]
use std::{ptr::null_mut,mem::zeroed,ffi::c_void,path::PathBuf,sync::atomic::{AtomicIsize,Ordering}};
pub type H=isize;
pub fn wide(s:&str)->Vec<u16>{s.encode_utf16().chain(Some(0)).collect()}
#[repr(C)]
#[derive(Default,Debug,Clone,Copy)]
pub struct Rect{pub left:i32,pub top:i32,pub right:i32,pub bottom:i32}
#[repr(C)]
pub struct Msg{hwnd:H,pub msg:u32,pub w:usize,l:isize,time:u32,pt:[i32;2],private:u32}
#[repr(C)]
struct Class{style:u32,proc:unsafe extern "system" fn(H,u32,usize,isize)->isize,cls:i32,wnd:i32,instance:H,icon:H,cursor:H,brush:H,menu:*const u16,name:*const u16}
#[repr(C)]
struct Ofn{size:u32,owner:H,instance:H,filter:*const u16,custom:H,mc:u32,index:u32,file:*mut u16,len:u32,titlebuf:H,tlen:u32,dir:H,title:*const u16,flags:u32,offset:u16,ext:u16,def:H,data:H,hook:H,template:H,res:H,r:u32,flags2:u32}
#[link(name="comdlg32")]extern "system"{fn GetOpenFileNameW(o:*mut Ofn)->i32;}
#[link(name="user32")]extern "system" {
 fn SetProcessDpiAwarenessContext(id:H)->i32;
 fn RegisterClassW(c:*const Class)->u16;
 fn CreateWindowExW(ex:u32,cls:*const u16,title:*const u16,style:u32,x:i32,y:i32,w:i32,h:i32,parent:H,menu:H,inst:H,data:H)->H;
 fn LoadIconW(h:H,s:usize)->H;
 fn LoadCursorW(h:H,s:usize)->H;
 fn GetSystemMetrics(i:i32)->i32;
 fn GetSystemMetricsForDpi(i:i32,d:u32)->i32;
 pub fn GetDpiForWindow(h:H)->u32;
 pub fn IsZoomed(h:H)->i32;
 pub fn IsIconic(h:H)->i32;
 fn GetClientRect(h:H,r:*mut Rect)->i32;
 fn GetWindowRect(h:H,r:*mut Rect)->i32;
 pub fn SetWindowPos(h:H,after:H,x:i32,y:i32,w:i32,ht:i32,flags:u32)->i32;
 pub fn ShowWindow(h:H,x:i32)->i32;
 pub fn SetWindowTextW(h:H,str:*const u16)->i32;
 pub fn DestroyWindow(h:H)->i32;
 pub fn GetMessageW(m:*mut Msg,h:H,min:u32,max:u32)->i32;
 pub fn TranslateMessage(m:*const Msg)->i32;
 pub fn DispatchMessageW(m:*const Msg)->isize;
 fn DefWindowProcW(h:H,msg:u32,w:usize,l:isize)->isize;
 fn PostQuitMessage(c:i32);
 pub fn PostMessageW(h:H,msg:u32,w:usize,l:isize)->i32;
 pub fn GetKeyState(key:i32)->i16;
 pub fn MessageBoxW(h:H,body:*const u16,title:*const u16,style:u32)->i32;
 pub fn SetTimer(h:H,id:usize,interval:u32,cb:H)->usize;
 pub fn KillTimer(h:H,id:usize)->i32;
 fn GetWindowLongW(h:H,index:i32)->i32;
 fn SetWindowLongW(h:H,index:i32,new:i32)->i32;
 fn MonitorFromWindow(h:H,flags:u32)->H;
 fn GetMonitorInfoW(h:H,info:*mut i32)->i32;
}
#[link(name="kernel32")] extern "system" {
 fn GetModuleHandleW(n:H)->H;
 pub fn LoadLibraryExW(path:*const u16,file:H,flags:u32)->H;
 pub fn GetProcAddress(module:H,name:*const u8)->*const c_void;
 fn CreateMutexW(a:H,owner:i32,name:*const u16)->H;
 fn GetLastError()->u32;
}
#[link(name="ole32")] extern "system"{
 pub fn OleInitialize(p:H)->i32;
 pub fn OleUninitialize();
 pub fn CoTaskMemAlloc(n:usize)->*mut u16;
 pub fn CoTaskMemFree(p:*mut u16);
}
#[link(name="dwmapi")] extern "system"{fn DwmSetWindowAttribute(h:H,attr:u32,val:*const i32,size:u32)->i32;}
pub static MAIN: AtomicIsize=AtomicIsize::new(0);
pub const WAKE:u32=0x8030;
pub const RESIZE:u32=0x8031;
pub const FETCH:u32=0x8032;
pub fn main_hwnd()->H{ MAIN.load(Ordering::Relaxed) }
pub fn post(m:u32){ unsafe{PostMessageW(main_hwnd(),m,0,0);} }
pub fn dialog(msg:&str,ask:bool)->bool{unsafe{MessageBoxW(main_hwnd(),wide(msg).as_ptr(),wide("Truel").as_ptr(),if ask{0x134}else{0x30})==6}}
pub fn manifest()->Option<PathBuf>{unsafe{
 let mut o:Ofn=zeroed();let mut buf=vec![0u16;32768];
 let f=wide("Extensión de Chromium\0manifest.json\0");
 let t=wide("Elegí el manifest.json de una extensión descomprimida");
 o.size=size_of::<Ofn>() as u32;o.owner=main_hwnd();o.filter=f.as_ptr();o.title=t.as_ptr();o.file=buf.as_mut_ptr();o.len=buf.len() as u32;o.flags=0x80000|0x1000|0x800|8;
 if GetOpenFileNameW(&mut o)==0{return None}
 let file=PathBuf::from(String::from_utf16_lossy(&buf[..buf.iter().position(|x|*x==0)?]));
 if !file.file_name()?.to_str()?.eq_ignore_ascii_case("manifest.json"){return None}
 Some(file.parent()?.to_path_buf())
}}
pub fn client(h:H)->Rect{let mut r=Rect::default();unsafe{GetClientRect(h,&mut r);}r}
pub fn dpi(h:H)->i32{unsafe{GetDpiForWindow(h).max(96) as i32}}
pub fn scale(v:i32)->i32{(v*dpi(main_hwnd())+48)/96}
pub fn once()->bool{unsafe{CreateMutexW(0,0,wide(r"Local\TruelBrowser-Minimal-1").as_ptr())==0||GetLastError()!=183}}
const STYLE:i32=0x00cf0000|0x02000000;
pub struct Full{bounds:Rect,style:i32,max:bool}
pub unsafe fn fullscreen(saved:&mut Option<Full>,enter:bool){
 let h=main_hwnd(); let mut r:Rect=zeroed();
 if enter && saved.is_none(){
    let max=IsZoomed(h)!=0;
    if max{ShowWindow(h,9);}
    GetWindowRect(h,&mut r);
    *saved=Some(Full{bounds:r,style:GetWindowLongW(h,-16),max});
    let mut info=[0i32;10];info[0]=40;
    GetMonitorInfoW(MonitorFromWindow(h,2),info.as_mut_ptr());
    SetWindowLongW(h,-16,GetWindowLongW(h,-16)&!0xcf0000);
    SetWindowPos(h,0,info[1],info[2],info[3]-info[1],info[4]-info[2],0x34);
 }else if !enter{
    if let Some(s)=saved.take(){
       r=s.bounds;
       SetWindowLongW(h,-16,s.style);
       SetWindowPos(h,0,r.left,r.top,r.right-r.left,r.bottom-r.top,0x34);
       if s.max{ShowWindow(h,3);}
    }
 }
 post(RESIZE);
}
unsafe extern "system" fn wndproc(h:H,m:u32,w:usize,l:isize)->isize{
 match m{
  0x83 if w!=0=>{ // Keep the resize border but draw the title and tabs together.
    if GetWindowLongW(h,-16)&0x40000!=0{
      let r=&mut *(l as *mut Rect);
      let d=GetDpiForWindow(h);let a=GetSystemMetricsForDpi(32,d)+GetSystemMetricsForDpi(92,d);
      if IsZoomed(h)!=0{r.left+=a;r.top+=a;r.right-=a;r.bottom-=a}
      else{r.left+=a;r.bottom-=a;r.right-=a;r.top+=2}
    }
    return 0
  }
  0x84 if IsZoomed(h)==0 && GetWindowLongW(h,-16)&0x40000!=0=>{
    let base=DefWindowProcW(h,m,w,l);if base!=1{return base}
    let mut r=zeroed();GetWindowRect(h,&mut r);
    let y=(l>>16) as i16 as i32;
    if y-r.top<3 {return 12}return base
  }
  0x24=>{let p=l as *mut i32;*p.add(6)=scale(580);*p.add(7)=scale(380);return 0}
  0x2e0=>{let r=&*(l as *const Rect);SetWindowPos(h,0,r.left,r.top,r.right-r.left,r.bottom-r.top,0x14);post(RESIZE);return 0}
  0x05|0x03=>{PostMessageW(h,RESIZE,0,0);return 0}
  0x10=>{PostMessageW(h,WAKE,1,0);return 0}
  2=>{PostQuitMessage(0);return 0}
  _=>{}
 }
 DefWindowProcW(h,m,w,l)
}
pub unsafe fn make_window()->(H,H){
 SetProcessDpiAwarenessContext(-4);
 let inst=GetModuleHandleW(0);let name=wide("TruelBrowserWindow");
 let c=Class{style:8,proc:wndproc,cls:0,wnd:0,instance:inst,icon:LoadIconW(inst,1),cursor:LoadCursorW(0,32512),brush:0,menu:null_mut(),name:name.as_ptr()};
 RegisterClassW(&c);
 let width=GetSystemMetrics(0);let height=GetSystemMetrics(1);
 let (w,ht)=((width-70).min(1320).max(600),(height-96).min(860).max(400));
 let h=CreateWindowExW(0,name.as_ptr(),wide("Truel").as_ptr(),STYLE as u32,(width-w)/2,(height-ht)/3,w,ht,0,0,inst,0);
 MAIN.store(h,Ordering::Relaxed);
 DwmSetWindowAttribute(h,20,&1,4);
 SetWindowPos(h,0,0,0,0,0,0x37);
 let host=CreateWindowExW(0,wide("Static").as_ptr(),wide("").as_ptr(),0x46000000,0,0,1,1,h,0,inst,0);
 ShowWindow(h,5);
 (h,host)
}
