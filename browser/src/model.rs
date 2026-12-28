use std::{fs,path::{Path,PathBuf}};
pub fn http(s:&str)->bool{
 let (scheme,tail)=s.split_once("://").unwrap_or_default();
 (scheme.eq_ignore_ascii_case("http")||scheme.eq_ignore_ascii_case("https")) && !tail.is_empty() && !tail.starts_with(['/', '\\','?', '#']) && !s.chars().any(char::is_control)
}
pub fn destination(input:&str,engine:&str)->Option<String>{
 let s=input.trim();
 if s.is_empty()||s.len()>16384||s.chars().any(char::is_control){return None}
 if http(s){return Some(s.to_owned())}
 let part=s.split(['/', '?','#']).next().unwrap_or("");
 let (host,port)=part.rsplit_once(':').filter(|(_,v)|v.parse::<u16>().is_ok()).map_or((part,false),|(h,_)|(h,true));
 if !part.contains(char::is_whitespace)&&!part.contains(['@','\\']) && (host.eq_ignore_ascii_case("localhost")||host.starts_with('[')&&host.ends_with(']')||(!host.contains(':')&&host.contains('.') && !host.starts_with('.') && !host.ends_with('.'))){
  let local=matches!(host,"localhost"|"127.0.0.1"|"[::1]") || (port&&host.parse::<std::net::Ipv4Addr>().is_ok());
  return Some(format!("{}://{s}",if local{"http"}else{"https"}))
 }
 if let Some((scheme,_))=s.split_once(':'){
   if !scheme.is_empty()&&scheme.chars().all(|c|c.is_ascii_alphanumeric()||"+-.".contains(c))&& !s.contains(": "){return None}
 }
 let mut url=String::from(match engine{
 "Google"=>"https://www.google.com/search?q=",
 "Brave"=>"https://search.brave.com/search?q=",
 "Bing"=>"https://www.bing.com/search?q=",
 _=>"https://duckduckgo.com/?q="});
 for b in s.bytes(){if b.is_ascii_alphanumeric()||b"-_.~".contains(&b){url.push(b as char)}else{url.push_str(&format!("%{b:02X}"))}}
 Some(url)
}
pub fn clean(s:&str)->String{s.chars().filter(|c|!c.is_control()&&!matches!(*c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}')).collect()}
pub fn quote(s:&str)->String{format!("\"{}\"",clean(s).replace('\\',"\\\\").replace('"',"\\\""))}
pub type Links=Vec<(String,String)>;
pub fn json_links(links:&Links)->String{
 format!("[{}]",links.iter().map(|(u,t)|format!("[{},{}]",quote(u),quote(t))).collect::<Vec<_>>().join(","))
}
pub struct Prefs{
 pub private:bool,pub updates:bool,pub root:PathBuf,pub theme:String,pub engine:String,pub filter:bool,pub strict:bool,pub remember:bool,pub auto:bool,pub favs:Links,pub history:Links
}
impl Prefs{
 pub fn isolated(root:PathBuf)->Self{
  Self{private:true,updates:false,root,theme:"Bosque".into(),engine:"DuckDuckGo".into(),filter:true,strict:true,remember:false,auto:false,favs:vec![],history:vec![]}
 }
 pub fn load(root:PathBuf)->Self{
  let mut p=Self{private:false,updates:true,auto:true,..Self::isolated(root)};
  for line in fs::read_to_string(p.root.join("preferencias.txt")).unwrap_or_default().lines(){
    if let Some((k,v))=line.split_once('\t'){p.set(k,v)}
  }
  p.favs=read_links(&p.root.join("favoritos.tsv"));
  if p.remember{p.history=read_links(&p.root.join("historial.tsv"))}
  p
 }
 pub fn set(&mut self,k:&str,v:&str){if self.private{return}match k{
  "theme" if ["Bosque","Niebla","Tinta","Papel","Océano"].contains(&v)=>self.theme=v.into(),
  "engine" if ["DuckDuckGo","Google","Brave","Bing"].contains(&v)=>self.engine=v.into(),
  "filter"=>self.filter=v=="true","strict"=>self.strict=v=="true",
  "updates"=>self.updates=v=="true","remember"=>self.remember=v=="true","auto"=>self.auto=v=="true",_=>{}
 }}
 pub fn save(&self){
  if self.private{return}
  let s=format!("theme\t{}\nengine\t{}\nfilter\t{}\nstrict\t{}\nremember\t{}\nauto\t{}\nupdates\t{}\n",self.theme,self.engine,self.filter,self.strict,self.remember,self.auto,self.updates);
  let _=fs::write(self.root.join("preferencias.txt"),s);
  save_links(&self.root.join("favoritos.tsv"),&self.favs);
  save_links(&self.root.join("historial.tsv"),&self.history)
 }
}
fn read_links(path:&Path)->Links{fs::read_to_string(path).unwrap_or_default().lines().filter_map(|s|s.split_once('\t')).filter(|(u,_)|http(u)).map(|(u,t)|(u.to_owned(),t.to_owned())).collect()}
fn save_links(path:&Path,values:&Links){
 if values.is_empty(){let _=fs::remove_file(path);return}
 let s=values.iter().map(|(u,t)|format!("{}\t{}\n",clean(u),clean(t))).collect::<String>();let _=fs::write(path,s);
}
// Network requests are checked by hostname, never by substring in the path.
pub const DOMAINS:&[&str]=&[
 "doubleclick.net","googlesyndication.com","google-analytics.com","googleadservices.com","googletagmanager.com","googletagservices.com","adservice.google.com","ads.youtube.com","adnxs.com","amazon-adsystem.com","adsrvr.org","taboola.com","outbrain.com","criteo.com","criteo.net","scorecardresearch.com","hotjar.com","hotjar.io","mouseflow.com","mixpanel.com","clarity.ms","connect.facebook.net","analytics.tiktok.com","ads-twitter.com","analytics.twitter.com","snap.licdn.com","analytics.pinterest.com","adform.net","casalemedia.com","rubiconproject.com","openx.net","pubmatic.com","moatads.com","quantserve.com","indexww.com","bidswitch.net","yieldmo.com","sharethrough.com","smartadserver.com","media.net","serving-sys.com","adroll.com","demdex.net","bluekai.com","ads.linkedin.com","ads.yahoo.com","bat.bing.com","ads.reddit.com","pixel.wp.com","stats.wp.com","static.ads-twitter.com","ads.tiktok.com","adcolony.com","chartbeat.com","fullstory.com","segment.io","cdn.segment.com","analytics.google.com","adsafeprotected.com","lijit.com"
];
pub fn blocked(url:&str)->bool{
 let Some((_,tail))=url.split_once("://")else{return false};
 let host=tail.split(['/', '?','#']).next().unwrap_or("").rsplit('@').next().unwrap_or("").split(':').next().unwrap_or("").trim_end_matches('.').to_ascii_lowercase();
 DOMAINS.iter().any(|d|host==*d||host.strip_suffix(d).is_some_and(|s|s.ends_with('.')))
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn search(){assert_eq!(destination("té & pan","").unwrap(),"https://duckduckgo.com/?q=t%C3%A9%20%26%20pan")}
 #[test]fn hostnames(){assert_eq!(destination("example.org/a?q=1","").unwrap(),"https://example.org/a?q=1");assert_eq!(destination("localhost:3000","").unwrap(),"http://localhost:3000");assert_eq!(destination("127.0.0.1:8000/test","").unwrap(),"http://127.0.0.1:8000/test");}
 #[test]fn schemes(){for s in ["javascript:alert(1)","file:///a","chrome://flags","data:text/html,abc","vbscript:x",""]{assert!(destination(s,"").is_none(),"{s}")}}
 #[test]fn filtering(){assert!(blocked("https://img.doubleclick.net/ad"));assert!(!blocked("https://notdoubleclick.net/ad"));assert!(!blocked("https://example.com/?x=doubleclick.net"));assert!(blocked("https://DOUBLECLICK.NET:443/test"))}
 #[test]fn strings(){assert_eq!(quote("A\"\\\t\nX"),"\"A\\\"\\\\X\"")}
 #[test]fn prefs(){let root=std::env::temp_dir().join(format!("truel-prefs-{}",std::process::id()));fs::create_dir_all(&root).unwrap();let mut a=Prefs::load(root.clone());a.set("theme","Papel");a.favs.push(("https://example.com".into(),"sitio".into()));a.save();let b=Prefs::load(root.clone());assert_eq!(a.favs,b.favs);assert_eq!(b.theme,"Papel");assert!(!b.remember);let _=fs::remove_file(root.join("preferencias.txt"));let _=fs::remove_file(root.join("favoritos.tsv"));let _=fs::remove_dir(root);}
}
