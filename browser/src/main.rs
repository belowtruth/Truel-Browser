#![windows_subsystem="windows"]
#![allow(clippy::missing_safety_doc)]
mod private;
mod updates;
mod win;
mod com;
mod model;
mod views;
mod extensions;
#[cfg(debug_assertions)]mod smoke;
use std::{collections::VecDeque,cell::RefCell,sync::atomic::Ordering,path::PathBuf,mem::zeroed,fs};
use com::*;
use model::*;
use win::*;
use views::*;
enum Event{Checked(bool),Environment(i32,Option<Com>),Ready(u64,i32,Option<Com>),Command(String),New(String),Load(u64,bool,bool),Changed(u64),Full(u64,bool),Notice(String),Blocked,Extensions(Vec<Com>)}
thread_local!{static QUEUE:RefCell<VecDeque<Event>>=const{RefCell::new(VecDeque::new())};}
fn queue(e:Event){QUEUE.with(|q|q.borrow_mut().push_back(e));post(WAKE)}
fn test_mode()->bool{cfg!(debug_assertions)&&std::env::var_os("TRUEL_TEST_DIR").is_some()}
fn trace(_msg:&str){
 #[cfg(debug_assertions)]if let Some(d)=std::env::var_os("TRUEL_TEST_DIR"){
   use std::io::Write;
   if let Ok(mut f)=fs::OpenOptions::new().create(true).append(true).open(PathBuf::from(d).join("test.log")){let _=writeln!(f,"{}",_msg);}
 }
}
#[derive(Default)]
struct Tab{id:u64,view:Option<View>,url:String,title:String,busy:bool,back:bool,fwd:bool,pending:bool}
impl Tab{
 fn label(&self)->String{
   if self.url.is_empty(){return "Nueva pestaña".into()}
   if !self.title.is_empty(){self.title.clone()}else{self.url.split("://").nth(1).unwrap_or(&self.url).split('/').next().unwrap_or("").to_string()}
 }
}
struct App{
 h:H,host:H,env:Option<Com>,probe:Option<View>,shell:Option<View>,spare:Option<View>,profile:Option<Com>,
 updates:updates::Updates,tabs:Vec<Tab>,active:usize,seq:u64,closed:Vec<String>,prefs:Prefs,panel:String,
 full:Option<Full>,element:bool,ready:bool,extensions:Vec<Com>,downloading:bool,count:u64,
}
impl App{
 fn new(h:H,host:H,prefs:Prefs)->Self{
  FILTER.store(prefs.filter,Ordering::Relaxed);
  Self{h,host,updates:updates::Updates::default(),env:None,probe:None,shell:None,spare:None,profile:None,tabs:vec![Tab{id:2,..Default::default()}],active:0,seq:2,closed:vec![],prefs,panel:String::new(),full:None,element:false,ready:false,extensions:vec![],downloading:false,count:0}
 }
 fn active(&self)->&Tab{&self.tabs[self.active]}
 fn current(&self)->Option<&View>{self.active().view.as_ref()}
 fn pos(&self,id:u64)->Option<usize>{self.tabs.iter().position(|t|t.id==id)}
 unsafe fn send(&self,msg:&str){if let Some(v)=&self.shell{v.web.put_text(33,msg);}}
 unsafe fn notice(&self,text:&str){self.send(&format!("{{\"notice\":{}}}",quote(text)))}
 unsafe fn state(&self){
  if !self.ready{return}
  let tabs=self.tabs.iter().map(|t|format!(r#"{{"id":{},"url":{},"title":{},"busy":{},"back":{},"fwd":{}}}"#,t.id,quote(&t.url),quote(&t.label()),t.busy,t.back,t.fwd)).collect::<Vec<_>>().join(",");
  let x=self.extensions.iter().map(|e|format!("[{},{},{}]",quote(&e.text(3)),quote(&e.text(4)),e.number(6)!=0)).collect::<Vec<_>>().join(",");
  let p=&self.prefs;
  let history=if self.panel=="history"{json_links(&p.history)}else{"[]".into()};
  self.send(&format!(r#"{{"private":{},"version":{},"updates":{},"updateMessage":{},"checking":{},"installed":{},"tabs":[{tabs}],"active":{},"theme":{},"engine":{},"filter":{},"strict":{},"remember":{},"favs":{},"history":{history},"panel":{},"max":{},"full":{},"blocked":{},"extensions":[{x}],"downloading":{},"canInstall":{}}}"#,
     p.private,quote(updates::VERSION),p.updates,quote(&self.updates.message),self.updates.busy(),self.updates.installed,self.active,quote(&p.theme),quote(&p.engine),p.filter,p.strict,p.remember,json_links(&p.favs),quote(&self.panel),IsZoomed(self.h)!=0,self.element||self.full.is_some(),self.count,self.downloading,self.profile.is_some()));
  let title=if p.private{"Truel — Ventana privada".into()}else{format!("{} — Truel",self.active().label())};
  SetWindowTextW(self.h,wide(&title).as_ptr());
 }
 unsafe fn fail(&self,txt:&str){
    trace(txt);if !test_mode(){dialog(txt,false);}PostMessageW(self.h,WAKE,1,0);
 }
 unsafe fn layout(&self){
    if IsIconic(self.h)!=0{return}
    let mut r=client(self.h);
    if let Some(s)=&self.shell{s.bounds(r);call!(s.ctrl.0,23);}
    let Some(v)=self.current()else{ShowWindow(self.host,0);return};
    let top=if self.element||self.full.is_some(){0}else{scale(88)};
    let side=if self.panel.is_empty(){0}else{scale(338)};
    r.right=(r.right-side).max(1);r.bottom=(r.bottom-top).max(1);
    SetWindowPos(self.host,0,0,top,r.right,r.bottom,0x50);
    v.bounds(r);v.ctrl.set(4,1);call!(v.ctrl.0,23);
 }
 unsafe fn focus(&self){
   if self.panel.is_empty(){if let Some(v)=self.current(){v.focus();return}}
   if let Some(v)=&self.shell{v.focus();}
 }
 unsafe fn hide(&mut self){
   if let Some(v)=self.current(){v.ctrl.set(4,0);v.memory(true);}
   self.element=false;
 }
 unsafe fn activate(&mut self,i:usize){
   if i>=self.tabs.len(){return}
   if i!=self.active{self.hide();self.active=i;}
   if let Some(v)=self.current(){v.memory(false);}
   self.panel.clear();self.layout();self.focus()
 }
 unsafe fn add_tab(&mut self,url:String){
   self.seq+=1;self.tabs.push(Tab{id:self.seq,..Default::default()});self.activate(self.tabs.len()-1);
   if url.is_empty(){self.address()}else{self.navigate(url)}
 }
 unsafe fn address(&mut self){
   self.panel.clear();self.layout();
   if let Some(s)=&self.shell{s.focus();self.send(r#"{"focus":true}"#)}
 }
 unsafe fn close(&mut self,i:usize){
   if i>=self.tabs.len(){return}
   if self.tabs.len()==1{PostMessageW(self.h,WAKE,1,0);return}
   let was_active=i==self.active;
   if was_active{self.hide()}
   let t=self.tabs.remove(i);
   if !self.prefs.private&&http(&t.url){self.closed.push(t.url);if self.closed.len()>20{self.closed.remove(0);}}
   if i<self.active||self.active>=self.tabs.len(){self.active-=1}
   if was_active{self.activate(self.active)}
 }
 unsafe fn navigate(&mut self,url:String){
   if self.prefs.private && !private::secure(&url){
     self.notice("La ventana privada solo admite direcciones HTTPS.");return
   }
   self.panel.clear();
   let i=self.active;
   let tab=&mut self.tabs[i];tab.url=url;tab.busy=true;
   if tab.view.is_none()&&!tab.pending{
     tab.pending=true;
     // The prewarmed controller registered its navigation events under ID 1.
     if let Some(view)=self.spare.take(){tab.id=1;tab.view=Some(view);tab.pending=false;}
     else if controller(self.env.as_ref().unwrap(),self.host,tab.id)<0{tab.busy=false;tab.pending=false;self.notice("No se pudo crear la pestaña.");return}
   }
   self.visit(i);
 }
 unsafe fn visit(&self,i:usize){
   let tab=&self.tabs[i];
   if let Some(v)=&tab.view {
     if i==self.active{self.layout();self.focus()}
     let hr=v.web.put_text(5,&tab.url);
     if hr<0{queue(Event::Load(tab.id,false,false));self.notice("Revisá la dirección.")}
   }
 }
 unsafe fn sync(&mut self,id:u64,load:Option<(bool,bool)>){
    let Some(i)=self.pos(id)else{return};
    let tab=&mut self.tabs[i];
    let Some(v)=&tab.view else{return};
    let url=v.web.text(4);
    if !url.is_empty()&&url!="about:blank"{tab.url=url}
    tab.title=clean(&v.web.text(48)).chars().take(200).collect();
    tab.back=v.web.number(38)!=0;tab.fwd=v.web.number(39)!=0;
    if let Some((busy,ok))=load{
       tab.busy=busy;
       if ok&&!self.prefs.private&&self.prefs.remember&&http(&tab.url){
          self.prefs.history.retain(|(u,_)|*u!=tab.url);
          self.prefs.history.insert(0,(tab.url.clone(),tab.label()));self.prefs.history.truncate(300);self.prefs.save()
       }
       trace(&format!("carga id={id}, en curso={busy}, ok={ok}"));
    }
 }
 unsafe fn handle(&mut self,e:Event){
   match e{
    Event::Environment(hr,env)=>{
      trace(&format!("Entorno {hr:08X}"));
      let Some(en)=env else{self.fail(&format!("No se pudo iniciar WebView2 ({hr:08X})."));return};
      let r=if self.prefs.private {
        if !private::matches_folder(&en,&self.prefs.root){
           self.fail(private::FAILED);return
        }
        SetTimer(self.h,202,20000,0);
        controller(&en,self.host,private::PROBE)
      }else{controller(&en,self.h,0)};
      if r<0{self.fail(&format!("Se necesita WebView2 actualizado ({r:08X})."));return}
      self.env=Some(en);
    }
    Event::Ready(private::PROBE,_,c)=>{
      self.probe=c.and_then(|ctrl|private::probe(ctrl,&self.prefs.root));
      if self.probe.is_none(){self.fail(private::FAILED)}
    }
    Event::Checked(ok)=>{
      KillTimer(self.h,202);
      trace(&format!("prueba local sin cookies: {ok}"));
      if !ok || self.probe.is_none() || controller(self.env.as_ref().unwrap(),self.h,0)<0 {
        self.fail(private::FAILED)
      }
    }
    Event::Ready(id,hr,c)=>{
      trace(&format!("Vista {id} {hr:08X}"));
      let Some(v)=c.and_then(|p|View::new(p,id,self.env.as_ref().unwrap())) else{
        if self.prefs.private{self.fail(private::FAILED)}
        else if id==0{self.fail(&format!("No se pudo abrir la interfaz ({hr:08X})."))}
        else{if let Some(i)=self.pos(id){self.tabs[i].pending=false;self.tabs[i].busy=false}self.notice("No se pudo abrir la vista web.")}
        return
      };
      if id==0{
         self.shell=Some(v);self.layout();self.focus();
         controller(self.env.as_ref().unwrap(),self.host,1);
      }else{
         self.probe.take();
         if !self.prefs.private&&self.profile.is_none(){self.prepare(&v)}
         if id==1{self.spare=Some(v)}
         else if let Some(i)=self.pos(id){self.tabs[i].view=Some(v);self.tabs[i].pending=false;self.visit(i);}
      }
    }
    Event::Changed(id)=>self.sync(id,None),
    Event::Load(id,busy,ok)=>self.sync(id,Some((busy,ok))),
    Event::Command(s)=>self.command(&s),
    Event::New(url)=>self.add_tab(url),
    Event::Notice(s)=>self.notice(&s),
    Event::Blocked=>{self.count+=1;if self.panel!="privacy"{return}}
    Event::Extensions(x)=>{self.extensions=x;trace(&format!("extensiones {:?}",self.extensions.iter().map(|v|v.text(4)).collect::<Vec<_>>()))}
    Event::Full(id,full)=>{if self.active().id==id{self.element=full;self.panel.clear();self.layout()}}
   }
   self.state();
 }
 unsafe fn command(&mut self,s:&str){
    let (cmd,arg)=s.split_once(' ').unwrap_or((s,""));
    let id=arg.parse().unwrap_or(0u64);
    if self.prefs.private && !private::allowed(cmd,arg){
      self.notice("Esta función está desactivada en la ventana privada.");return
    }
    match cmd{
      "private"=>{
        self.panel.clear();self.layout();
        if std::env::current_exe().and_then(|path|std::process::Command::new(path).arg("--private").spawn()).is_err(){
          self.notice("No se pudo abrir la ventana privada.")
        }
      }
      "ready" if !self.ready=>{
         self.ready=true;trace("interfaz lista");
         if !self.prefs.private {
            if let Some(url)=std::env::args().nth(1).filter(|v|http(v)){self.navigate(url)}
            if updates::show_notes(&self.prefs){self.panel="changes".into();self.layout();self.focus()}
            self.updates.start(&self.prefs,false);
         }
      }
      "notes-seen" if self.panel=="changes"=>updates::seen(&self.prefs),
      "check-updates"=>self.updates.start(&self.prefs,true),
      "new"=>self.add_tab(String::new()),
      "reopen"=>if let Some(url)=self.closed.pop(){self.add_tab(url)},
      "go"=>if let Some(url)=destination(arg,&self.prefs.engine){self.navigate(url)}else{self.notice("Escribí una búsqueda o una dirección HTTP o HTTPS.")},
      "address"=>self.address(),
      "select"=>if let Some(i)=self.pos(id){self.activate(i)},
      "next"=>self.activate((self.active+1)%self.tabs.len()),
      "prev"=>self.activate((self.active+self.tabs.len()-1)%self.tabs.len()),
      "index"=>self.activate(if id==8{self.tabs.len()-1}else{id as usize}),
      "close"=>if id==0{self.close(self.active)}else if let Some(i)=self.pos(id){self.close(i)},
      "move"=>if let Some((from,to))=arg.split_once(' '){
        if let (Some(a),Some(b))=(self.pos(from.parse().unwrap_or_default()),self.pos(to.parse().unwrap_or_default())){
          let active=self.active().id;let t=self.tabs.remove(a);self.tabs.insert(b,t);self.active=self.pos(active).unwrap()
        }
      }
      "back"|"forward"|"reload"|"stop"|"tools"=>{
        if let Some(v)=self.current(){call!(v.web.0,match cmd{"back"=>40,"forward"=>41,"stop"=>43,"tools"=>51,_=>31});v.focus();}
      }
      "downloads"=>{
        self.panel.clear();self.layout();
        if let Some(v)=self.current().and_then(|v|v.web.query(0x4d7b2eab_9fdc_468d_b998_a9260b5ed651)){
           if v.number(90)!=0{call!(v.0,92);}else{call!(v.0,91);}
        }else{self.panel="downloads".into();}
      }
      "folder"=>{let _=std::process::Command::new(PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_default()).join("explorer.exe")).arg("shell:Downloads").spawn();}
      "fav"=>{
        let url=self.active().url.clone();if !http(&url){return}
        if let Some(i)=self.prefs.favs.iter().position(|(u,_)|*u==url){self.prefs.favs.remove(i);self.notice("Favorito eliminado.")}
        else{self.prefs.favs.insert(0,(url,self.active().label()));self.notice("Guardado en favoritos.")}
        self.prefs.save()
      }
      "unfav"=>{if (id as usize)<self.prefs.favs.len(){self.prefs.favs.remove(id as usize);self.prefs.save();}}
      "pref"=>if let Some((k,v))=arg.split_once(' '){
        self.prefs.set(k,v);FILTER.store(self.prefs.filter,Ordering::Relaxed);
        if k=="strict"{self.privacy()}
        if k=="updates" && !self.prefs.updates{self.updates.cancel()}
        if !self.prefs.remember{self.prefs.history.clear();self.closed.clear();}
        self.prefs.save();
      }
      "panel"=>{
        let next=if arg==self.panel||arg=="none"{""}else{arg};
        if self.full.is_some(){fullscreen(&mut self.full,false)}
        self.panel=next.to_owned();if next=="extensions"{self.list()}
        self.layout();self.focus();
      }
      "erase"=>self.erase(),
      "clear"=>{self.prefs.history.clear();self.closed.clear();self.prefs.save();}
      "list"=>self.list(),
      "dashboard"=>if self.extensions.iter().any(|x|x.text(3)==arg&&x.number(6)!=0){
        self.add_tab(format!("chrome-extension://{arg}/dashboard.html"))
      }
      "install"=>if let Some(path)=manifest(){
        if dialog(&format!("¿Cargar la extensión de {}?\n\nPuede leer o modificar páginas según sus permisos. Usá solo extensiones de confianza y conservá esta carpeta.",path.display()),true){self.add_ext(&path)}
      }
      "ubol"=>self.fetch(),
      "toggle"|"remove"=>self.edit_ext(arg,cmd=="remove"),
      "min"=>{ShowWindow(self.h,6);}
      "max"=>{ShowWindow(self.h,if IsZoomed(self.h)!=0{9}else{3});}
      "quit"=>{PostMessageW(self.h,WAKE,1,0);}
      "escape" if self.full.is_some()=>{fullscreen(&mut self.full,false);self.layout()}
      "fullscreen"=>{self.panel.clear();let enter=self.full.is_none();fullscreen(&mut self.full,enter);self.layout();}
      #[cfg(debug_assertions)]"smoke" if test_mode()=>smoke::step(self,arg),
      _=>{}
    }
 }
}

fn main(){unsafe{
 #[cfg(debug_assertions)]if let Some(p)=option_env!("TRUEL_INTEGRATION"){std::env::set_var("TRUEL_TEST_DIR",p)}
 let private=std::env::args_os().skip(1).any(|s|s=="--private");
 private::set_mode(private);
 if !private&&!test_mode()&&!once(){dialog("Truel ya está abierto.",false);return}
 if OleInitialize(0)<0{return}
 let mut root=PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default()).join("Truel");
 if test_mode(){root=PathBuf::from(std::env::var_os("TRUEL_TEST_DIR").unwrap()).join("Perfil");}
 let session=if private{
    let parent=if test_mode(){root.parent().unwrap().to_owned()}else{std::env::temp_dir()};
    match private::Session::new(&parent){
      Ok(s)=>{root=s.path.clone();Some(s)}
      Err(_)=>{dialog("No se pudo crear un perfil privado aislado.",false);return}
    }
 }else{
    if let Err(e)=fs::create_dir_all(&root){dialog(&e.to_string(),false);return}
    None
 };
 let (h,host)=make_window();
 let prefs=if private{Prefs::isolated(root.clone())}else{Prefs::load(root.clone())};let mut app=App::new(h,host,prefs);
 trace("inicio");
 let cb=callback(ENV_CB,|hr,p|queue(Event::Environment(hr as i32,if !p.is_null(){Some(Com::retain(p))}else{None})));
 if let Err(msg)=boot(&root.join("Motor"),&cb){app.fail(&msg)}
 let mut m:Msg=zeroed();
 if test_mode(){SetTimer(h,201,1000,0);}
 while GetMessageW(&mut m,0,0,0)>0{
  match m.msg{
   WAKE if m.w==1=>{break}
   WAKE=>{while let Some(e)=QUEUE.with(|q|q.borrow_mut().pop_front()){app.handle(e)}}
   RESIZE=>{app.layout();app.state();}
   updates::FINISHED if !private=>{
     if app.updates.finish(){app.notice(&app.updates.message)}
     app.state()
   }
   FETCH if !private=>{app.downloading=false;if m.w==1{app.add_ext(&app.prefs.root.join("ubol"))}else{app.notice("No se pudo instalar uBlock Origin Lite. Reintentá desde Extensiones.")};app.state();}
   0x113 if m.w==202 && private=>{KillTimer(h,202);app.fail(private::FAILED)}
   #[cfg(debug_assertions)]0x113 if m.w==201 && test_mode()=>smoke::tick(&mut app),
   _=>{TranslateMessage(&m);DispatchMessageW(&m);}
  }
 }
 KillTimer(h,201);KillTimer(h,202);
 if private{ShowWindow(h,0);}
 let browser=if private{app.shell.as_ref().or(app.probe.as_ref()).and_then(|v|private::process(v))}else{None};
 app.updates.shutdown();app.prefs.save();drop(app);
 QUEUE.with(|q|q.borrow_mut().clear());DestroyWindow(h);OleUninitialize();
 if let Some(handle)=browser{private::wait_for_exit(handle)}
 drop(session);trace("fin");
}}
