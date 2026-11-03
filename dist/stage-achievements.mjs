// Local trainer achievements. These are not Riot-account Challenge tokens.
export const STAGE_ACHIEVEMENTS = [
 {id:'summoner-saver',name:'Summoner Saver',detail:'Clear a stage without Flash or Ghost.',icon:'assets/SummonerFlash.png'},
 {id:'spell-free',name:'Spell Free',detail:'Clear a stage without casting Q, W, E or R.',icon:'assets/SummonerHaste.png'},
 {id:'pure-footwork',name:'Pure Footwork',detail:'Clear a stage using neither champion nor summoner spells.',icon:'assets/achievements/203102-iron.png'},
 {id:'untouchable',name:'Untouchable',detail:'Clear a stage with no hits and at least 6 dodges.',icon:'assets/achievements/101202-gold.png'},
 {id:'under-pressure',name:'Under Pressure',detail:'Clear a Gold+ stage or a Hard ARAM wave with at least 6 dodges.',icon:'assets/ui-original/ranks/gold.png'},
 {id:'one-heart',name:'One Heart',detail:'Survive 3 Hard ARAM waves with 1 starting health and 9+ dodges.',icon:'assets/SummonerHeal.png'},
 {id:'master-footwork',name:'Master of Movement',detail:'Complete the full route at Master or above.',icon:'assets/ui-original/ranks/master.png'},
 {id:'perfect-route',name:'Perfect Route',detail:'Complete the full ranked route with no hits and 12+ dodges.',icon:'assets/achievements/203102-challenger.png'},
];
const nonnegative=n=>Number.isInteger(n)&&n>=0&&n<=1e7;
export function cleanStageAchievements(value){
 const result={};if(!value||typeof value!=='object')return result;
 for(const a of STAGE_ACHIEVEMENTS){const v=value[a.id];if(v&&typeof v==='object'&&['challenges','aram'].includes(v.mode)&&typeof v.date==='string'&&Number.isFinite(Date.parse(v.date)))result[a.id]={date:v.date.slice(0,30),mode:v.mode,champion:String(v.champion||'').slice(0,40),tier:nonnegative(v.tier)?Math.min(10,v.tier):0,stage:nonnegative(v.stage)?v.stage:1};}
 return result;
}
export function qualifiedStageAchievements(e){
 if(!e||e.valid!==true||!['challenges','aram'].includes(e.mode)||!Number.isFinite(e.seconds)||e.seconds<(e.mode==='aram'?29.9:19.9)||!nonnegative(e.sequence)||e.sequence<1||!['abilities','summoners','hits','dodged','totalAbilities','totalSummoners','totalHits','totalDodged'].every(k=>nonnegative(e[k])))return [];
 if(!nonnegative(e.tier)||e.tier>10||e.mode==='challenges'&&e.sequence>3||e.totalAbilities<e.abilities||e.totalSummoners<e.summoners||e.totalHits<e.hits||e.totalDodged<e.dodged)return [];
 const active=e.dodged>=3,hard=e.mode==='aram'?e.hard===true:e.tier>=4;
 const conditions={
  'summoner-saver':active&&e.summoners===0,
  'spell-free':active&&e.abilities===0,
  'pure-footwork':active&&e.summoners===0&&e.abilities===0,
  untouchable:e.dodged>=6&&e.hits===0,
  'under-pressure':hard&&e.dodged>=6,
  'one-heart':e.mode==='aram'&&e.hard===true&&e.maxHp===1&&e.sequence>=3&&e.totalDodged>=9,
  'master-footwork':e.mode==='challenges'&&e.fullRun===true&&e.sequence===3&&e.tier>=8,
  'perfect-route':e.mode==='challenges'&&e.fullRun===true&&e.sequence===3&&e.totalHits===0&&e.totalDodged>=12,
 };
 return STAGE_ACHIEVEMENTS.filter(a=>conditions[a.id]);
}
export function awardStageAchievements(value,event,date=new Date().toISOString()){
 const earned=cleanStageAchievements(value),unlocked=qualifiedStageAchievements(event).filter(a=>!earned[a.id]);
 for(const a of unlocked)earned[a.id]={date,mode:event.mode,champion:String(event.champion||'').slice(0,40),tier:event.tier||0,stage:event.sequence};
 return {earned,unlocked};
}
export const escapeAchievement=s=>String(s).replace(/[&<>"']/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]));
export function stageAchievementCards(items){return items.map(a=>`<article class="stage-feat"><img src="${a.icon}" alt=""><div><strong>${escapeAchievement(a.name)}</strong><span>${escapeAchievement(a.detail)}</span></div><b aria-label="Completed">✓</b></article>`).join('');}
export function stageAchievementJournal(earned={}){
 return `<div class="achievement-section-heading"><h3>STAGE CHALLENGES</h3><span>${Object.keys(cleanStageAchievements(earned)).length} / ${STAGE_ACHIEVEMENTS.length} completed</span></div><p class="stage-feat-intro">Complete a Rift location or survive a full 30-second ARAM wave. Spell restrictions count successful casts, including travel. At least 3 qualified dodges are required. Basic attacks are allowed.</p><div class="stage-feat-grid">${STAGE_ACHIEVEMENTS.map(a=>`<article class="stage-feat-card ${earned[a.id]?'earned':''}"><img src="${a.icon}" alt=""><div><small>${earned[a.id]?'COMPLETED':'NOT YET COMPLETED'}</small><h3>${a.name}</h3><p>${a.detail}</p>${earned[a.id]?`<span>✓ ${escapeAchievement(earned[a.id].champion)} · ${earned[a.id].mode==='aram'?'ARAM':'Challenges'}</span>`:''}</div></article>`).join('')}</div>`;
}
export function mountStageAchievementNotice(root=document.body){
 const node=document.createElement('aside');node.id='stageAchievementNotice';node.hidden=true;node.setAttribute('role','status');node.setAttribute('aria-live','polite');root.append(node);let timer;
 return {show(items,label='STAGE CLEARED',saved=true){if(!items.length)return;clearTimeout(timer);node.innerHTML=`<div class="stage-feat-heading"><span>✦</span><div><small>${escapeAchievement(label)}</small><strong>Achievements unlocked</strong></div></div>${stageAchievementCards(items)}<p>${saved?'Saved to Achievements':'Storage unavailable · progress not saved'}</p>`;node.hidden=false;timer=setTimeout(()=>{node.hidden=true;},10000);},hide(){clearTimeout(timer);node.hidden=true;},destroy(){clearTimeout(timer);node.remove();}};
}
