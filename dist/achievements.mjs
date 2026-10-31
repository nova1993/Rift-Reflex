const esc=s=>String(s).replace(/[&<>"']/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]));
const tiers=['IRON','BRONZE','SILVER','GOLD','PLATINUM','DIAMOND','MASTER','GRANDMASTER','CHALLENGER'];
export function achievementProgress(challenge,profile){
 const count=challenge.id==='101202'?profile.achievements?.aramDodges||0:challenge.id==='203102'?profile.achievements?.jukes||0:0;
 const levels=tiers.filter(t=>Number.isFinite(challenge.thresholds[t]));
 const earned=challenge.local?levels.filter(t=>count>=challenge.thresholds[t]).at(-1):null;
 const next=levels.find(t=>count<challenge.thresholds[t])||levels.at(-1);
 return {count,earned,next,target:challenge.thresholds[next],percent:Math.min(100,count/Math.max(1,challenge.thresholds[next])*100)};
}
export function mountAchievements({modal,getProfile}){
 let catalogue=[],category='Training',query='',filter='all',loaded=false;
 const categories=['Training','All','IMAGINATION','EXPERTISE','VETERANCY','TEAMWORK','COLLECTION','LEGACY'];
 const labels={Training:'Training',All:'All achievements',IMAGINATION:'Imagination',EXPERTISE:'Expertise',VETERANCY:'Veterancy',TEAMWORK:'Teamwork & strategy',COLLECTION:'Collection',LEGACY:'Legacy'};
 const render=()=>{
  const grid=document.querySelector('#achievementList');if(!grid)return;
  const profile=getProfile();const rows=catalogue.filter(c=>(category==='All'||category==='Training'&&c.local||category===c.category)&&(!query||(c.name+' '+c.description).toLowerCase().includes(query))&&(filter==='all'||filter==='earned'&&achievementProgress(c,profile).earned||filter==='progress'&&c.local&&!achievementProgress(c,profile).earned));
  grid.innerHTML=rows.map(c=>{const p=achievementProgress(c,profile);return `<article class="achievement-card ${p.earned?'earned':''}">${c.local?`<img class="achievement-token" src="assets/achievements/${c.id}-${(p.earned||'IRON').toLowerCase()}.png" alt="Original ${esc(c.name)} token">`:'<span class="achievement-catalogue-mark" aria-hidden="true">◇</span>'}<div class="achievement-copy"><small>${esc(labels[c.category]||c.category)}${c.local?' · LOCAL TRAINING':''}</small><h3>${esc(c.name)}</h3><p>${esc(c.description)}</p>${c.local?`<div class="achievement-progress" role="progressbar" aria-label="${esc(c.name)}" aria-valuemin="0" aria-valuemax="${p.target}" aria-valuenow="${Math.min(p.target,p.count)}"><i style="width:${p.percent}%"></i><span>${p.count.toLocaleString()} / ${p.target.toLocaleString()}</span></div><div class="achievement-reward"><span>${p.earned?`${p.earned} earned`:'Not yet earned'}</span><span>Next token · ${p.next}</span></div>`:`<p class="league-only">League matches only · not tracked here</p><div class="league-thresholds">${tiers.filter(t=>t in c.thresholds).map(t=>`<span>${t}<b>${c.thresholds[t].toLocaleString()}</b></span>`).join('')}</div>`}</div></article>`;}).join('')||'<p class="achievement-empty">No achievements match these filters.</p>';
  document.querySelector('#achievementCount').textContent=rows.length+' achievements';
  for(const b of document.querySelectorAll('[data-ach-category]')){b.classList.toggle('selected',b.dataset.achCategory===category);b.setAttribute('aria-pressed',String(b.dataset.achCategory===category));}
  const earned=catalogue.filter(c=>c.local&&achievementProgress(c,profile).earned).length;
  document.querySelector('#achievementEarned').textContent=earned+' / '+catalogue.filter(c=>c.local).length;
 };
 async function open(){
  modal('achievements','ACHIEVEMENTS',`<p class="achievement-intro">League’s challenges. Your training journey.</p><div class="achievement-layout"><aside class="achievement-sidebar"><div class="achievement-summary"><small>TRAINING TOKENS EARNED</small><strong id="achievementEarned">—</strong><span>Saved with this profile</span></div>${categories.map(c=>`<button data-ach-category="${c}">${labels[c]}</button>`).join('')}<p>Original League names, requirements and tokens. Local training progress is separate from your Riot account.</p></aside><section class="achievement-content"><div class="achievement-toolbar"><input id="achievementSearch" type="search" placeholder="Search achievements" aria-label="Search achievements"><select id="achievementFilter" aria-label="Achievement status"><option value="all">All statuses</option><option value="earned">Earned in trainer</option><option value="progress">In progress</option></select></div><p class="achievement-context">Training adapts two dodge challenges to this simulator. “The Jukes!” counts five clean dodges within eight seconds on the Rift; “Near-Hit” counts clean dodges on Howling Abyss. Blocks and fake casts do not count.</p><small id="achievementCount" role="status">Loading original catalogue…</small><div id="achievementList"></div></section></div>`);
  document.querySelector('#achievementSearch').value=query;
  document.querySelector('#achievementFilter').value=filter;
  document.querySelector('#achievementSearch').oninput=e=>{query=e.target.value.trim().toLowerCase();render();};
  document.querySelector('#achievementFilter').onchange=e=>{filter=e.target.value;render();};
  for(const b of document.querySelectorAll('[data-ach-category]'))b.onclick=()=>{category=b.dataset.achCategory;render();};
  try{if(!loaded){const response=await fetch('assets/achievements/catalog.json');if(!response.ok)throw Error('Catalogue unavailable');catalogue=await response.json();loaded=true;}render();}catch{const count=document.querySelector('#achievementCount');if(count)count.textContent='Catalogue could not load. Reopen Achievements to retry.';}
 }
 return {open,onResult(){if(document.querySelector('#achievementList'))render();}};
}
