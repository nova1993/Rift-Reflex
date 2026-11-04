import {browserStorage} from './browser-storage.mjs';
import {TIERS} from './progression.mjs';
import {rankImage} from './lobby-ranks.mjs';
import {STAGE_ACHIEVEMENTS} from './stage-achievements.mjs';
import {xpLevel} from './training-xp.mjs';
const KEY='reflex-diff-global-player-v1';
const esc=s=>String(s??'').replace(/[&<>"']/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]));
export function leaderboardRun(r,board){
 if(r.champion==='Rank granted'&&r.score===0&&r.seconds===0)return '<td>Rank assigned<small>No scored run yet</small></td><td>—</td>';
 // Server-validated gameplay uses plain champion names. Administrative entries
 // retain their benchmark marker even when they include a time and streak.
 const marked=String(r.champion).endsWith(' [benchmark]'),benchmark=marked||(r.seconds===0&&r.score>0);
 const champion=marked?r.champion.slice(0,-12):r.champion;
 const stats=r.seconds>0||!benchmark?`<small>${Math.floor(r.seconds/60)}:${String(r.seconds%60).padStart(2,'0')} · ${r.best} streak</small>`:'';
 return `<td>${esc(champion)}${stats}${benchmark?'<small>Owner-added benchmark</small>':''}</td><td><strong>${board==='challenges'?r.rate+'%':Number(r.score).toLocaleString()}</strong></td>`;
}
export function runSettings(s,names){const d=s?.drill;if(!d||d.visualReview||!['release','release-preview','arena'].includes(d.runMode))return null;return {mode:d.runMode==='arena'?'aram':'challenges',champion:names[s.champ],tier:Math.max(0,Math.min(10,d.tier|0)),hard:d.combat?.hard===true,hp:d.combat?.maxHp||3};}
export function runResult(s){const d=s.drill;return {seconds:d.encounterTime,dodged:d.dodged,hits:d.hits,best:d.best,score:d.score,xp:d.xp||0,passed:d.passed===true,completedLocations:d.completedLocations||0,checkpoints:(d.achievementCheckpoints||[]).slice(-8)};}
export function createRecordsClient({storage=browserStorage,fetcher=fetch,random=crypto,configLoader=()=>fetcher('records-config.json',{cache:'no-cache'}).then(r=>{if(!r.ok)throw Error('offline');return r.json();})}={}){
 let config,identity,id='',status='',launch=0,active=null;const cache=new Map();
 const token=()=>{if(identity)return identity;try{const v=storage.getItem(KEY);if(/^[a-f0-9]{64}$/.test(v||''))return identity=v;}catch{}const bytes=new Uint8Array(32);random.getRandomValues(bytes);identity=Array.from(bytes,b=>b.toString(16).padStart(2,'0')).join('');try{storage.setItem(KEY,identity);}catch{}return identity;};
 const rpc=async(action,payload={},useToken=true)=>{
  config||=await configLoader();if(!/^https:\/\/[a-z]{20}\.supabase\.co$/.test(config.url)||!config.key)throw Error('Global records unavailable');
  const response=await fetcher(config.url+'/rest/v1/rpc/reflex_records',{method:'POST',headers:{apikey:config.key,'Content-Type':'application/json'},body:JSON.stringify({action,token:useToken?token():'',payload}),signal:AbortSignal.timeout(10000)});
  if(!response.ok)throw Error('Global records temporarily unavailable');return response.json();
 };
 return {
  get status(){return status;},get id(){return id;},
  start(settings,name,completed){const attempt=++launch;status='Saving results to global records';active=rpc('start',{settings,name,completed}).then(r=>{if(attempt===launch)id=r.id;return r;}).catch(()=>{status='Offline · personal progress still saves';return null;});return active;},
  cancel(){launch++;active=null;},
  async finish(result,name){const pending=active;active=null;if(!pending)return false;const run=await pending;if(!run?.ticket)return false;try{const r=await rpc('finish',{ticket:run.ticket,result,name});status=r.saved||r.duplicate?'Global result saved':'Personal result saved';cache.clear();return r;}catch{status='Personal result saved · global upload unavailable';return false;}},
  async rename(name){try{const existing=identity||storage.getItem(KEY);if(!/^[a-f0-9]{64}$/.test(existing||''))return true;const r=await rpc('name',{name});if(r?.id)id=r.id;cache.clear();return r;}catch{status='Name saved here · global update pending until your next run';return false;}},
  async board(board='challenges'){const found=cache.get(board);if(found&&Date.now()-found.time<60000)return found.value;const value=await rpc('board',{board},false);cache.set(board,{time:Date.now(),value});return value;}
 };
}
export function mountGlobalRecords({modal,getName,getCompleted,names}){
 const client=createRecordsClient();let launched=false,board='challenges',request=0;
 const titles=[['challenges','Ranked Challenges'],...['easy','hard'].flatMap(diff=>[1,3,5].map(hp=>[`aram-${diff}-${hp}`,`ARAM · ${diff==='easy'?'Easy':'Hard'} · ${hp} HP`]))];
 async function open(){
  const current=++request;
  modal('global-records','GLOBAL RECORDS',`<div class="record-tabs"><button data-shell="records">Personal</button><button class="active" data-global-records>Global</button></div><p class="global-note">Your chosen username is public. Renaming keeps your rank and records. Results are community submissions, not Riot rankings.</p><div class="global-options"><label>Leaderboard <select id="globalBoard">${titles.map(([v,n])=>`<option value="${v}" ${board===v?'selected':''}>${n}</option>`).join('')}</select></label><span>Best result per player · Top 50</span></div><div id="globalResults" role="status">Loading global records…</div>`);
  document.querySelector('#globalBoard').onchange=e=>{board=e.target.value;open();};
  try{const data=await client.board(board);if(current!==request||!document.querySelector('#globalResults'))return;
   document.querySelector('#globalResults').innerHTML=`<div class="global-scroll"><table class="global-table"><thead><tr><th>#</th><th>PLAYER</th><th>CHAMPION</th><th>${board==='challenges'?'DODGE RATE':'SCORE'}</th></tr></thead><tbody>${(data.rows||[]).map((r,i)=>`<tr class="${r.id===client.id?'own':''}"><td>${i+1}</td><td><img class="rank-icon" src="${rankImage(r.rank)}" alt="${esc(TIERS[r.rank])}"><strong>${esc(r.name)}</strong><small>${esc(TIERS[r.rank])} · Training level ${xpLevel(Number(r.xp)).level}</small></td>${leaderboardRun(r,board)}</tr>`).join('')}</tbody></table></div>${!data.rows?.length?'<p class="journal-empty">No qualifying runs yet. Complete a ranked route or survive 15 seconds in ARAM to join this board.</p>':''}<div class="journal-section"><h3>GLOBAL ACHIEVEMENTS</h3><span>Players who earned each achievement</span></div><div class="global-feats">${STAGE_ACHIEVEMENTS.map(a=>`<article><img src="${a.icon}" alt=""><span>${a.name}</span><b>${Number(data.achievements?.[a.id]||0).toLocaleString()}</b></article>`).join('')}</div>`;
  }catch{if(current===request&&document.querySelector('#globalResults'))document.querySelector('#globalResults').innerHTML='<p class="journal-empty">Global records are temporarily unavailable. Your personal progress is still saved in this browser.</p><button data-global-records>Retry</button>';}
 }
 document.addEventListener('click',e=>{if(e.target.closest('[data-global-records]'))open();});
 return {client,open,start(){launched=false;client.cancel();},onState(s){if(!launched&&s.mode==='play'){const settings=runSettings(s,names);if(settings){launched=true;client.start(settings,getName(),getCompleted());}}},finish(s){const note=document.createElement('p');note.className='autosave-note';note.textContent='Saving global result…';document.querySelector('#modalCard')?.append(note);return client.finish(runResult(s),getName()).then(r=>{note.textContent=client.status;return r;});},rename:name=>client.rename(name),tabs:'<div class="record-tabs"><button class="active" data-shell="records">Personal</button><button data-global-records>Global rankings & achievements</button></div>'};
}
