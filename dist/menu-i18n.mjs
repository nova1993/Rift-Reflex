import {LANGUAGES, MESSAGES} from './menu-locales.mjs';
export {LANGUAGES};
export const LANGUAGE_KEY='reflex-diff-language-v1';
export const resolveLanguage=id=>LANGUAGES.find(l=>l.id===id)||LANGUAGES[0];
const normalize=s=>s.replace(/\s+/g,' ').trim();
const aliases={
 'training rank':'training tier','earned training rank':'earned rank','training achievements':'achievements',
 'restart drill':'try again','start practicing':'start training',
 'best dodge streak':'best streak','aram arena records':'training records','aram score':'score',
 'enemy spells':'enemy spell roster ↗','global records':'records',
 'next tier':'rank progression','review movement':'records','not yet earned':'in progress'
 ,'training options':'settings'
};
const templates=[
 [/^Complete (.+) to unlock (.+)\.$/i,'Complete {0} to unlock {1}.'],
 [/^Completed\. Replay (.+) or continue with (.+)\.$/i,'Completed. Replay {0} or continue with {1}.'],
 [/^Level (\d+)$/i,'Level {0}'],
 [/^Training level (\d+)$/i,'Training level {0}'],
 [/^([\d,]+) XP to level (\d+) · Rank is earned by completing tiers\.$/i,'{0} XP to level {1} · Rank is earned by completing tiers.'],
 [/^Latest (\d+) sessions$/i,'Latest {0} sessions'],
 [/^([\d,]+) \/ ([\d,]+) dodged$/i,'{0} / {1} dodged'],
 [/^([\d,]+) \/ ([\d,]+) completed$/i,'{0} / {1} completed'],
 [/^([\d,]+) \/ ([\d,]+) earned$/i,'{0} / {1} earned'],
 [/^(.+) earned$/i,'{0} earned'],
 [/^Next token · (.+)$/i,'Next token · {0}'],
];
export function translateText(source,id='en_US') {
 const language=resolveLanguage(id), pack=MESSAGES[language.pack],text=normalize(source),key=text.toLowerCase();
 if(language.pack==='en'||!text)return source;
 let result=pack[key]||pack[aliases[key]];
 if(!result){
  for(const [regex,template] of templates){const m=text.match(regex);if(m){result=(pack[template.toLowerCase()]||template).replace(/\{(\d+)\}/g,(_,n)=>translateText(m[Number(n)+1],id));break;}}
 }
 if(!result){const m=text.match(/^(×[\d.]+) score$/i);if(m)result=m[1]+' '+pack.score;}
 // Composite labels retain their numeric values and separators.
 if(!result&&/ · | • | — /.test(text)){result=text.split(/( · | • | — )/).map(part=>translateText(part,id)).join('');}
 if(!result)return source;
 if(text===text.toUpperCase()&&text!==text.toLowerCase())result=result.toLocaleUpperCase(language.lang);
 const leading=source.match(/^\s*/)[0],trailing=source.match(/\s*$/)[0];
 return leading+result+trailing;
}

// Observe only website surfaces. No canvas, HUD, combat simulation or game-save hooks.
// WeakMaps preserve source copy across locale switches without retaining removed dialogs.
export function mountMenuLanguage(root=document) {
 let locale;try{locale=resolveLanguage(localStorage.getItem(LANGUAGE_KEY));}catch{locale=LANGUAGES[0];}
 const originals=new WeakMap(),attributes=new WeakMap();
 const surfaces=['#menu','#modal','#boot'].map(s=>root.querySelector(s)).filter(Boolean);
 const skip='[translate="no"],.community-language,script,style,svg,canvas,kbd,textarea,#heroName,#displayName,.dialog-profile h2,.champion-button b,.catalogue-champ b,.record-champion b,.played-champion strong,.global-table tbody td:nth-child(2)>strong,.arena-records article>b,#menuSpells,#menuSummoners';
 const excluded=node=>node.parentElement?.closest(skip);
 function textNode(node){
  if(excluded(node))return;
  const previous=originals.get(node),source=previous&&node.nodeValue===previous.output?previous.source:node.nodeValue;
  if(!source?.trim())return;
  const output=translateText(source,locale.id);originals.set(node,{source,output});
  if(node.nodeValue!==output)node.nodeValue=output;
 }
 function element(node){
  if(node.closest(skip))return;
  let saved=attributes.get(node);if(!saved){saved={};attributes.set(node,saved);}
  for(const key of ['aria-label','title','placeholder']){
   const current=node.getAttribute(key);if(current==null)continue;
   const previous=saved[key],source=previous&&current===previous.output?previous.source:current;
   const output=translateText(source,locale.id);saved[key]={source,output};
   if(output!==current)node.setAttribute(key,output);
  }
 }
 function walk(node){
  if(node.nodeType===3){textNode(node);return;}
  if(node.nodeType!==1||node.closest(skip))return;
  element(node);
  const walker=root.createTreeWalker(node,NodeFilter.SHOW_ELEMENT|NodeFilter.SHOW_TEXT);
  while(walker.nextNode()){const n=walker.currentNode;if(n.nodeType===3)textNode(n);else element(n);}
 }
 const pending=new Set();let scheduled=0;
 const observe=()=>surfaces.forEach(surface=>observer.observe(surface,{subtree:true,childList:true,characterData:true,attributes:true,attributeFilter:['aria-label','title','placeholder']}));
 function flush(){
  scheduled=0;observer.disconnect();
  for(const node of pending)if(node.isConnected)walk(node);
  pending.clear();observe();
 }
 const observer=new MutationObserver(records=>{
  if(locale.pack==='en')return;
  for(const r of records){if(r.type==='childList')r.addedNodes.forEach(n=>pending.add(n));else pending.add(r.target);}
  if(pending.size&&!scheduled)scheduled=requestAnimationFrame(flush);
 });
 function apply(){
  root.documentElement.lang=locale.lang;
  root.documentElement.dataset.menuLanguage=locale.pack;
  root.documentElement.classList.toggle('menu-rtl',locale.dir==='rtl');
  for(const surface of surfaces)pending.add(surface);flush();
 }
 apply();
 return {
  get current(){return locale;},
  select(id){locale=resolveLanguage(id);try{localStorage.setItem(LANGUAGE_KEY,locale.id);}catch{}apply();return locale;},
  dispose(){observer.disconnect();if(scheduled)cancelAnimationFrame(scheduled);pending.clear();}
 };
}
