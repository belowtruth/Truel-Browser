'use strict';
const $=s=>document.querySelector(s),send=s=>window.chrome.webview.postMessage(s);
const paths={
 update:'M4 12a8 8 0 1 1 2.34 5.66M4 5v7h7M12 8v4l2 2',
 moon:'M20.8 14A9 9 0 0 1 10 3.2 9 9 0 1 0 20.8 14z',
 plus:'M5 12h14M12 5v14',minus:'M5 12h14',x:'M6 6l12 12M6 18L18 6',
 max:'M5 5h14v14H5z',restore:'M8 8V5h11v11h-3M5 8h11v11H5z',
 back:'M20 12H4m7-7-7 7 7 7',forward:'M4 12h16m-7-7 7 7-7 7',
 reload:'M20 10a8 8 0 1 0-.9 6M20 4v6h-6',stop:'M6 6l12 12M6 18L18 6',
 search:'M17.5 10.5a7 7 0 1 1-14 0 7 7 0 0 1 14 0zM16 16l5 5',
 enter:'M20 6v9H4m6-6-6 6 6 6',
 star:'M12 3l2.8 5.9 6.5.9-4.7 4.6 1.1 6.4-5.7-3-5.7 3 1.1-6.4-4.7-4.6 6.5-.9z',
 shield:'M12 2.5c2.2 1.6 5.5 2.6 8 3V11c0 5.4-4.4 8.9-8 10.5C8.4 19.9 4 16.4 4 11V5.5c2.5-.4 5.8-1.4 8-3zM8.6 11.8l2.4 2.4 4.5-4.7',
 puzzle:'M4 5h5a3 3 0 1 1 6 0h4v5a3 3 0 1 1 0 6v4h-5a3 3 0 1 0-6 0H4v-5a3 3 0 1 0 0-6z',
 download:'M12 3v12m-5-5 5 5 5-5M4 15v4a1 1 0 0 0 1 1h14a1 1 0 0 0 1-1v-4',
 menu:'M4 6.5h16M4 12h16M4 17.5h16',tune:'M4 7h10m4 0h2M4 17h2m4 0h10M14 7a2 2 0 1 0 4 0 2 2 0 1 0-4 0M6 17a2 2 0 1 0 4 0 2 2 0 1 0-4 0',
 lock:'M5 10h14v11H5zM8 10V7a4 4 0 0 1 8 0v3M12 14v3',
 globe:'M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0M3 12h18M12 3c-5 5-5 13 0 18 5-5 5-13 0-18',
 tree:'M12 22V2M7 7l5-5 5 5M5 13l7-7 7 7M3 19l9-9 9 9',
 time:'M3 11a9 9 0 1 1 .9 5M3 5v6h6M12 7v5l3 2',
 check:'M4 13l5 5L20 6',spin:'M20 12a8 8 0 1 0-8 8',
 warning:'M2 20 12 3l10 17zM12 10v3m0 3v.5',code:'M8 6l-6 6 6 6M16 6l6 6-6 6M14 3l-4 18',
 screen:'M3 9V4h6m6 0h6v5m0 6v5h-6m-6 0H3v-5'
};
function icon(id){
 const svg=document.createElementNS('http://www.w3.org/2000/svg','svg');
 svg.setAttribute('viewBox','0 0 24 24');
 svg.setAttribute('fill','none');svg.setAttribute('stroke','currentColor');
 svg.setAttribute('stroke-width',id==='tree'?'2.2':'1.7');
 svg.setAttribute('stroke-linecap','round');svg.setAttribute('stroke-linejoin','round');
 svg.setAttribute('aria-hidden','true');
 const p=document.createElementNS(svg.namespaceURI,'path');p.setAttribute('d',paths[id]);svg.append(p);
 if(id==='spin')svg.classList.add('spin');
 return svg;
}
function el(name,cl,txt){
 const elem=document.createElement(name);if(cl)elem.className=cl;
 if(txt!==undefined)elem.textContent=txt;return elem;
}
function btn(cmd,cl,title,ic){
 const b=el('button',cl);b.type='button';if(cmd)b.dataset.do=cmd;
 if(title)b.title=b.ariaLabel=title;if(ic)b.append(icon(ic));return b;
}
document.querySelectorAll('[data-ico]').forEach(e=>{e.append(icon(e.dataset.ico));if(e.title)e.ariaLabel=e.title});
const tabBox=$('#tabs'),url=$('#url'),query=$('#query'),side=$('aside'),content=$('#content');
let notesSeen=false,state={},current={},editing=false,lastTabs='',lastPanel='',lastFav='',toastTimer,dragging=false;
function time(){
 const d=new Date();
 $('#clock').textContent=String(d.getHours()).padStart(2,'0')+':'+String(d.getMinutes()).padStart(2,'0');
 let s=d.toLocaleDateString('es-AR',{weekday:'long',month:'long',day:'numeric'});
 $('#date').textContent=s[0].toUpperCase()+s.slice(1);
}
time();setInterval(time,1000);
function renderTabs(s){
 const k=JSON.stringify([s.tabs,s.active]);if(k===lastTabs||dragging)return;lastTabs=k;
 const x=tabBox.scrollLeft;tabBox.replaceChildren();
 s.tabs.forEach((t,i)=>{
  const tab=el('div','tab'+(i===s.active?' selected':''));
  tab.title=t.title;tab.draggable=true;tab.setAttribute('role','tab');
  tab.setAttribute('aria-selected',String(i===s.active));tab.tabIndex=i===s.active?0:-1;
  tab.append(icon(t.busy?'spin':t.url?'globe':'tree'),el('span','name',t.title),btn('close '+t.id,'','Cerrar pestaña','x'));
  tab.onclick=e=>{if(!e.target.closest('button'))send('select '+t.id)};
  tab.onkeydown=e=>{if(e.key==='Enter'&&e.target===tab)send('select '+t.id)};
  tab.onauxclick=e=>{if(e.button===1)send('close '+t.id)};
  tab.ondragstart=e=>{dragging=true;e.dataTransfer.setData('text/plain',String(t.id));e.dataTransfer.effectAllowed='move'};
  tab.ondragover=e=>{if(dragging)e.preventDefault()};
  tab.ondrop=e=>{if(dragging){e.preventDefault();send('move '+e.dataTransfer.getData('text/plain')+' '+t.id)}};
  tab.ondragend=()=>{dragging=false;lastTabs='';renderTabs(state)};
  tabBox.append(tab);
 });
 tabBox.scrollLeft=x;
 tabBox.children[s.active]?.scrollIntoView({block:'nearest',inline:'nearest'});
}
tabBox.onwheel=e=>{tabBox.scrollLeft+=e.deltaY;e.preventDefault()};
function hostname(u){try{return new URL(u).hostname.replace(/^www\./,'')}catch{return u}}
function render(s){
 const changed=current.id!==s.tabs[s.active].id;
 if(changed){editing=false;query.value=''}
 state=s;current=s.tabs[s.active];const t=current;
 document.documentElement.dataset.theme=s.private?'Privado':s.theme;
 $('#privateInfo').hidden=$('#privateBadge').hidden=!s.private;
 if(s.private){
   for(const sel of ['#fav','#shield','[data-do="panel extensions"]','[data-do="downloads"]','.tune','#quick']) $(sel).hidden=true;
   document.title='Truel — Ventana privada';
 }
 document.body.classList.toggle('full',s.full);
 document.documentElement.style.setProperty('--right',s.panel?'338px':'0px');
 $('#center').hidden=!!t.url;$('.signature').hidden=!!t.url;$('.tune').hidden=s.private||!!t.url;
 renderTabs(s);
 if(!editing)url.value=t.url;
 $('#scheme').replaceChildren(icon(!t.url?'search':t.url.startsWith('https://')?'lock':t.url.startsWith('http://')?'warning':'puzzle'));
 $('#scheme').title=t.url.startsWith('http://')?'Conexión HTTP sin cifrar':t.url.startsWith('https://')?'HTTPS':'';
 $('#back').disabled=!t.back;$('#forward').disabled=!t.fwd;
 $('#reload').disabled=!t.url;$('#reload').replaceChildren(icon(t.busy?'stop':'reload'));
 $('#reload').dataset.do=t.busy?'stop':'reload';$('#reload').title=t.busy?'Detener':'Recargar (F5)';
 $('#max').replaceChildren(icon(s.max?'restore':'max'));
 $('#fav').disabled=!t.url;$('#fav').classList.toggle('on',s.favs.some(x=>x[0]===t.url));
 $('#shield').classList.toggle('on',s.filter);
 query.placeholder='Buscar en '+s.engine;
 const f=JSON.stringify(s.favs);
 if(lastFav!==f){
  lastFav=f;$('#quick').replaceChildren();
  s.favs.slice(0,4).forEach(([u,t])=>{const b=btn('go '+u,'',t);b.append(el('span','cut',hostname(u)));$('#quick').append(b)});
 }
 const k=JSON.stringify([s.panel,s.updates,s.updateMessage,s.checking,s.installed,s.favs,s.history,s.theme,s.engine,s.filter,s.strict,s.remember,s.blocked,s.extensions,s.downloading,s.canInstall,!!t.url]);
 if(lastPanel!==k){lastPanel=k;renderPanel(s)}
}
function renderPanel(s){
 const key=s.panel;side.hidden=!key;if(!key)return;
 const titles={menu:'Truel',changes:'Novedades',appearance:'Apariencia',extensions:'Extensiones',favorites:'Favoritos',history:'Historial',privacy:'Privacidad',downloads:'Descargas'};
 const same=$('#panelName').textContent===titles[key];const y=same?side.scrollTop:0;
 $('#panelName').textContent=titles[key]||'Truel';$('#up').hidden=key==='menu';content.replaceChildren();
 const add=(...items)=>content.append(...items),hr=()=>add(el('hr')),title=t=>add(el('h3','',t)),note=t=>add(el('p','',t));
 const action=(cmd,text,primary=false)=>{const b=btn(cmd,'action'+(primary?' primary':''),text);b.textContent=text;add(b);return b};
 const row=(ico,txt,cmd,hot='')=>{const b=btn(cmd,'row',txt,ico);b.append(el('span','',txt),el('small','',hot));add(b)};
 const toggle=(name,on,cmd)=>{
  const r=el('div','slot'),sw=btn(cmd,'switch'+(on?' on':''),name);sw.setAttribute('role','switch');sw.setAttribute('aria-checked',String(on));
  r.append(el('span','',name),sw);add(r);return r;
 };
 const pref=(key,name)=>toggle(name,s[key],'pref '+key+' '+!s[key]);
 if(s.private && key==='menu'){
  row('plus','Nueva pestaña','new','Ctrl+T');
  row('moon','Otra ventana privada','private','Ctrl+Mayús+N');
  hr();row('shield','Protecciones','panel privacy');
  row('screen','Pantalla completa','fullscreen','F11');
  hr();row('x','Cerrar ventana privada','quit','Alt+F4');
  note('Al cerrar esta ventana, Truel descarta su sesión. Las otras ventanas siguen abiertas.');
 }else if(s.private && key==='privacy'){
  title('Ventana privada');
  note('Solo HTTPS. Truel bloquea las cookies, las descargas y los permisos del sitio. Las extensiones y el autocompletado están desactivados.');
  note('Solicitudes bloqueadas por el filtro local en esta ventana: '+s.blocked+'.');
  hr();title('Qué queda al cerrar');
  note('Truel no guarda búsquedas, historial, favoritos ni pestañas cerradas. Al cerrar la ventana, elimina su perfil temporal. Si el programa falla, pueden quedar archivos.');
  note('El buscador recibe lo que escribís al enviar la búsqueda. Los sitios ven tu IP y tu red puede registrar conexiones. Windows puede conservar registros del sistema.');
  action('quit','Cerrar ventana privada');
 }else if(key==='menu'){
  row('plus','Nueva pestaña','new','Ctrl+T');row('moon','Ventana privada','private','Ctrl+Mayús+N');row('time','Reabrir pestaña','reopen','Ctrl+Mayús+T');hr();
  row('star','Favoritos','panel favorites','Ctrl+Mayús+B');row('time','Historial','panel history','Ctrl+H');
  row('download','Descargas','downloads','Ctrl+J');hr();
  row('tune','Apariencia','panel appearance');row('shield','Privacidad','panel privacy');row('puzzle','Extensiones','panel extensions');
  const slot=el('label','slot','Buscador'),sel=el('select');sel.ariaLabel='Buscador';
  for(const n of ['DuckDuckGo','Google','Bing','Brave'])sel.add(new Option(n,n,false,n===s.engine));
  sel.onchange=()=>send('pref engine '+sel.value);slot.append(sel);add(slot);hr();
  row('screen','Pantalla completa','fullscreen','F11');
  if(current.url)row('code','Herramientas de desarrollo','tools','F12');
  hr();row('update','Novedades y actualizaciones','panel changes','v'+s.version);
 }else if(key==='changes' && !s.private){
  const top=el('div','release-heading');
  top.append(icon('moon'),el('strong','','Truel '+s.version));add(top);
  title('Ventanas privadas');
  note('Abrí una con Ctrl+Mayús+N. Cada ventana tiene su propio perfil temporal. Truel lo elimina al cerrar y no guarda historial, favoritos ni pestañas cerradas.');
  title('Menos rastreo');
  note('Solo HTTPS. Las cookies, las descargas, los permisos y las extensiones están bloqueados en las ventanas privadas. Algunos sitios pueden dejar de funcionar. Tu IP sigue siendo visible.');
  action('private','Abrir ventana privada',true);
  hr();title('Actualizaciones');
  pref('updates','Actualizar automáticamente');
  note('Al iniciar en modo normal, Truel consulta GitHub para buscar nuevas versiones. Los cambios se aplican al volver a abrir el navegador.');
  if(s.updateMessage){const status=el('p','update-status',s.updateMessage);status.setAttribute('role','status');add(status)}
  if(!s.installed)action('check-updates',s.checking?'Buscando…':'Buscar actualizaciones').disabled=s.checking;
  action('panel none','Cerrar');
  if(!notesSeen){notesSeen=true;send('notes-seen')}
 }else if(key==='appearance'){
  title('Tema de Truel');
  for(const [n,a,b] of [['Bosque','#142926','#6e8d73'],['Niebla','#97afa3','#e2ece6'],['Océano','#18314b','#6e9db8'],['Tinta','#141418','#464653'],['Papel','#d6d1c5','#f3f2ec']]){
   const t=btn('pref theme '+n,'theme',n),i=el('i');i.style.background='linear-gradient(135deg,'+a+' 50%,'+b+' 50%)';t.append(i,el('span','',n));if(n===s.theme)t.append(icon('check'));add(t)
  }
  hr();note('El tema se aplica a las barras y a cada pestaña nueva. El reloj usa la hora de Windows.');
 }else if(key==='privacy'){
  action('private','Abrir ventana privada',true);note('Ctrl+Mayús+N · Sin cookies, historial guardado ni descargas.');hr();
  pref('filter','Filtro local de Truel');
  note(s.blocked+' solicitudes bloqueadas en esta sesión. El filtro local usa una lista de dominios de anuncios y rastreo.');
  pref('strict','Prevención estricta');note(s.strict?'Si un sitio falla, desactivá este ajuste para usar el modo equilibrado de WebView2.':'WebView2 está en modo equilibrado.');
  hr();pref('remember','Guardar historial en Truel');note('Al desactivarlo se borra la lista de Truel. El motor puede conservar cookies, caché y otros datos.');
  action('erase','Borrar datos de navegación');hr();
  note('Truel no envía estadísticas de uso. Windows controla los diagnósticos propios de WebView2.');
 }else if(key==='extensions'){
  const ub=s.extensions.find(e=>/ublock origin lite|ubolite|ubo lite/i.test(e[1]));
  title('uBlock Origin Lite');
  note(s.downloading?'Preparando la extensión incluida…':ub?(ub[2]?'Instalado y habilitado.':'Instalado y desactivado.'):'El paquete oficial de Chromium viene incluido con Truel. Podés instalarlo sin conexión.');
  if(!ub)action('ubol',s.downloading?'Preparando…':'Instalar uBlock Origin Lite',true).disabled=s.downloading||!s.canInstall;
  if(ub&&ub[2])action('dashboard '+ub[0],'Abrir configuración de uBlock');
  action('go https://github.com/uBlockOrigin/uBOL-home/releases','Ver versiones oficiales');hr();title('Instaladas');
  if(!s.extensions.length)note('No hay extensiones instaladas.');
  for(const [id,n,on] of s.extensions){const r=toggle(n,on,'toggle '+id);r.append(btn('remove '+id,'','Quitar '+n,'x'))}
  hr();action('install','Cargar extensión local').disabled=!s.canInstall;
  note('Elegí el manifest.json de una carpeta descomprimida y de confianza. WebView2 admite una parte de las extensiones de Chromium.');
 }else if(key==='downloads'){
  note('Las descargas en curso se ven en la pestaña que las inició.');action('folder','Abrir carpeta de descargas');
 }else if(key==='history'||key==='favorites'){
  const hist=key==='history',links=hist?s.history:s.favs;
  if(hist)pref('remember','Guardar historial en Truel');
  if(!links.length)note(hist?'Todavía no hay visitas guardadas.':'Usá la estrella de la barra o Ctrl+D para guardar un sitio.');
  links.forEach(([u,t],i)=>{
   const r=el('div','link'),b=btn('go '+u,'',u);b.append(el('span','cut',t),el('small','cut',hostname(u)));r.append(b);
   if(!hist)r.append(btn('unfav '+i,'','Quitar de favoritos','x'));add(r);
  });
  if(hist&&links.length)action('clear','Vaciar el historial');
 }
 side.scrollTop=y;
}
document.addEventListener('click',e=>{
 const b=e.target.closest('[data-do]');
 if(b&&!b.disabled){send(b.dataset.do);return}
 if(state.panel&&e.target.closest('main'))send('panel none')
});
document.addEventListener('keydown',e=>{
 if(e.key==='Escape'){if(state.panel)send('panel none');url.value=current.url||'';editing=false;document.activeElement.blur();if(state.full)send('escape')}
});
url.onfocus=()=>{editing=true;url.select()};url.oninput=()=>editing=true;
url.onblur=()=>{editing=false;url.value=current.url||''};
$('#location').onsubmit=e=>{e.preventDefault();const q=url.value.trim();if(q){editing=false;send('go '+q);url.blur()}};
$('#search').onsubmit=e=>{e.preventDefault();if(query.value.trim()){send('go '+query.value.trim());if(state.private)query.value=''}};
window.chrome.webview.addEventListener('message',e=>{
 const m=JSON.parse(e.data);
 if(m.focus){url.focus();url.select();return}
 if(m.notice){const t=$('#toast');t.textContent=m.notice;t.hidden=false;clearTimeout(toastTimer);toastTimer=setTimeout(()=>t.hidden=true,3600);return}
 render(m)
});
send('ready');

