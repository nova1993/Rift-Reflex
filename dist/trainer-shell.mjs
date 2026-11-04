import {bindControl,keyLabel,moveLabel,viewButton} from './controls.mjs';
import {browserStorage} from './browser-storage.mjs';
import {mountGlobalRecords} from './global-records.mjs';
import {mountTrainingXp} from './training-xp.mjs';
import {createArenaMode} from './arena-mode.mjs';
import {tierAvailable,tierCompleted,tierRequirement,progressionMessage,rankWindow,rankImage} from './lobby-ranks.mjs';
import {profileCrestMarkup} from './profile-crest.mjs';
import {championDifficulty,difficultyStars} from './champion-difficulty.mjs';
import {objectiveHud} from './objective-hud.mjs';
import {resultRankMarkup,nextTier,canAdvanceTier} from './result-rank.mjs';
import {createPlaytimeTracker,formatPlaytime,playtimeTotal} from './playtime.mjs';
import {frameMarkup} from './frame.mjs';
import {mountAchievements} from './achievements.mjs';
import {awardStageAchievements,stageAchievementCards,mountStageAchievementNotice} from './stage-achievements.mjs';
import {BUILD_MODE,TIERS,TIMES,LIMITS,RATES,PATCH,cleanProfile,readProfile,applyResult,restoreServerRank} from './progression.mjs';
const $=s=>document.querySelector(s);
const el=(tag,attrs={},html='')=>{const n=document.createElement(tag);for(const[k,v]of Object.entries(attrs))n.setAttribute(k,v);n.innerHTML=html;return n;};
const esc=s=>String(s).replace(/[&<>"']/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]));
const recordStage=r=>r.infinite?'Infinite':r.practice?'Practice':r.preset==='level6-route-v1'?`Route ${r.completedLocations}/3`:`Previous stage ${r.stage+1}`;
const icons={achievements:'M7 3h10v6a5 5 0 0 1-10 0V3Z M7 5H3v3a5 5 0 0 0 5 5 M17 5h4v3a5 5 0 0 1-5 5 M12 14v5 M7 21h10',home:'M7 3 21 12 7 21Z',champions:'M8 9a4 4 0 1 0 8 0a4 4 0 1 0-8 0 M4 21v-2a6 6 0 0 1 6-6h4a6 6 0 0 1 6 6v2',arenas:'m3 5 6-2 6 2 6-2v16l-6 2-6-2-6 2V5Z M9 3v16 M15 5v16',records:'M5 3h14v18H5V3Z M9 8h6 M9 12h6 M9 16h4',settings:'M4 6h16 M4 12h16 M4 18h16 M8 3v6 M16 9v6 M10 15v6'};
const icon=name=>`<svg viewBox="0 0 24 24" aria-hidden="true"><path d="${icons[name]}"/></svg>`;
export function mountTrainer(api){
 let checkpointSeen=0,currentRunAwards=[],advanceAwards=[];
 const achievementNotice=mountStageAchievementNotice();
 api.saved.pattern=1;
 const trackPlaytime=createPlaytimeTracker();let unsavedPlaytime=0;
 let cursorScale=-1,travelTarget=null,travelFollow=false;
 const objectivePaths={
  dragon:'M7 33 2 15l16 7 7-17 7 12 8-12 6 17 16-7-5 18-13-4-4 12 8 8-16 10-16-10 8-8-4-12Z M25 29l7 5 7-5 M32 34v10 M26 48h12',
  baron:'M12 45 8 12l13 13 11-20 11 20 13-13-4 33-20 14Z M21 35l6 4 M43 35l-6 4 M25 49h14',
  lane:'M13 54 30 9h20L33 54Z M22 54 39 9 M10 54h27 M27 9h27',
  river:'M10 12c32-9 47 7 25 19S11 50 53 52 M10 23c20-6 25-2 15 4S0 60 53 62'
 };
 let profileMode=BUILD_MODE,profile=readProfile(browserStorage,profileMode),tier=profile.rank,stage=0,roster=[],uiAssets={},replay=[],lastSample=-1,runId=Date.now().toString(36),seenResult='',cameraPoint=null,mouse=[0,0],overUI=false;
 const trainingXp=mountTrainingXp();
 const globalRecords=mountGlobalRecords({modal:api.modal,getName:()=>profile.name,getCompleted:()=>profile.completed,names:api.names});
 let rankStart=rankWindow(tier)[0];
 const lockIcon='<svg viewBox="0 0 20 22" aria-hidden="true"><path d="M5 9V6a5 5 0 0 1 10 0v3M3 9h14v11H3zM10 13v3"/></svg>';
 let saveError='';
 const saveText=()=>saveError||'Progress saves automatically in this browser.';
 const saveNotice=()=>'<p class="autosave-note" data-save-status role="status">'+saveText()+'</p>';
 const write=()=>{try{browserStorage.setItem('rift-reflex-v4-'+profileMode,JSON.stringify(profile));saveError='';}catch{saveError='Browser storage is unavailable. Changes could not be saved.';$('#saveStatus').textContent=saveError;}document.querySelectorAll('[data-save-status]').forEach(n=>{n.textContent=saveText();n.classList.toggle('save-error',!!saveError);});updateProfile();return !saveError;};
 const header=$('#menu header');
 header.querySelector('.brand').innerHTML='<img src="assets/reflex-diff-logo.svg" alt=""> <span>REFLEX DIFF</span>';
 header.append(el('div',{class:'profile-summary'},'<button id="rankProfile" aria-label="Open training profile"><span class="profile-medallion"></span><small id="earnedRankName">Copper</small></button><button id="displayName" type="button" title="Click to edit your name" aria-label="Edit player name">Summoner</button><input id="profileNameInput" aria-label="Player name" maxlength="24" autocomplete="off" spellcheck="false" hidden><span id="profileNameFeedback" class="sr-only" role="status"></span>'));
 const nav=el('aside',{class:'home-rail','aria-label':'Main navigation'},[['home','Play'],['champions','Champions'],['achievements','Achievements'],['records','Records'],['settings','Settings']].map(([key,name])=>`<button data-shell="${key}" class="${key==='home'?'active':''}" aria-label="${name}">${icon(key)}<span>${name}</span></button>`).join(''));
 header.append(nav);
 const achievements=mountAchievements({modal:api.modal,getProfile:()=>profile,portrait:name=>api.portrait(api.names.indexOf(name))});$('.champion-panel .eyebrow').textContent='YOUR CHAMPION';$('.champion-panel h2').textContent='';
 $('.location-panel .eyebrow').textContent='TRAINING GROUNDS';$('.location-panel h2').textContent='Training';
 const mode=el('div',{class:'training-kind'},'<span class="training-mode-label"><i aria-hidden="true"></i>Challenges</span>');
 $('.location-panel h2').after(mode);
 mode.after(el('button',{id:'tierPicker',class:'tier-picker','data-shell':'tiers'},''));
 $('#tierPicker').after(el('div',{id:'stagePicker',class:'stage-picker'},''));
 $('#stagePicker').remove();
 $('#tierPicker').before(el('label',{class:'section-label',for:'tierPicker'},'TRAINING TIER'));
 $('#tierPicker').after(el('div',{id:'passRules',class:'pass-rules'},''));


 $('.hero-card').append(el('div',{id:'menuSummoners',class:'menu-summoners'}));
 $('#arena').closest('label').before(el('button',{class:'arena-picker',id:'arenaPicker',disabled:'',type:'button'},''));
 $('#arena').closest('label').hidden=true;
 $('#progression').checked=false;api.saved.progression=false;$('#progression').closest('label').hidden=true;
 $('.location-panel').append($('#builds').parentElement.querySelector('.build-heading'));$('.location-panel').append($('#builds'));$('.location-panel').append($('#startBtn'));
 $('.hero-card .muted')?.remove();$('#zoneIntel').hidden=true;
 $('.location-panel h2').insertAdjacentHTML('beforebegin','<p class="lobby-kicker">PLAY / SOLO TRAINING</p>');
 $('#arenaPicker').after(el('section',{id:'modeBrief',class:'mode-brief','aria-live':'polite'}));
 $('#modeBrief').after(el('button',{class:'coop-coming',disabled:'',type:'button','aria-label':'Co-op — Coming soon'},'<span class="coop-icon" aria-hidden="true">'+icon('champions')+'</span><span><strong>Co-op</strong><small>Train together</small></span><b>COMING SOON</b>'));

 const heading=el('div',{class:'training-heading'});$('.location-panel').prepend(heading);const headingText=el('div');heading.append(headingText);headingText.append($('.lobby-kicker'),$('.location-panel h2'));$('.lobby-kicker').textContent='SOLO TRAINING';heading.append(mode);
 const rankCard=el('section',{class:'rank-showcase','aria-label':'Training rank'});heading.after(rankCard);const rankTop=el('div',{class:'rank-top'});rankCard.append(rankTop);rankTop.append($('.section-label[for="tierPicker"]'),$('#tierPicker'));rankCard.append(el('div',{id:'selectedRank',class:'selected-rank','aria-live':'polite'}));rankCard.append(el('div',{class:'rank-carousel'},'<button type="button" data-rank-page="-1" aria-label="Previous training ranks">‹</button><div id="rankRail"></div><button type="button" data-rank-page="1" aria-label="Next training ranks">›</button>'));rankCard.append(el('p',{id:'rankNotice',class:'rank-notice',role:'status'}));
 const progressionRail=el('section',{class:'lobby-progression','aria-label':'Rank progression'},'<h2><span aria-hidden="true">✦</span> RANK PROGRESSION</h2>');progressionRail.append(rankCard.querySelector('.rank-carousel'));$('.menu-grid').append(progressionRail);
 const arenaMode=createArenaMode({modal:api.modal,onChange:()=>{const changed=syncArena();render();api.renderMenu();if(changed)api.send('select');}});
 // Each mode owns its map; legacy saved choices must not leak across modes.
 function syncArena(){const arena=arenaMode.active?1:0,changed=api.saved.arena!==arena;api.saved.arena=arena;$('#arena').innerHTML=`<option value="${arena}">${arena?'Howling Abyss':'Summoner’s Rift'}</option>`;api.mapSource();return changed;}
 syncArena();
 $('#modeBrief').hidden=true;
 $('#menu footer').firstElementChild.textContent='REFLEX DIFF · UNOFFICIAL FAN TRAINER';
 $('.minimap').append(el('button',{id:'cameraLock',class:'camera-lock','aria-label':'Toggle camera lock',title:'Camera lock · Y'},'<img id="cameraLockImage" alt=""><span>Y</span>'));
 $('#hud').append(el('div',{id:'objectiveAlert',class:'objective-alert',hidden:''},'<div class="objective-art" aria-hidden="true"></div><div class="objective-symbol"><svg viewBox="0 0 64 64" aria-hidden="true"><path id="objectiveSymbol"></path></svg></div><div class="objective-copy"><span id="objectiveTitle"></span><strong id="objectivePhase"></strong><small id="objectiveInstruction"></small></div><b id="objectiveClock"></b><button id="objectiveMove" type="button">MOVE TO MARKER <span>↗</span></button>'));
 $('#objectiveMove').onclick=()=>{const s=api.getState();if(s?.mode==='play'&&(s.drill?.phase===0||s.drill?.outside>0)){travelTarget=s.drill.objective;travelFollow=true;}};
 $('#hud').append(el('div',{id:'resumeCountdown',hidden:''}));
 $('#hud').append(el('div',{id:'crowdControl',role:'status',hidden:''}));
 document.body.append(el('input',{id:'avatarFile',type:'file',accept:'image/png,image/jpeg,image/webp',hidden:''}));
 $('#runHint').hidden=true;
 $('#modelStatus').setAttribute('role','status');
 const applySettings=()=>{document.documentElement.style.setProperty('--hud-scale',profile.settings.hudScale);document.documentElement.style.setProperty('--cursor-scale',profile.settings.cursorSize);$('#cameraLock').setAttribute('aria-pressed',String(profile.settings.locked));if(cursorScale!==profile.settings.cursorSize){cursorScale=profile.settings.cursorSize;const pointer=new Image();pointer.onload=()=>{const scale=cursorScale/4,c=document.createElement('canvas');c.width=c.height=Math.round(128*scale);c.getContext('2d').drawImage(pointer,0,0,c.width,c.height);document.querySelector('#game').style.cursor='url('+c.toDataURL()+') '+Math.round(8*scale)+' '+Math.round(8*scale)+', default';};pointer.src='assets/ui-original/cursors/hover_precise.png';}$('#cameraLock').title=(profile.settings.locked?'Unlock':'Lock')+' camera · '+profile.settings.lockKey.replace('Key','');const icon=profile.settings.locked?'camera-locked':'camera-unlocked';$('#cameraLockImage').src=`assets/ui-original/camera/${profile.settings.locked?'locked':'unlocked'}-default.png`;};
 function updateProfile(){
  $('#displayName').textContent=profile.name;$('#earnedRankName').textContent=TIERS[profile.rank];
  const crest=$('.profile-medallion'),avatar=profile.avatar||api.portrait(api.saved.champ),crestKey=profile.rank+'|'+avatar;
  if(crest.dataset.key!==crestKey){crest.innerHTML=profileCrestMarkup(profile.rank,avatar);crest.dataset.key=crestKey;}
  $('#rankProfile').classList.toggle('unranked',profile.rank===0);
  $('#rankProfile').setAttribute('aria-label',profile.name+', '+TIERS[profile.rank]+' training rank. Open profile');
  $('#rankProfile').title='Earned training rank: '+TIERS[profile.rank];
  $('#menuSummoners').innerHTML=[['Flash','SummonerFlash.png',keyLabel(profile.settings.flashKey)],['Ghost','SummonerHaste.png',keyLabel(profile.settings.ghostKey)]].map(([name,file,key])=>'<span><img src="assets/'+file+'" alt="'+name+'"><kbd>'+key+'</kbd><b>'+name+'</b></span>').join('');
  applySettings();
 }
 function render(){
  $('#tierPicker').hidden=false;
  $('#tierPicker').innerHTML='<span>All Ranks</span><b>⌄</b>';
  $('#selectedRank').innerHTML=('<img src="'+rankImage(tier)+'" alt="'+TIERS[tier]+' emblem">')+'<div><h3>'+TIERS[tier]+'</h3><p>'+progressionMessage(profile,tier)+'</p></div>';
  $('#rankRail').innerHTML=TIERS.slice(rankStart,rankStart+5).map((name,j)=>tierButton(j+rankStart)).join('');
  $('[data-rank-page="-1"]').disabled=rankStart===0;$('[data-rank-page="1"]').disabled=rankStart>=TIERS.length-5;
  $('#passRules').innerHTML='<div class="session-metrics"><span><b>'+TIMES[tier]+'<em>s</em></b><small>Combat time</small></span><span><b>'+LIMITS[tier]+'</b><small>Hits allowed</small></span><span><b>'+RATES[tier]+'<em>%</em></b><small>Dodge goal</small></span></div>';
  $('#startBtn').innerHTML='START TRAINING'+' <span aria-hidden="true">↗</span>';
  $('#arenaPicker').innerHTML='<img src="'+(arenaMode.active?'assets/maps/howling-abyss/minimap.png':'assets/rift/minimap.png')+'" alt=""><span><small>ARENA</small>'+(arenaMode.active?'Howling Abyss':'Summoner’s Rift')+'<small class="arena-note">Challenges · Ranked route</small></span>';
  for(const selector of ['#championLevel','#duration'])$(selector).closest('label').hidden=true;
  $('#builds').hidden=true;$('.build-heading').hidden=true;$('#locations').hidden=true;
  updateProfile();arenaMode.render();
 }
 function journalSummary(){return trainingXp.summary()+`<div class="journal-summary"><div><small>TIME PLAYED</small><strong>${formatPlaytime(playtimeTotal(profile.playtime))}</strong></div><div><small>SAVED SESSIONS</small><strong>${profile.records.length}</strong></div><div><small>BEST STREAK</small><strong>${Math.max(0,...profile.records.map(r=>r.best))}</strong></div></div>`;}
 function recordCards(records){return '<div class="training-records">'+(records.map(r=>{const total=r.dodged+r.hits,rate=total?Math.round(r.dodged*100/total):0,outcome=r.infinite?'Survival':r.practice?'Practice':r.passed?'Completed':'Not passed',index=api.names.indexOf(r.champion);return `<article class="training-record"><img src="${esc(api.portrait(Math.max(0,index)))}" alt=""><div class="record-champion"><b>${esc(r.champion)}</b><span>${TIERS[r.tier]} · ${recordStage(r)}</span></div><span class="record-outcome ${r.passed&&!r.practice&&!r.infinite?'completed':''}">${outcome}</span><div class="record-number"><strong>${rate}%</strong><small>${r.dodged} / ${total} dodged</small></div><div class="record-time"><strong>${formatPlaytime(r.seconds)}</strong><small>Combat time</small></div></article>`;}).join('')||'<p class="journal-empty">Your first training session will appear here.</p>')+'</div>';}
 function profilePanel(){
  api.modal('profile',esc(profile.name),`<div class="profile-hero" data-earned-tier="${profile.rank}"><img class="profile-avatar" src="${profile.avatar||api.portrait(api.saved.champ)}" alt=""><img class="profile-earned-emblem" src="${rankImage(profile.rank)}" alt="${TIERS[profile.rank]} emblem"><div><small>EARNED TRAINING RANK</small><h3>${TIERS[profile.rank]}</h3><p>Complete the full route to earn the next rank.</p></div></div>${journalSummary()}<div class="journal-section"><h3>RECENT TRAINING</h3><span>Latest ${Math.min(8,profile.records.length)} sessions</span></div>${recordCards(profile.records.slice(0,8))}${saveNotice()}<div class="dialog-actions profile-actions"><button data-shell="edit-name">Edit name</button><button data-shell="avatar">Change avatar</button><button class="profile-reset" data-shell="reset">Reset progress</button></div>`);
 }
 function championPanel(){api.modal('catalogue','CHAMPION CATALOGUE','<p class="difficulty-explainer">Easiest to hardest · More stars mean harder dodging. Ratings reflect the defensive tools available in this trainer.</p><input id="championSearch" placeholder="Search champions" aria-label="Search champions"><label class="catalogue-filter"><input type="checkbox" id="readyOnly"> Playable only</label><div id="rosterGrid" class="roster-grid"></div>');renderCatalogue();$('#championSearch').oninput=renderCatalogue;$('#readyOnly').onchange=renderCatalogue;}
 function renderCatalogue(){if(!$('#rosterGrid'))return;const q=$('#championSearch').value.toLowerCase(),only=$('#readyOnly').checked;const rows=roster.length?roster:api.names.map(name=>({name,id:name,portrait:`assets/champion-${name}.png`}));$('#rosterGrid').innerHTML=rows.slice().sort((a,b)=>(championDifficulty(a.name)?.order??999)-(championDifficulty(b.name)?.order??999)||a.name.localeCompare(b.name)).filter(c=>c.name.toLowerCase().includes(q)&&(!only||api.names.includes(c.name))).map(c=>{const i=api.names.indexOf(c.name);return `<button class="catalogue-champ" ${i<0?'disabled':''} data-ready-champ="${i}" aria-label="${esc(c.name)}${i<0?' Coming Soon':', '+championDifficulty(c.name).stars+' of 5 difficulty stars'}"><img loading="lazy" src="${esc(c.portrait)}" alt=""><b>${esc(c.name)}</b>${i<0?'<small>COMING SOON</small>':difficultyStars(c.name)+'<small>'+championDifficulty(c.name).label+'</small>'}</button>`;}).join('');}
 function tierButton(i){const locked=!tierAvailable(profile,i),done=tierCompleted(profile,i);return '<button type="button" data-tier="'+i+'" aria-label="'+TIERS[i]+(locked?', locked':done?', completed':', available')+'" aria-disabled="'+locked+'" aria-pressed="'+(i===tier)+'" class="tier-option '+(locked?'locked ':done?'completed ':'')+(i===tier?'selected ':'')+(i===profile.rank?'current':'')+'" title="'+(locked?tierRequirement(i):progressionMessage(profile,i))+'">'+('<img src="'+rankImage(i)+'" alt="">')+'<b>'+TIERS[i]+'</b>'+(locked?'<span class="tier-lock">'+lockIcon+'</span>':done?'<span class="tier-check" aria-label="Completed">✓</span>':'')+'</button>';}
 function tiers(){api.modal('tiers','TRAINING RANKS','<p id="tierRequirement" class="dialog-intro" role="status">'+progressionMessage(profile,profile.rank)+'</p><div class="tier-grid">'+TIERS.map((_,i)=>tierButton(i)).join('')+'</div>');}

 function controlHelp(){return `${moveLabel(profile.settings)} to move or hold to steer; click a caster to attack in ARAM. S stops movement. ${keyLabel(profile.settings.flashKey)}: Flash · ${keyLabel(profile.settings.ghostKey)}: Ghost. ${keyLabel(profile.settings.lockKey)} toggles camera lock; hold ${keyLabel(profile.settings.followKey)} to follow. Scroll to zoom.`;}
 function syncControls(message=''){
  document.querySelectorAll('[data-shortcut],[data-binding]').forEach(n=>{n.value=keyLabel(profile.settings[n.dataset.shortcut||n.dataset.binding]);});
  document.querySelectorAll('[data-control-help]').forEach(n=>n.textContent=controlHelp());
  if($('#controlFeedback'))$('#controlFeedback').textContent=message;
  api.controlsChanged?.();
 }
 function controlsHtml(){return `<section class="input-settings" aria-label="Mouse and shortcuts"><h3>CONTROLS</h3><label class="setting"><span>Swap left/right mouse buttons<small>Switch movement and champion-preview dragging.</small></span><input type="checkbox" data-pref="swapMouseButtons" ${profile.settings.swapMouseButtons?'checked':''}></label><div class="summoner-shortcuts">${[['flashKey','Flash','SummonerFlash.png'],['ghostKey','Ghost','SummonerHaste.png']].map(([id,name,image])=>`<label><img src="assets/${image}" alt=""><span>${name}<small>Click the key, then press a new one</small></span><input type="text" readonly data-shortcut="${id}" value="${keyLabel(profile.settings[id])}" aria-label="${name} shortcut" aria-describedby="controlFeedback" translate="no"></label>`).join('')}</div><button type="button" data-shell="swap-summoners">Swap Flash / Ghost keys</button><p id="controlFeedback" role="status">Changes save automatically. Q, W, E, R, S and P stay reserved.</p></section>`;}
 function settingsHtml(){return `<div class="shell-settings"><label>Camera sensitivity<input type="range" data-pref="cameraSensitivity" min="0.5" max="2" step="0.1" value="${profile.settings.cameraSensitivity}"></label><label>Edge-scroll speed<input type="range" data-pref="edgeSpeed" min="5" max="45" step="1" value="${profile.settings.edgeSpeed}"></label><label>Held-click interval (ms)<input type="number" data-pref="steerMs" min="35" max="150" value="${profile.settings.steerMs}"></label><label>HUD scale<input type="range" data-pref="hudScale" min="0.75" max="1.3" step="0.05" value="${profile.settings.hudScale}"></label><label>Cursor scale<input type="range" data-pref="cursorSize" min="0.75" max="1.75" step="0.05" value="${profile.settings.cursorSize}"></label><label>Lock camera key<input data-binding="lockKey" value="${profile.settings.lockKey.replace('Key','')}" maxlength="1"></label><label>Temporary follow key<input data-binding="followKey" value="${profile.settings.followKey==='Space'?'Space':profile.settings.followKey.replace('Key','')}" maxlength="5"></label>${['master','effects','voices','music'].map(k=>`<label>${k==='master'?'MASTER VOLUME':k.toUpperCase()}<input type="range" data-pref="${k}" min="0" max="1" step="0.05" value="${profile.settings[k]}"></label>`).join('')}<p class="dialog-intro">Your camera follow key highlights your champion while held; release restores the chosen lock mode. Music is silent until an original track is supported.</p><button data-shell="audio-test">ORIGINAL SPELL AUDIO</button>${saveNotice()}</div>`;}
 function replayPanel(){const frames=replay.slice();if(!frames.length)return;api.modal('replay','LAST ENCOUNTER REPLAY','<canvas id="replayCanvas" width="700" height="420"></canvas><input id="replayScrub" type="range" min="0" value="0" max="'+(frames.length-1)+'"><p class="dialog-intro">Recorded world positions and collision radii. Cyan: movement path. Gold: champion. Red: active projectile hitbox. Rendering sampled at 10 Hz; simulation runs at 60 Hz.</p>');const paint=()=>{const i=+$('#replayScrub').value,f=frames[i],ctx=$('#replayCanvas').getContext('2d'),center=f.pos;ctx.fillStyle='#06131b';ctx.fillRect(0,0,700,420);const p=v=>[350+(v[0]-center[0])*15,210-(v[1]-center[1])*15];ctx.strokeStyle='#55c6ce';ctx.beginPath();for(const x of frames.slice(Math.max(0,i-60),i+1)){const v=p(x.pos);ctx.lineTo(...v);}ctx.stroke();ctx.fillStyle='#ead4a0';ctx.beginPath();ctx.arc(350,210,0.45*15,0,Math.PI*2);ctx.fill();for(const t of f.threats||[]){const v=p(t.pos);ctx.strokeStyle='#f26a60';ctx.beginPath();ctx.arc(...v,t.radius*15,0,Math.PI*2);ctx.stroke();}};$('#replayScrub').oninput=paint;paint();}
 document.addEventListener('click',e=>{const b=e.target.closest('button');if(!b)return;
  if(b.dataset.rankPage){rankStart=Math.max(0,Math.min(TIERS.length-5,rankStart+Number(b.dataset.rankPage)));render();return;}
  if(b.dataset.tier!==undefined){const selected=Number(b.dataset.tier);if(!tierAvailable(profile,selected)){const message=tierRequirement(selected);$('#rankNotice').textContent=message;$('#selectedRank p').textContent=message;if($('#tierRequirement'))$('#tierRequirement').textContent=message;return;}tier=selected;rankStart=rankWindow(tier)[0];stage=0;$('#rankNotice').textContent='';api.closeModal();render();return;}
  if(b.dataset.readyChamp!==undefined&&!b.disabled){const i=+b.dataset.readyChamp;if(i<0||i>=api.names.length)return;api.saved.champ=i;api.closeModal();api.renderMenu();api.send('select');render();return;}
  const a=b.dataset.shell;if(a==='swap-summoners'){[profile.settings.flashKey,profile.settings.ghostKey]=[profile.settings.ghostKey,profile.settings.flashKey];profile=cleanProfile(profile,profileMode);write();syncControls('Flash and Ghost shortcuts swapped.');}if(a==='champions')championPanel();if(a==='tiers')tiers();if(a==='records')api.records();if(a==='achievements')achievements.open();if(a==='settings')api.settings();if(a==='home')api.closeModal();if(a==='replay')replayPanel();
  if(['home','champions','achievements','records','settings'].includes(a))nav.querySelectorAll('button').forEach(n=>n.classList.toggle('active',n.dataset.shell===a));
  if(a==='reset')api.modal('reset','RESET THIS PROFILE?',`<p>Clear ${esc(profileMode)} rank, records, name and avatar? This removes the saved progress in this browser.</p><div class="dialog-actions"><button data-action="close">CANCEL</button><button data-shell="confirm-reset">RESET ${esc(profileMode).toUpperCase()}</button></div>`);
  if(a==='confirm-reset'){profile=cleanProfile({},profileMode);tier=0;rankStart=0;write();api.closeModal();render();}
  if(a==='edit-name'){api.closeModal();editName();}if(a==='avatar')$('#avatarFile').click();if(a==='audio-test')api.audioTest?.();
 });
 function editName(){const input=$('#profileNameInput');input.value=profile.name;input.hidden=false;$('#displayName').hidden=true;$('#profileNameFeedback').textContent='Type your name. Enter saves; Escape cancels.';input.focus({preventScroll:true});input.select();}
 function finishNameEdit(save,focus=false){const input=$('#profileNameInput');if(input.hidden)return;input.hidden=true;$('#displayName').hidden=false;if(save){const name=input.value.replace(/[<>\u0000-\u001f]/g,'').trim().slice(0,24);if(name&&name!==profile.name){profile.name=name;const saved=write();globalRecords.rename(name).then(ok=>{if(!ok)$('#profileNameFeedback').textContent='Name saved here. Global update will retry on your next run.';});$('#profileNameFeedback').textContent=saved?'Name saved.':saveError;}else $('#profileNameFeedback').textContent='';}else $('#profileNameFeedback').textContent='Name change cancelled.';if(focus)$('#displayName').focus({preventScroll:true});}
 $('#displayName').onclick=editName;
 $('#profileNameInput').addEventListener('keydown',e=>{if(e.key==='Enter'||e.key==='Escape'){e.preventDefault();e.stopPropagation();finishNameEdit(e.key==='Enter',true);}});
 $('#profileNameInput').addEventListener('blur',()=>finishNameEdit(true));
 $('#rankProfile').onclick=profilePanel;
 $('#avatarFile').onchange=async e=>{try{const f=e.target.files?.[0];if(!f)return;if(!['image/png','image/jpeg','image/webp'].includes(f.type)||f.size>4*1024*1024)throw Error('Use a PNG, JPEG or WebP below 4 MB.');const bitmap=await createImageBitmap(f);if(bitmap.width>12000||bitmap.height>12000){bitmap.close();throw Error('Image dimensions are too large.');}const c=document.createElement('canvas');c.width=c.height=192;const ctx=c.getContext('2d');const scale=Math.max(192/bitmap.width,192/bitmap.height);ctx.drawImage(bitmap,(192-bitmap.width*scale)/2,(192-bitmap.height*scale)/2,bitmap.width*scale,bitmap.height*scale);bitmap.close();profile.avatar=c.toDataURL('image/webp',0.8);write();}catch(err){api.modal('error','AVATAR NOT SAVED',`<p>${esc(err.message)}</p>`);}finally{e.target.value='';}};
 for(const [event,state]of [['pointerenter','hover'],['pointerleave','default'],['pointerdown','pressed'],['pointerup','hover']])$('#cameraLock').addEventListener(event,()=>{$('#cameraLockImage').src='assets/ui-original/camera/'+(profile.settings.locked?'locked':'unlocked')+'-'+state+'.png';});
 $('#cameraLock').onclick=()=>{profile.settings.locked=!profile.settings.locked;write();};
 document.addEventListener('input',e=>{
  if(e.target.dataset.pref){const k=e.target.dataset.pref;profile.settings[k]=e.target.type==='checkbox'?e.target.checked:+e.target.value;profile=cleanProfile(profile,profileMode);write();if(k==='swapMouseButtons')syncControls('Mouse buttons updated.');}
 });
 document.addEventListener('change',e=>{
  const action=e.target.dataset.binding;if(!action)return;
  const text=e.target.value.trim().toUpperCase(),code=text==='SPACE'?'Space':/^[0-9]$/.test(text)?'Digit'+text:'Key'+text;
  const result=bindControl(profile.settings,action,code);
  if(result.error){e.target.value=keyLabel(profile.settings[action]);syncControls(result.error);return;}
  profile.settings=result.settings;write();syncControls('Shortcut saved.');
 });
 document.addEventListener('keydown',e=>{
  const action=e.target.dataset.shortcut;if(!action)return;
  if(e.code==='Tab')return;
  e.preventDefault();e.stopPropagation();
  if(e.code==='Escape'){e.target.blur();return;}
  const result=e.ctrlKey||e.altKey||e.metaKey||e.shiftKey?{error:'Press a single letter or number without modifiers.'}:bindControl(profile.settings,action,e.code);
  if(result.error){syncControls(result.error);return;}
  profile.settings=result.settings;write();syncControls('Shortcut saved.');e.target.blur();
 });
 document.addEventListener('pointermove',e=>{mouse=[e.clientX,e.clientY];overUI=!!e.target.closest('button,input,select,#modal,.spellbar,.minimap');});
 $('#map').onpointerdown=e=>{if(e.button!==viewButton(profile.settings))return;const rect=e.target.getBoundingClientRect();cameraPoint=[(e.clientX-rect.left)/rect.width*148-75,(1-(e.clientY-rect.top)/rect.height)*148-75];profile.settings.locked=false;write();};
 document.addEventListener('keydown',e=>{if(e.target.closest('input,select,textarea')||api.getState()?.mode!=='play'||e.repeat)return;if(e.code===profile.settings.lockKey){e.preventDefault();profile.settings.locked=!profile.settings.locked;write();}});
 fetch('assets/ui-original/roster.json').then(r=>r.ok?r.json():[]).then(data=>{roster=(Array.isArray(data)?data:data.champions||[]).map(c=>({...c,portrait:"assets/ui-original/"+c.portrait}));renderCatalogue();}).catch(()=>{});
 window.addEventListener('pagehide',()=>{if(unsavedPlaytime>0)write();});
 render();
 // Recover the same browser identity's server rank after an owner adjustment or
 // interrupted save. Never overwrite higher local progress or an active tier.
 globalRecords.rename(profile.name).then(server=>{
  if(!server?.id||profileMode==='testing')return;
  const oldRank=profile.rank;
  profile=restoreServerRank(profile,server);trainingXp.ledger.restore(Number(server.xp));
  if((!api.getState()||api.getState().mode==='menu')&&tier===oldRank){tier=profile.rank;rankStart=rankWindow(tier)[0];}
  write();render();
 });
 return {
  selection(){return {tier,run_mode:arenaMode.active?'arena':profileMode};},
  canLaunch(){return arenaMode.active||tierAvailable(profile,tier);},
  onLaunch(){checkpointSeen=0;currentRunAwards=[];trainingXp.start();globalRecords.start();},
  advanceTier(s){if(!canAdvanceTier(s,profile.rank))return false;advanceAwards=[...currentRunAwards];tier=nextTier(s.drill,true);rankStart=rankWindow(tier)[0];stage=0;travelTarget=null;travelFollow=false;render();return true;},
  render,settingsHtml,controlsHtml,controlHelp,rankImage,records(){api.modal('records','TRAINING RECORDS',globalRecords.tabs+`${journalSummary()}<div class="journal-section"><h3>SESSION HISTORY</h3><span>Most recent first</span></div>${recordCards(profile.records)}${arenaMode.records()}${saveNotice()}`);},get profile(){return profile;},
  input(keys){const p=cameraPoint;cameraPoint=null;const destination=travelTarget;travelTarget=null;const margin=16,active=api.getState()?.mode==='play';return {world_target:active?destination:null,camera_locked:profile.settings.locked,camera_hold:keys.has(profile.settings.followKey)||travelFollow,champion_highlight:active&&keys.has(profile.settings.followKey),camera_point:p,camera_pan:active&&!overUI&&!travelFollow?[((mouse[0]>innerWidth-margin?1:0)-(mouse[0]<margin?1:0))*profile.settings.edgeSpeed*profile.settings.cameraSensitivity,((mouse[1]<margin?1:0)-(mouse[1]>innerHeight-margin?1:0))*profile.settings.edgeSpeed*profile.settings.cameraSensitivity]:[0,0],pattern:1,arena:0,run_mode:profileMode,duration:TIMES[tier],difficulty:tier===0?0:tier>=8?3:tier>=5?2:1,tier,challenge_stage:stage,earned_rank:profile.rank,seed:65712+tier*137+stage*19,...(arenaMode.input()||{})};},
  onState(s){
   arenaMode.onState(s);trainingXp.onState(s);globalRecords.onState(s);
   unsavedPlaytime+=trackPlaytime(profile.playtime,s,api.names[s.champ]);
   if(unsavedPlaytime>=10||unsavedPlaytime>0&&s.mode!=='play'){write();unsavedPlaytime=0;}
   if(s.mode==='menu'){travelFollow=false;travelTarget=null;return;}const d=s.drill;if(!d)return;if(d.phase!==0)travelFollow=false;
   if(advanceAwards.length&&s.mode==='play'){achievementNotice.show(advanceAwards,'NEXT TIER · PREVIOUS STAGE ACHIEVEMENTS');advanceAwards=[];}
   if(!d.visualReview&&profileMode!=='testing'&&['release','release-preview','arena'].includes(d.runMode)){
    const added=[];
    for(const checkpoint of d.achievementCheckpoints||[]){
     if(checkpoint.sequence<=checkpointSeen)continue;checkpointSeen=checkpoint.sequence;
     const reward=awardStageAchievements(profile.stageAchievements,{...checkpoint,mode:d.runMode==='arena'?'aram':'challenges',champion:api.names[s.champ],tier:d.tier,hard:d.combat?.hard,maxHp:d.combat?.maxHp});
     profile.stageAchievements=reward.earned;added.push(...reward.unlocked);
    }
    if(added.length){currentRunAwards.push(...added);const saved=write();achievements.onResult();
     if(s.mode==='play')achievementNotice.show(added,d.runMode==='arena'?`WAVE ${checkpointSeen} CLEARED · WAVE ${checkpointSeen+1}`:d.phase===0?`STAGE CLEARED · NEXT: ${d.location}`:'STAGE CLEARED',saved);
    }
   }
   const cc=s.mobility?.control,ccLabel=$('#crowdControl');ccLabel.hidden=!(cc?.remaining>0)||!['play','paused'].includes(s.mode);
   if(!ccLabel.hidden){ccLabel.textContent=`${cc.label} · ${cc.remaining.toFixed(1)}s`;ccLabel.dataset.kind=cc.stunned?'stun':cc.feared?'fear':'root';const p=s.controlScreen||[0,0];ccLabel.style.left=(50+p[0]/(innerWidth/innerHeight)*50)+'%';ccLabel.style.top=(50-p[1]*50)+'%';}
   const countdown=$('#resumeCountdown');countdown.hidden=!(s.resume>0);countdown.textContent=s.resume>0?`RESUMING ${Math.ceil(s.resume)}`:'';
   const view=objectiveHud(d,s.mode),objective=$('#objectiveAlert');objective.hidden=view.hidden;
   if(!objective.hidden){
    const {key,travel}=view,title=d.location;
    $('.objective-art').dataset.title=view.title;
    const units=Math.ceil(Math.hypot(s.pos[0]-d.objective[0],s.pos[1]-d.objective[1])*100);
    $('#objectiveSymbol').setAttribute('d',objectivePaths[key]);$('#objectiveTitle').textContent=title;
    $('#objectivePhase').textContent=`${travel?'REACH THE GOLD RING':'SURVIVE'} · ${d.challengeStage+1}/3`;
    $('#objectiveClock').textContent=view.clockText;
    $('#objectiveInstruction').textContent=view.instruction;
    objective.dataset.objective=key;objective.classList.toggle('pit-timer',view.illustrated);objective.classList.toggle('overtime',!!d.enraged);objective.classList.toggle('out-of-bounds',view.returning);
    $('#objectiveMove').hidden=!travel&&!view.returning;$('#objectiveMove').disabled=s.mode!=='play'||!s.trainingReady;
    objective.classList.toggle('urgent',view.urgent);
   }
   if(s.mode==='play'&&s.time<lastSample){replay=[];lastSample=-1;runId=Date.now().toString(36);}
   if(s.mode==='play'&&s.time-lastSample>=0.095){lastSample=s.time;replay.push({time:s.time,pos:s.pos,target:s.moveTarget,events:s.events,threats:d.threats||[]});if(replay.length>300)replay.shift();}
   if(['win','dead'].includes(s.mode)&&!d.visualReview){
    const id=runId+':'+s.time;if(seenResult===id)return;seenResult=id;
    globalRecords.finish(s);
    if(currentRunAwards.length){const box=el('section',{class:'result-stage-feats','aria-label':'Achievements completed this run'},'<h3>ACHIEVEMENTS UNLOCKED</h3>'+stageAchievementCards(currentRunAwards));const actions=$('#modalCard .dialog-actions');if(actions)actions.before(box);}
    if(d.runMode==='arena'){arenaMode.record(s,api.names[s.champ],id);write();return;}
    profile=applyResult(profile,{id,arena:d.arena,milestones:{cleanDodges:d.cleanDodges,jukeWindows:d.jukeWindows},profile:profileMode,patch:PATCH,champion:api.names[s.champ],tier:d.tier,stage:d.challengeStage,hits:d.hits,dodged:d.dodged,best:d.best,seconds:d.encounterTime,passed:d.passed,fatalHit:d.fatalHit,completedLocations:d.completedLocations,practice:d.runMode==='practice',infinite:d.runMode==='infinite',objective:d.reached,preset:d.runMode==='infinite'?'infinite-v1':d.runMode==='practice'?'assisted-level'+s.level:'level6-route-v1',date:new Date().toISOString()});write();
    if($('#modalCard .result-earned'))$('#modalCard .result-earned').innerHTML=resultRankMarkup(d,s.mode==='win',profile.rank);
    $('#modalCard .result-extra')?.append(el('button',{'data-shell':'replay'},'Review movement ↗'));
    achievements.onResult();
    const request=indexedDB.open('rift-reflex-replays',1);request.onupgradeneeded=()=>request.result.createObjectStore('latest');request.onsuccess=()=>{const db=request.result;const tx=db.transaction('latest','readwrite');tx.objectStore('latest').put({profile:profileMode,frames:replay},profileMode);tx.oncomplete=()=>db.close();tx.onerror=()=>db.close();};
   }
  }
 };
}
