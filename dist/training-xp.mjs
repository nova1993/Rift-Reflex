import {browserStorage} from './browser-storage.mjs';
export const XP_KEY='reflex-diff-xp-v1';
export function xpLevel(value){const xp=Number.isSafeInteger(value)&&value>0?Math.min(value,1e12):0;const level=Math.floor((1+Math.sqrt(1+8*xp/250))/2);const start=250*(level-1)*level/2,end=250*level*(level+1)/2;return {xp,level,start,end,progress:(xp-start)/(end-start)};}
export function createXpLedger(storage){
 let xp=0;try{xp=xpLevel(JSON.parse(storage.getItem(XP_KEY)||'{}').xp).xp;}catch{}
 let previous=0;
 return {get total(){return xp;},restore(value){const total=xpLevel(value).xp;if(total>xp){xp=total;try{storage.setItem(XP_KEY,JSON.stringify({version:1,xp}));}catch{}}return xp;},reset(){previous=0;},update(value){if(!Number.isSafeInteger(value)||value<0||value>3000000)return 0;const delta=Math.max(0,value-previous);previous=value;if(delta){xp=Math.min(1e12,xp+delta);try{storage.setItem(XP_KEY,JSON.stringify({version:1,xp}));}catch{}}return delta;}};
}
export function mountTrainingXp(storage=browserStorage){
 const ledger=createXpLedger(storage),meter=document.createElement('aside'),floats=document.createElement('div');let rendered='';
 meter.id='trainingXp';meter.hidden=true;floats.id='xpFloats';floats.setAttribute('aria-hidden','true');document.body.append(meter,floats);
 return {ledger,start(){ledger.reset();},summary(){const l=xpLevel(ledger.total);return `<div class="xp-summary"><strong>TRAINING LEVEL ${l.level}</strong><span>${l.xp.toLocaleString()} XP</span><progress value="${l.xp-l.start}" max="${l.end-l.start}"></progress><small>${(l.end-l.xp).toLocaleString()} XP to level ${l.level+1} · Rank is earned by completing tiers.</small></div>`;},onState(s){
  const d=s.drill,valid=d&&!d.visualReview&&['release','release-preview','arena'].includes(d.runMode);
  meter.hidden=!valid||!['play','paused'].includes(s.mode);if(!valid||!['play','paused','win','dead'].includes(s.mode))return;
  const gained=ledger.update(d.xp),l=xpLevel(ledger.total);
  const key=`${l.xp}|${d.phase}|${d.xpZone?.reward}`;if(key!==rendered){rendered=key;meter.innerHTML=`<b>LV ${l.level}</b><span>${l.xp-l.start} / ${l.end-l.start} XP<small>${d.phase===1?`CIRCLE BONUS · +${d.xpZone?.reward||10} XP / DODGE`:'+10 XP / DODGE · REACH THE CIRCLE'}</small></span><progress value="${l.xp-l.start}" max="${l.end-l.start}"></progress>`;}
  if(gained){const p=s.controlScreen||[0,0],count=Math.max(1,Math.min(6,(s.events||[]).filter(e=>/^xp:/.test(e)).length));let left=gained;
   for(let i=0;i<count;i++){const n=document.createElement('span'),amount=Math.round(left/(count-i));left-=amount;n.className='dodge-xp';n.textContent=`+${amount} XP`;n.style.left=`${50+p[0]/(innerWidth/innerHeight)*50}%`;n.style.top=`calc(${50-p[1]*50}% - ${35+i*22}px)`;floats.append(n);setTimeout(()=>n.remove(),1800);}
  }
 }};
}
