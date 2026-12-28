//! Minimal bindings for the Windows x64 WebView2 COM ABI.
//! All view objects stay in the STA that runs the Windows message loop.
use crate::win::*;
use std::{ffi::c_void,ptr::{null_mut,copy_nonoverlapping},path::Path,sync::atomic::{AtomicU32,Ordering},mem::transmute};
pub type Raw=*mut c_void;
#[repr(C)]
#[derive(PartialEq,Eq,Copy,Clone)]
pub struct Guid(u32,u16,u16,[u8;8]);
const fn guid(id:u128)->Guid{ Guid((id>>96)as u32,(id>>80)as u16,(id>>64)as u16,(id as u64).to_be_bytes()) }
const IUNKNOWN:Guid=guid(0x00000000_0000_0000_c000_000000000046);
const NO_INTERFACE:i32=0x80004002u32 as i32;
pub unsafe fn slot(p:Raw,i:usize)->Raw{ *(*(p as *mut *mut Raw)).add(i) }
macro_rules! call{
 ($obj:expr,$idx:expr $(,$t:ty=>$arg:expr)* $(,)?)=>{{
  let raw=$obj;
  let f:unsafe extern "system" fn($crate::com::Raw,$($t),*)->i32=std::mem::transmute($crate::com::slot(raw,$idx));
  f(raw,$($arg),*)
 }}
}
pub(crate) use call;
#[derive(Debug)]
pub struct Com(pub Raw);
impl Clone for Com{fn clone(&self)->Self{unsafe{Self::retain(self.0)}}}
impl Drop for Com{fn drop(&mut self){unsafe{call!(self.0,2);}}}
impl Com{
 pub unsafe fn retain(p:Raw)->Self{ debug_assert!(!p.is_null());call!(p,1);Com(p) }
 pub unsafe fn query(&self,iid:u128)->Option<Self>{
    let mut p=null_mut();
    let hr=call!(self.0,0,*const Guid=>&guid(iid),*mut Raw=>&mut p);
    Self::owned(hr,p)
 }
 pub unsafe fn get(&self,idx:usize)->Option<Self>{
    let mut p=null_mut();let hr=call!(self.0,idx,*mut Raw=>&mut p);Self::owned(hr,p)
 }
 pub fn owned(hr:i32,p:Raw)->Option<Self>{if hr>=0&&!p.is_null(){Some(Self(p))}else{None}}
 pub unsafe fn set(&self,idx:usize,v:i32)->i32{call!(self.0,idx,i32=>v)}
 pub unsafe fn text(&self,idx:usize)->String{read(self.0,idx)}
 pub unsafe fn number(&self,idx:usize)->i32{number(self.0,idx)}
 pub unsafe fn put_text(&self,idx:usize,v:&str)->i32{call!(self.0,idx,*const u16=>wide(v).as_ptr())}
 pub unsafe fn on(&self,idx:usize,iid:u128,f:impl Fn(Raw,Raw)+'static){
    let ok=self.listen(idx,iid,f);
    debug_assert!(ok.is_some(),"evento {idx}");
 }
 pub unsafe fn listen(&self,idx:usize,iid:u128,f:impl Fn(Raw,Raw)+'static)->Option<()>{
    let mut tok=0i64;let cb=callback(iid,f);
    let hr=call!(self.0,idx,Raw=>cb.0,*mut i64=>&mut tok);if hr<0{crate::trace(&format!("evento {idx}: {hr:X}"));None}else{Some(())}
 }
}
pub unsafe fn read(p:Raw,idx:usize)->String{
 let mut w=null_mut::<u16>();let mut n=0;
 if call!(p,idx,*mut *mut u16=>&mut w)<0||w.is_null(){return String::new()}
 while *w.add(n)!=0{n+=1}
 let s=String::from_utf16_lossy(std::slice::from_raw_parts(w,n));CoTaskMemFree(w);s
}
pub unsafe fn number(p:Raw,idx:usize)->i32{
 let mut n=0;call!(p,idx,*mut i32=>&mut n);n
}
#[repr(C)]
struct Handler{
 vt:*const Vtable,refs:AtomicU32,iid:Guid,f:Box<dyn Fn(Raw,Raw)>,
}
#[repr(C)]
struct Vtable{
 qi:unsafe extern "system" fn(*mut Handler,*const Guid,*mut Raw)->i32,
 add:unsafe extern "system" fn(*mut Handler)->u32,
 drop:unsafe extern "system" fn(*mut Handler)->u32,
 invoke:unsafe extern "system" fn(*mut Handler,Raw,Raw)->i32,
}
unsafe extern "system" fn qi(this:*mut Handler,id:*const Guid,out:*mut Raw)->i32{
 *out=null_mut();
 if *id!=IUNKNOWN && *id!=(*this).iid{return NO_INTERFACE}
 *out=this.cast();add(this);0
}
unsafe extern "system" fn add(this:*mut Handler)->u32{(*this).refs.fetch_add(1,Ordering::Relaxed)+1}
unsafe extern "system" fn release(this:*mut Handler)->u32{
 let n=(*this).refs.fetch_sub(1,Ordering::AcqRel)-1;
 if n==0{drop(Box::from_raw(this))}
 n
}
unsafe extern "system" fn invoke(this:*mut Handler,a:Raw,b:Raw)->i32{((*this).f)(a,b);0}
static HANDLER:Vtable=Vtable{qi,add,drop:release,invoke};
pub fn callback(id:u128,f:impl Fn(Raw,Raw)+'static)->Com{
 Com(Box::into_raw(Box::new(Handler{vt:&HANDLER,refs:1.into(),iid:guid(id),f:Box::new(f)})).cast())
}
// Single-argument completion handlers need a different function signature.
unsafe extern "system" fn complete(this:*mut Handler,hr:i32)->i32{((*this).f)(hr as usize as Raw,null_mut());0}
pub fn done(id:u128,f:impl Fn(i32)+'static)->Com{
 let c=callback(id,move|a,_|f(a as i32));
 static SINGLE:SingleTable=SingleTable{qi,add,drop:release,invoke:complete};
 unsafe{(*(c.0 as *mut Handler)).vt=(&SINGLE as *const SingleTable).cast();}
 c
}
#[repr(C)]
struct SingleTable{
 qi:unsafe extern "system" fn(*mut Handler,*const Guid,*mut Raw)->i32,
 add:unsafe extern "system" fn(*mut Handler)->u32,
 drop:unsafe extern "system" fn(*mut Handler)->u32,
 invoke:unsafe extern "system" fn(*mut Handler,i32)->i32,
}
// EnvironmentOptions, Options3, Options5 and Options6 are separate IUnknown interfaces.
// Static instances are immutable and have process lifetime.
type GetText=unsafe extern "system" fn(Raw,*mut *mut u16)->i32;
type SetText=unsafe extern "system" fn(Raw,*const u16)->i32;
type GetBool=unsafe extern "system" fn(Raw,*mut i32)->i32;
type SetBool=unsafe extern "system" fn(Raw,i32)->i32;
#[repr(C)]struct Base{
 query:unsafe extern "system" fn(Raw,*const Guid,*mut Raw)->i32,
 add:extern "system" fn(Raw)->u32,release:extern "system" fn(Raw)->u32
}
#[repr(C)]struct Options{base:Base,args:GetText,sa:SetText,lang:GetText,sl:SetText,version:GetText,sv:SetText,sso:GetBool,ss:SetBool}
#[repr(C)]struct Switch{base:Base,get:GetBool,set:SetBool}
extern "system" fn keep(_:Raw)->u32{1}
unsafe extern "system" fn option(_:Raw,id:*const Guid,out:*mut Raw)->i32{
 *out=match *id{
  IUNKNOWN=>(&OPTIONS as *const &Options).cast_mut().cast(),
  x if x==guid(0x2fde08a8_1e9a_4766_8c05_95a9ceb9d1c5)=>(&OPTIONS as *const &Options).cast_mut().cast(),
  x if x==guid(0x57d29cc3_c84f_42a0_b0e2_effbd5e179de)&&crate::private::enabled()=>(&NO as *const &Switch).cast_mut().cast(),
  x if x==guid(0x4a5c436e_a9e3_4a2e_89c3_910d3513f5cc)||x==guid(0x0ae35d64_c47f_4464_814e_259c345d1501)||x==guid(0x57d29cc3_c84f_42a0_b0e2_effbd5e179de)=>(&YES as *const &Switch).cast_mut().cast(),
  _=>null_mut()
 };
 if (*out).is_null(){NO_INTERFACE}else{0}
}
unsafe fn copy(s:&str,out:*mut *mut u16)->i32{
 let w=wide(s);*out=CoTaskMemAlloc(w.len()*2);
 if (*out).is_null(){return 0x8007000eu32 as i32}
 copy_nonoverlapping(w.as_ptr(),*out,w.len());0
}
unsafe extern "system" fn args(_:Raw,o:*mut *mut u16)->i32{
 if crate::private::enabled(){
    return copy("--no-first-run --disable-sync --disable-domain-reliability --disable-background-mode --disable-breakpad --disable-background-networking --disable-extensions --no-pings --no-referrers --disable-quic --force-webrtc-ip-handling-policy=disable_non_proxied_udp --disable-blink-features=FileSystemAccessLocal,WebShare --disable-features=msEdgeShoppingAssistant,msEdgeCollections,msEdgePersonalizationReporting,Prerender2,SpeculationRulesPrefetchProxy",o)
 }
 copy("--no-first-run --disable-sync --disable-domain-reliability --disable-background-mode --disable-breakpad --disable-features=msEdgeShoppingAssistant,msEdgeCollections,msEdgePersonalizationReporting",o)
}
unsafe extern "system" fn lang(_:Raw,o:*mut *mut u16)->i32{copy("es-AR",o)}
unsafe extern "system" fn version(_:Raw,o:*mut *mut u16)->i32{copy("122.0.2365.46",o)}
unsafe extern "system" fn yes(_:Raw,o:*mut i32)->i32{*o=1;0}
unsafe extern "system" fn no(_:Raw,o:*mut i32)->i32{*o=0;0}
unsafe extern "system" fn st(_:Raw,_:*const u16)->i32{0x80004001u32 as i32}
unsafe extern "system" fn sb(_:Raw,_:i32)->i32{0x80004001u32 as i32}
const BASE:Base=Base{query:option,add:keep,release:keep};
static OPTIONS:&Options=&Options{base:BASE,args,sa:st,lang,sl:st,version,sv:st,sso:no,ss:sb};
static NO:&Switch=&Switch{base:BASE,get:no,set:sb};
static YES:&Switch=&Switch{base:BASE,get:yes,set:sb};
pub unsafe fn boot(folder:&Path,cb:&Com)->Result<(),String>{
 let mut candidates=Vec::new();
 for base in ["ProgramFiles(x86)","ProgramFiles","LOCALAPPDATA"]{
  let Some(dir)=std::env::var_os(base) else{continue};
  let root=Path::new(&dir).join(r"Microsoft\EdgeWebView\Application");
  let Ok(dirs)=std::fs::read_dir(root) else{continue};
  for d in dirs.flatten(){
   let Ok(v)=d.file_name().to_string_lossy().split('.').map(str::parse::<u32>).collect::<Result<Vec<_>,_>>()else{continue};
   if v.len()!=4 || v[0]<122{continue}
   let path=d.path().join(r"EBWebView\x64\EmbeddedBrowserWebView.dll");
   if path.exists() && d.path().join("msedgewebview2.exe").is_file(){candidates.push((v,path))}
  }
 }
 candidates.sort();
 for (_,path) in candidates.into_iter().rev(){
  let dll=LoadLibraryExW(wide(&path.to_string_lossy()).as_ptr(),0,0x900);
  if dll==0{continue}
  let addr=GetProcAddress(dll,c"CreateWebViewEnvironmentWithOptionsInternal".as_ptr().cast());
  if addr.is_null(){continue}
  let create:unsafe extern "system" fn(bool,i32,*const u16,Raw,Raw)->i32=transmute(addr);
  let hr=create(true,0,wide(&folder.to_string_lossy()).as_ptr(),(&OPTIONS as *const &Options).cast_mut().cast(),cb.0);
  if hr>=0{return Ok(())}
  return Err(format!("WebView2 no pudo iniciarse ({hr:08X}). Verificá tu instalación y los permisos de la carpeta de datos."))
 }
 Err("Instalá o actualizá Microsoft Edge WebView2 Runtime x64 desde developer.microsoft.com/microsoft-edge/webview2/ y volvé a abrir Truel.".into())
}



