use crate::{*,com::*,win::*,model::*};
use std::{ptr::null_mut,sync::atomic::AtomicBool};
pub static FILTER:AtomicBool=AtomicBool::new(true);
pub const ENV_CB:u128=0x4e8a3389_c9d8_4bd2_b6b5_124fee6cc14d;
const CTRL_CB:u128=0x6c4819f3_c9b7_4260_8127_c9f5bde7f68c;
const NAV:u128=0x9adbe429_f36d_432b_9ddc_f8881fbd76e3;
const POPUP:u128=0xd4c185fe_c81c_4989_97af_2d3fa7ab5651;
pub unsafe fn controller(env:&Com,h:H,id:u64)->i32{
 let cb=callback(CTRL_CB,move |hr,p|{
   let ctrl=if !p.is_null(){Some(Com::retain(p))}else{None};
   if private::enabled() && id!=0 && id!=private::PROBE{
     if let Some(ctrl)=ctrl{private::prepare_page(ctrl,id);return}
   }
   queue(Event::Ready(id,hr as i32,ctrl))
 });
 if id==0 || private::enabled() {
    // Isolate the trusted UI profile from installed extensions and external content.
    if let Some(e)=env.query(0xee0eb9df_6f12_46ce_b53f_3f47b9c928e0){
        if let Some(opts)=e.get(20){
            if opts.put_text(4,if id==0{"Interfaz"}else{"Privado"})<0{return -1}
            if private::enabled() && opts.set(6,1)<0{return -1}
            return call!(e.0,21,H=>h,Raw=>opts.0,Raw=>cb.0)
        }
    }
    return -1
 }
 call!(env.0,3,H=>h,Raw=>cb.0)
}
pub struct View{pub ctrl:Com,pub web:Com}
impl Drop for View{fn drop(&mut self){unsafe{call!(self.ctrl.0,24);}}}
impl View{
 pub unsafe fn new(ctrl:Com,id:u64,env:&Com)->Option<Self>{
   let web=ctrl.get(25)?;
   let settings=web.get(3)?;
   if private::enabled(){
     let p=web.query(0xf75f09a8_667e_4983_88d6_c8773f315e84)?.get(105)?;
     if p.number(4)!=1 || (id!=0 && !p.text(3).eq_ignore_ascii_case("Privado")){return None}
     private::protect(&web,&settings,&p,id==0)?;
   }
   settings.set(16,0);
   if let Some(s)=settings.query(0xcb56846c_4168_4d53_b04f_03b6d6796ff2){s.set(26,0);s.set(28,0);}
   if let Some(s)=ctrl.query(0x97d418d5_a426_4e49_a151_e1a10f327d9e){s.set(37,0);}
   ctrl.on(19,0xb29c7e28_fa79_41a8_8e44_65811c76dcb2,move |_,a|{
      if number(a,3)&1!=0{return}
      let key=number(a,4);
      let c=GetKeyState(17)<0;let s=GetKeyState(16)<0;let alt=GetKeyState(18)<0;
      let cmd=match (c,s,alt,key){
       (true,true,false,78)=>"private",
       (true,_,_,79|80|83|85)|(false,_,_,123) if private::enabled()=>"disabled",
       (true,true,false,84)=>"reopen",(true,false,false,84)=>"new",
       (true,false,false,87)=>"close",(true,false,false,76)|(false,_,true,68)|(false,_,_,117)=>"address",
       (true,_,false,82)|(false,_,_,116)=>"reload",(true,false,false,9)=>"next",
       (true,true,false,9)=>"prev",(true,false,false,68)=>"fav",
       (true,false,false,72)=>"panel history",(true,true,false,66)=>"panel favorites",
       (true,false,false,74)=>"downloads",(true,true,false,46)=>"panel privacy",
       (false,_,true,37)=>"back",(false,_,true,39)=>"forward",(false,_,true,36)=>"new",
       (false,_,_,122)=>"fullscreen",(true,false,false,49..=57)=>{
         call!(a,8,i32=>1);queue(Event::Command(format!("index {}",key-49)));return
       },
       (false,_,_,27) if id!=0=>{queue(Event::Command("escape".into()));return},
       _=>return
      };
      call!(a,8,i32=>1);
      queue(Event::Command(cmd.to_string()))
   });
   if id==0{
      for i in [10,12,14,18]{settings.set(i,0);}
      if let Some(s)=settings.query(0x0528a73b_e92d_49f4_927a_e547dddaa37d){s.set(38,1);}
      if let Some(s)=settings.query(0xfdb5ab74_af33_4854_84f0_0a631deb5eba){s.set(24,0);}
      // Only the first NavigateToString call can populate this view. Some runtimes
      // report a data: URL here, and about:blank for messages from that document.
      let initial=std::cell::Cell::new(true);
      web.listen(7,NAV,move|_,a|{
         let url=read(a,3);
         trace(&format!("navegación UI {:.36}",url));
         if !initial.replace(false) || !(url=="about:blank" || url.starts_with("data:text/html") || url.is_empty()){
             call!(a,8,i32=>1);
         }
      })?;
      web.listen(44,POPUP,|_,a|{call!(a,6,i32=>1);})?;
      web.on(34,0x57213f19_00e6_49fa_8e07_898ea01ecbd2,|_,a|{
         let src=read(a,3);
         trace(&format!("origen UI {:.36}",src));
         if src=="about:blank"||src.starts_with("data:text/html"){
            let msg=read(a,5);if msg.len()<=65536{queue(Event::Command(msg))}
         }
      });
      web.on(15,0xd33a35bf_1c49_4f98_93ab_006e0533fe1c,|_,a|trace(&format!("UI cargada: {} error {}",number(a,3),number(a,4))));
      let code=include_str!(concat!(env!("OUT_DIR"),"/truel.html"));
      let hr=web.put_text(6,code);trace(&format!("HTML {hr:X}"));
   }else{
      ctrl.set(4,0);
      if settings.set(6,0)<0{return None}
      web.listen(7,NAV,move|_,a|{
        let url=read(a,3);
        if private::enabled() && !private::secure(&url) && url!="about:blank"{
           call!(a,8,i32=>1);queue(Event::Load(id,false,false));queue(Event::Notice("Solo se permiten páginas HTTPS en la ventana privada.".into()));
        }else if !http(&url)&&!url.starts_with("blob:")&&!url.starts_with("chrome-extension://") && url!="about:blank"{
           call!(a,8,i32=>1);queue(Event::Notice("Se bloqueó un protocolo externo.".into()));
        }else{queue(Event::Load(id,true,false))}
      })?;
      for (slot,kind) in [(11,0x3c067f9f_5388_4772_8b48_79f7ef1ab37c),(13,0xc79a420c_efd9_4058_9295_3e8b4bcab645),(46,0xf5f2b923_953e_4042_9f95_f3a118e1afd4)]{
        web.on(slot,kind,move|_,_|queue(Event::Changed(id)));
      }
      web.on(15,0xd33a35bf_1c49_4f98_93ab_006e0533fe1c,move|_,a|queue(Event::Load(id,false,number(a,3)!=0)));
      web.listen(44,POPUP,move|_,a|{
        call!(a,6,i32=>1);
        let url=read(a,3);
        if number(a,8)!=0 && http(&url){queue(Event::New(url))}else{queue(Event::Notice("Ventana emergente bloqueada.".into()))}
      })?;
      web.on(59,0x5c19e9e0_092f_486b_affa_ca8231913039,move|_,_|queue(Event::Command(format!("close {id}"))));
      web.on(52,0xe45d98b1_afef_45be_8baf_6c7728867f73,move|w,_|queue(Event::Full(id,number(w,54)!=0)));
      web.on(25,0x79e0aea4_990b_42d9_aa1d_0fcc2e5bc7f1,move|_,_|queue(Event::Notice("Hubo un problema con el proceso de la página. Probá recargarla.".into())));
      if private::enabled(){private::filter(&web,env.clone())?}
      else{install_filter(&web,env.clone());}
   }
   Some(Self{web,ctrl})
 }
 pub unsafe fn focus(&self){self.ctrl.set(12,0);}
 pub unsafe fn bounds(&self,r:Rect){call!(self.ctrl.0,6,Rect=>r);}
 pub unsafe fn profile(&self)->Option<Com>{self.web.query(0xf75f09a8_667e_4983_88d6_c8773f315e84)?.get(105)}
 pub unsafe fn memory(&self,low:bool){
   if let Some(v)=self.web.query(0x6921f954_79b0_437f_a997_c85811897c68){v.set(120,low as i32);}
 }
}
unsafe fn install_filter(web:&Com,env:Com){
 // Only send matching hostname patterns to the UI thread, then check the actual host.
 for d in DOMAINS {
    for pattern in [format!("*://{d}/*"),format!("*://*.{d}/*")]{
        call!(web.0,57,*const u16=>wide(&pattern).as_ptr(),i32=>0);
    }
 }
 web.on(55,0xab00b74c_15f1_4646_80e8_e76341d25d71,move |_,a|{
    if !FILTER.load(Ordering::Relaxed){return}
    let Some(request)=Com::retain(a).get(3)else{return};
    if !blocked(&request.text(3)){return}
    let mut resp=null_mut();
    let hr=call!(env.0,4,Raw=>null_mut(),i32=>403,*const u16=>wide("Blocked").as_ptr(),*const u16=>wide("Content-Type: text/plain\r\nCache-Control: no-store").as_ptr(),*mut Raw=>&mut resp);
    if let Some(r)=Com::owned(hr,resp){call!(a,5,Raw=>r.0);queue(Event::Blocked);}
 })
}


