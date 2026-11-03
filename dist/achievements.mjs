import {rankImage} from './lobby-ranks.mjs';
import {stageAchievementJournal} from './stage-achievements.mjs';
import {TIERS} from './progression.mjs';
import {formatPlaytime,playtimeTotal} from './playtime.mjs';
const esc=s=>String(s).replace(/[&<>"']/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]));
const tiers=['IRON','BRONZE','SILVER','GOLD','PLATINUM','DIAMOND','MASTER','GRANDMASTER','CHALLENGER'];
export function achievementProgress(challenge,profile){
 const count=challenge.id==='101202'?profile.achievements?.aramDodges||0:challenge.id==='203102'?profile.achievements?.jukes||0:0;
 const levels=tiers.filter(t=>Number.isFinite(challenge.thresholds[t]));
 const earned=challenge.local?levels.filter(t=>count>=challenge.thresholds[t]).at(-1):null;
 const next=levels.find(t=>count<challenge.thresholds[t])||levels.at(-1);
 return {count,earned,next,target:challenge.thresholds[next],percent:Math.min(100,count/Math.max(1,challenge.thresholds[next])*100)};
}
export function dodgeAchievements(catalogue){return catalogue.filter(c=>c.local&&['101202','203102'].includes(c.id));}
export function mountAchievements({modal,getProfile,portrait}){
 let catalogue=[],loaded=false;
 const render=()=>{
  const content=document.querySelector('#trainingAchievements');if(!content)return;
  const profile=getProfile(),played=Object.entries(profile.playtime.champions).sort((a,b)=>b[1]-a[1]),rank=TIERS[profile.rank];
  content.innerHTML=`<div class="training-overview">
   <div class="training-stat"><small>EARNED RANK</small><strong><img src="${rankImage(profile.rank)}" alt="">${rank}</strong></div>
   <div class="training-stat"><small>TIME PLAYED</small><strong>${formatPlaytime(playtimeTotal(profile.playtime))}</strong></div>
   <div class="training-stat"><small>CHAMPIONS PLAYED</small><strong>${played.length}</strong></div>
  </div>${stageAchievementJournal(profile.stageAchievements)}<div class="achievement-section-heading"><h3>DODGING ACHIEVEMENTS</h3><span>${catalogue.filter(c=>achievementProgress(c,profile).earned).length} / ${catalogue.length} earned</span></div>
  <div id="achievementList">${catalogue.map(c=>{const p=achievementProgress(c,profile);return `<article class="achievement-card ${p.earned?'earned':''}"><img class="achievement-token" src="assets/achievements/${c.id}-${(p.earned||'IRON').toLowerCase()}.png" alt="Original ${esc(c.name)} token"><div class="achievement-copy"><small>${c.id==='101202'?'HOWLING ABYSS':'SUMMONER’S RIFT'}</small><h3>${esc(c.name)}</h3><p>${c.id==='101202'?'Dodge incoming skillshots on Howling Abyss.':'Dodge five skillshots within eight seconds on Summoner’s Rift.'}</p><div class="achievement-progress" role="progressbar" aria-label="${esc(c.name)}" aria-valuemin="0" aria-valuemax="${p.target}" aria-valuenow="${Math.min(p.target,p.count)}"><i style="width:${p.percent}%"></i><span>${p.count.toLocaleString()} / ${p.target.toLocaleString()}</span></div><div class="achievement-reward"><span>${p.earned?`${p.earned} earned`:'Not yet earned'}</span><span>Next token · ${p.next}</span></div></div></article>`;}).join('')}</div>
  <div class="achievement-section-heading"><h3>CHAMPIONS PLAYED</h3><span>Time per champion</span></div><div class="played-champions">${played.map(([name,time])=>`<div class="played-champion"><img src="${esc(portrait(name))}" alt=""><div><strong>${esc(name)}</strong><span>${formatPlaytime(time)}</span></div></div>`).join('')||'<p class="achievement-empty">Start training to record your first champion.</p>'}</div>
  <p class="achievement-footnote">Saved on this browser · Training rank and dodge progress are separate from your Riot account. Earlier playtime comes from retained session records; menus and pauses do not count.</p>`;
 };
 async function open(){
  modal('achievements','ACHIEVEMENTS','<p class="achievement-intro">Your dodging progress. Your time on the Rift.</p><section id="trainingAchievements" aria-label="Training achievements"><p role="status">Loading dodge achievements…</p></section>');
  try{if(!loaded){const response=await fetch('assets/achievements/catalog.json');if(!response.ok)throw Error('Catalogue unavailable');catalogue=dodgeAchievements(await response.json());loaded=true;}render();}catch{const content=document.querySelector('#trainingAchievements');if(content)content.innerHTML='<p role="status">Dodge achievements could not load. Reopen Achievements to retry.</p>';}
 }
 return {open,onResult(){if(document.querySelector('#trainingAchievements'))render();}};
}
