import {tierAvailable,tierCompleted,tierRequirement,progressionMessage,rankWindow} from './lobby-ranks.mjs';
import {PROFILE_CRESTS} from './profile-crest-assets.mjs';
import {championDifficulty,difficultyStars} from './champion-difficulty.mjs';
import {objectiveHud} from './objective-hud.mjs';
import {resultRankMarkup,nextTier,canAdvanceTier} from './result-rank.mjs';
import {createPlaytimeTracker} from './playtime.mjs';
import {frameMarkup} from './frame.mjs';
import {mountAchievements} from './achievements.mjs';
import {BUILD_MODE,TIERS,TIMES,LIMITS,RATES,PATCH,cleanProfile,readProfile,applyResult,exportProfile,importProfile} from './progression.mjs';
const $=s=>document.querySelector(s);
const el=(tag,attrs={},html='')=>{const n=document.createElement(tag);for(const[k,v]of Object.entries(attrs))n.setAttribute(k,v);n.innerHTML=html;return n;};
const esc=s=>String(s).replace(/[&<>"']/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]));
const recordStage=r=>r.infinite?'Infinite':r.practice?'Practice':r.preset==='level6-route-v1'?`Route ${r.completedLocations}/3`:`Previous stage ${r.stage+1}`;
const icons={achievements:'M7 3h10v6a5 5 0 0 1-10 0V3Z M7 5H3v3a5 5 0 0 0 5 5 M17 5h4v3a5 5 0 0 1-5 5 M12 14v5 M7 21h10',home:'M7 3 21 12 7 21Z',champions:'M8 9a4 4 0 1 0 8 0a4 4 0 1 0-8 0 M4 21v-2a6 6 0 0 1 6-6h4a6 6 0 0 1 6 6v2',arenas:'m3 5 6-2 6 2 6-2v16l-6 2-6-2-6 2V5Z M9 3v16 M15 5v16',records:'M5 3h14v18H5V3Z M9 8h6 M9 12h6 M9 16h4',settings:'M4 6h16 M4 12h16 M4 18h16 M8 3v6 M16 9v6 M10 15v6'};
const icon=name=>`<svg viewBox="0 0 24 24" aria-hidden="true"><path d="${icons[name]}"/></svg>`;
export function mountTrainer(api){
 api.saved.pattern=1;
 const trackPlaytime=createPlaytimeTracker();let unsavedPlaytime=0;
 let cursorScale=-1,travelTarget=null,travelFollow=false;
 const objectivePaths={
  dragon:'M7 33 2 15l16 7 7-17 7 12 8-12 6 17 16-7-5 18-13-4-4 12 8 8-16 10-16-10 8-8-4-12Z M25 29l7 5 7-5 M32 34v10 M26 48h12',
  baron:'M12 45 8 12l13 13 11-20 11 20 13-13-4 33-20 14Z M21 35l6 4 M43 35l-6 4 M25 49h14',
  lane:'M13 54 30 9h20L33 54Z M22 54 39 9 M10 54h27 M27 9h27',
  river:'M10 12c32-9 47 7 25 19S11 50 53 52 M10 23c20-6 25-2 15 4S0 60 53 62'
 };
 let profileMode=BUILD_MODE,profile=readProfile(localStorage,profileMode),tier=profile.rank,stage=0,roster=[],uiAssets={},replay=[],lastSample=-1,runId='',seenResult='',cameraPoint=null,mouse=[0,0],overUI=false;
 let rankStart=rankWindow(tier)[0],championPage=0,lastChampion=-1;
 const lockIcon='<svg viewBox="0 0 20 22" aria-hidden="true"><path d="M5 9V6a5 5 0 0 1 10 0v3M3 9h14v11H3zM10 13v3"/></svg>';
 const write=()=>{try{localStorage.setItem('rift-reflex-v4-'+profileMode,JSON.stringify(profile));}catch{$('#saveStatus').textContent='Storage full or unavailable — export your save.';}updateProfile();};
 const rankImage=rank=>rank===0?'':`assets/ui-original/ranks/${TIERS[rank].toLowerCase()}.png`;
 const header=$('#menu header');
 header.querySelector('.brand').innerHTML='<img src="assets/rr-logo.svg" alt=""> <span>RIFT REFLEX</span>';
 header.append(el('div',{class:'profile-summary'},'<button id="rankProfile" aria-label="Open training profile"><span class="profile-medallion"><img id="profileAvatar" alt=""><img id="earnedBadge" alt=""><i class="profile-gem" aria-hidden="true"></i></span><span id="displayName">Summoner</span><small id="earnedRankName">Beginner</small></button>'));
 const nav=el('aside',{class:'home-rail','aria-label':'Main navigation'},[['home','Play'],['champions','Champions'],['achievements','Achievements'],['records','Records'],['settings','Settings']].map(([key,name])=>`<button data-shell="${key}" class="${key==='home'?'active':''}" aria-label="${name}">${icon(key)}<span>${name}</span></button>`).join(''));
 header.append(nav);
 const achievements=mountAchievements({modal:api.modal,getProfile:()=>profile,portrait:name=>api.portrait(api.names.indexOf(name))});$('.champion-panel .eyebrow').textContent='YOUR CHAMPION';$('.champion-panel h2').textContent='';
 $('.location-panel .eyebrow').textContent='TRAINING GROUNDS';$('.location-panel h2').textContent='Training';
 const mode=el('div',{class:'training-kind'},'<button class="selected" aria-pressed="true">Challenges</button>');
 $('.location-panel h2').after(mode);
 mode.after(el('button',{id:'tierPicker',class:'tier-picker','data-shell':'tiers'},''));
 $('#tierPicker').after(el('div',{id:'stagePicker',class:'stage-picker'},''));
 $('#stagePicker').remove();
 $('#tierPicker').before(el('label',{class:'section-label',for:'tierPicker'},'TRAINING TIER'));
 $('#tierPicker').after(el('div',{id:'passRules',class:'pass-rules'},''));


 $('.hero-card').append(el('div',{id:'menuSummoners',class:'menu-summoners'}));
 $('#arena').closest('label').before(el('button',{class:'arena-picker','data-shell':'arenas',id:'arenaPicker'},''));
 $('#arena').closest('label').hidden=true;
 $('#progression').checked=false;api.saved.progression=false;$('#progression').closest('label').hidden=true;
 $('.location-panel').append($('#builds').parentElement.querySelector('.build-heading'));$('.location-panel').append($('#builds'));$('.location-panel').append($('#startBtn'));
 $('.hero-card .muted')?.remove();$('#zoneIntel').hidden=true;
 $('.location-panel h2').insertAdjacentHTML('beforebegin','<p class="lobby-kicker">PLAY / SOLO TRAINING</p>');
 $('#arenaPicker').after(el('section',{id:'modeBrief',class:'mode-brief','aria-live':'polite'}));
 $('#modeBrief').after(el('button',{class:'coop-coming',disabled:'',type:'button','aria-label':'Co-op — Coming soon'},'<span class="coop-icon" aria-hidden="true">'+icon('champions')+'</span><span><strong>Co-op</strong><small>Train together</small></span><b>COMING SOON</b>'));

 const heading=el('div',{class:'training-heading'});$('.location-panel').prepend(heading);const headingText=el('div');heading.append(headingText);headingText.append($('.lobby-kicker'),$('.location-panel h2'));$('.lobby-kicker').textContent='SOLO TRAINING';heading.append(mode);
 const rankCard=el('section',{class:'rank-showcase','aria-label':'Training rank'});heading.after(rankCard);const rankTop=el('div',{class:'rank-top'});rankCard.append(rankTop);rankTop.append($('.section-label[for="tierPicker"]'),$('#tierPicker'));rankCard.append(el('div',{id:'selectedRank',class:'selected-rank','aria-live':'polite'}));rankCard.append(el('div',{class:'rank-carousel'},'<button type="button" data-rank-page="-1" aria-label="Previous training ranks">‹</button><div id="rankRail"></div><button type="button" data-rank-page="1" aria-label="Next training ranks">›</button>'));rankCard.append(el('p',{id:'rankNotice',class:'rank-notice',role:'status'}));
 $('#modeBrief').hidden=true;
 const carousel=$('.champion-panel');carousel.append(el('button',{class:'champion-prev','data-champion-page':'-1','aria-label':'Previous champions'},'‹'),el('button',{class:'champion-next','data-champion-page':'1','aria-label':'Next champions'},'›'),el('span',{id:'championPageStatus',class:'sr-only','aria-live':'polite'}));
 $('#menu footer').firstElementChild.textContent='RIFT REFLEX · UNOFFICIAL FAN TRAINER';
 $('.minimap').append(el('button',{id:'cameraLock',class:'camera-lock','aria-label':'Toggle camera lock',title:'Camera lock · Y'},'<img id="cameraLockImage" alt=""><span>Y</span>'));
 $('#hud').append(el('div',{id:'objectiveAlert',class:'objective-alert',hidden:''},'<div class="objective-art" aria-hidden="true"></div><div class="objective-symbol"><svg viewBox="0 0 64 64" aria-hidden="true"><path id="objectiveSymbol"></path></svg></div><div class="objective-copy"><span id="objectiveTitle"></span><strong id="objectivePhase"></strong><small id="objectiveInstruction"></small></div><b id="objectiveClock"></b><button id="objectiveMove" type="button">MOVE TO MARKER <span>↗</span></button>'));
 $('#objectiveMove').onclick=()=>{const s=api.getState();if(s?.mode==='play'&&(s.drill?.phase===0||s.drill?.outside>0)){travelTarget=s.drill.objective;travelFollow=true;}};
 $('#hud').append(el('div',{id:'resumeCountdown',hidden:''}));
 $('#hud').append(el('div',{id:'crowdControl',role:'status',hidden:''}));
 document.body.append(el('input',{id:'avatarFile',type:'file',accept:'image/png,image/jpeg,image/webp',hidden:''}));
 document.body.append(el('input',{id:'profileImport',type:'file',accept:'application/json,.json',hidden:''}));
 $('#runHint').hidden=true;
 if(api.saved.arena===2)api.saved.arena=0;
 $('#modelStatus').setAttribute('role','status');
 const applySettings=()=>{document.documentElement.style.setProperty('--hud-scale',profile.settings.hudScale);document.documentElement.style.setProperty('--cursor-scale',profile.settings.cursorSize);$('#cameraLock').setAttribute('aria-pressed',String(profile.settings.locked));if(cursorScale!==profile.settings.cursorSize){cursorScale=profile.settings.cursorSize;const pointer=new Image();pointer.onload=()=>{const scale=cursorScale/4,c=document.createElement('canvas');c.width=c.height=Math.round(128*scale);c.getContext('2d').drawImage(pointer,0,0,c.width,c.height);document.querySelector('#game').style.cursor='url('+c.toDataURL()+') '+Math.round(8*scale)+' '+Math.round(8*scale)+', default';};pointer.src='assets/ui-original/cursors/hover_precise.png';}$('#cameraLock').title=(profile.settings.locked?'Unlock':'Lock')+' camera · '+profile.settings.lockKey.replace('Key','');const icon=profile.settings.locked?'camera-locked':'camera-unlocked';$('#cameraLockImage').src=`assets/ui-original/camera/${profile.settings.locked?'locked':'unlocked'}-default.png`;};
 function updateProfile(){
  $('#displayName').textContent=profile.name;$('#earnedRankName').textContent=TIERS[profile.rank];
  $('#earnedBadge').hidden=profile.rank===0;if(profile.rank){const art=PROFILE_CRESTS[TIERS[profile.rank].toLowerCase()];$('#earnedBadge').src=art.file;const scale=Math.min(200/art.width,174/art.height),width=art.width*scale,height=art.height*scale;const frame=$('.profile-medallion');frame.style.setProperty('--avatar-x',((200-width)/2+width*art.center[0])/200*100+'%');frame.style.setProperty('--avatar-y',((174-height)/2+height*art.center[1])/174*100+'%');frame.style.setProperty('--avatar-size',width*art.diameter/200*100+'%');}else{$('#earnedBadge').removeAttribute('src');$('.profile-medallion').style.cssText='';}$('#rankProfile').classList.toggle('unranked',profile.rank===0);
  $('#profileAvatar').src=profile.avatar||api.portrait(api.saved.champ);
  $('#rankProfile').setAttribute('aria-label',profile.name+', '+TIERS[profile.rank]+' training rank. Open profile');
  $('#rankProfile').title='Earned training rank: '+TIERS[profile.rank];
  $('#menuSummoners').innerHTML=[['Flash','SummonerFlash.png',profile.settings.swap?'D':'F'],['Ghost','SummonerHaste.png',profile.settings.swap?'F':'D']].map(([name,file,key])=>'<span><img src="assets/'+file+'" alt="'+name+'"><kbd>'+key+'</kbd><b>'+name+'</b></span>').join('');
  applySettings();
 }
 function render(){
  $('#tierPicker').hidden=false;
  $('#tierPicker').innerHTML='<span>All Ranks</span><b>⌄</b>';
  $('#selectedRank').innerHTML=(tier?'<img src="'+rankImage(tier)+'" alt="'+TIERS[tier]+' emblem">':'<div class="beginner-label">YOUR FIRST<br>CHALLENGE</div>')+'<div><h3>'+TIERS[tier]+'</h3><p>'+progressionMessage(profile,tier)+'</p></div>';
  $('#rankRail').innerHTML=TIERS.slice(rankStart,rankStart+5).map((name,j)=>tierButton(j+rankStart)).join('');
  $('[data-rank-page="-1"]').disabled=rankStart===0;$('[data-rank-page="1"]').disabled=rankStart>=TIERS.length-5;
  pageChampions();
  $('#passRules').innerHTML='<div class="session-metrics"><span><b>'+TIMES[tier]+'<em>s</em></b><small>Combat time</small></span><span><b>'+LIMITS[tier]+'</b><small>Hits allowed</small></span><span><b>'+RATES[tier]+'<em>%</em></b><small>Dodge goal</small></span></div>';
  $('#startBtn').innerHTML='START TRAINING'+' <span aria-hidden="true">↗</span>';
  $('#arenaPicker').innerHTML='<img src="'+['assets/rift/minimap.png','assets/maps/howling-abyss/minimap.png','assets/maps/butchers-bridge/minimap.png'][api.saved.arena]+'" alt=""><span><small>ARENA</small>'+['Summoner’s Rift','Howling Abyss','Magma Bridge'][api.saved.arena]+'<small class="arena-note">Level 6 · Best run saved locally</small></span><b>⌄</b>';
  for(const selector of ['#championLevel','#duration'])$(selector).closest('label').hidden=true;
  $('#builds').hidden=true;$('.build-heading').hidden=true;$('#locations').hidden=true;
  updateProfile();
 }
 function profilePanel(){
  const r=profile.records,avoided=r.reduce((n,x)=>n+x.dodged,0),hits=r.reduce((n,x)=>n+x.hits,0);
  api.modal('profile',esc(profile.name),`<div class="profile-hero"><img src="${profile.avatar||api.portrait(api.saved.champ)}" alt="${TIERS[profile.rank]}"><div><small>HIGHEST EARNED TRAINING RANK</small><h3>${TIERS[profile.rank]}</h3><p>${profileMode==='testing'?'Testing results do not change earned progression.':'Complete the full route to earn the next training rank.'}</p></div></div><div class="score-grid"><div><b>${r.length}</b><span>RECORDED SESSIONS</span></div><div><b>${avoided}</b><span>QUALIFIED DODGES</span></div><div><b>${hits}</b><span>HITS</span></div><div><b>${Math.max(0,...r.map(x=>x.best))}</b><span>BEST STREAK</span></div></div><h3>RECENT TRAINING</h3>${r.slice(0,8).map(x=>`<div class="record"><b>${esc(x.champion)}</b><span>${TIERS[x.tier]} · ${recordStage(x)}<br><small>${esc(x.preset)} · ${PATCH}</small></span><strong>${x.dodged+x.hits?Math.round(x.dodged*100/(x.dodged+x.hits)):0}%</strong></div>`).join('')||'<p>No sessions yet. Your real training records will appear here.</p>'}<p class="dialog-intro">Local training achievement, not your League account rank. Records belong to this browser and origin.</p><div class="dialog-actions"><button data-shell="edit-name">Edit name</button><button data-shell="avatar">Change avatar</button><button data-shell="export">EXPORT SAVE</button><button data-shell="import">IMPORT SAVE</button><button data-shell="reset">RESET THIS PROFILE</button></div>`);
 }
 function championPanel(){api.modal('catalogue','CHAMPION CATALOGUE','<p class="difficulty-explainer">Easiest to hardest · More stars mean harder dodging. Ratings reflect the defensive tools available in this trainer.</p><input id="championSearch" placeholder="Search champions" aria-label="Search champions"><label class="catalogue-filter"><input type="checkbox" id="readyOnly"> Playable only</label><div id="rosterGrid" class="roster-grid"></div>');renderCatalogue();$('#championSearch').oninput=renderCatalogue;$('#readyOnly').onchange=renderCatalogue;}
 function renderCatalogue(){if(!$('#rosterGrid'))return;const q=$('#championSearch').value.toLowerCase(),only=$('#readyOnly').checked;const rows=roster.length?roster:api.names.map(name=>({name,id:name,portrait:`assets/champion-${name}.png`}));$('#rosterGrid').innerHTML=rows.slice().sort((a,b)=>(championDifficulty(a.name)?.order??999)-(championDifficulty(b.name)?.order??999)||a.name.localeCompare(b.name)).filter(c=>c.name.toLowerCase().includes(q)&&(!only||api.names.includes(c.name))).map(c=>{const i=api.names.indexOf(c.name);return `<button class="catalogue-champ" ${i<0?'disabled':''} data-ready-champ="${i}" aria-label="${esc(c.name)}${i<0?' Coming Soon':', '+championDifficulty(c.name).stars+' of 5 difficulty stars'}"><img loading="lazy" src="${esc(c.portrait)}" alt=""><b>${esc(c.name)}</b>${i<0?'<small>COMING SOON</small>':difficultyStars(c.name)+'<small>'+championDifficulty(c.name).label+'</small>'}</button>`;}).join('');}
 function arenas(){api.modal('arenas','CHOOSE YOUR ARENA',`<div class="arena-cards">${[['Summoner’s Rift','assets/rift/minimap.png','Lane, river, dragon and Baron objectives'],['Howling Abyss','assets/maps/howling-abyss/minimap.png','Bridge movement practice'],['Magma Bridge','assets/maps/butchers-bridge/minimap.png','Custom concept · Coming Soon']].map((m,i)=>`<button data-ready-arena="${i}" ${i===2?'disabled':''} class="${api.saved.arena===i?'selected':''}"><img src="${m[1]}" alt=""><h3>${m[0]}</h3><p>${m[2]}</p></button>`).join('')}</div>`);}
 function tierButton(i){const locked=!tierAvailable(profile,i),done=tierCompleted(profile,i);return '<button type="button" data-tier="'+i+'" aria-label="'+TIERS[i]+(locked?', locked':done?', completed':', available')+'" aria-disabled="'+locked+'" aria-pressed="'+(i===tier)+'" class="tier-option '+(locked?'locked ':done?'completed ':'')+(i===tier?'selected ':'')+(i===profile.rank?'current':'')+'" title="'+(locked?tierRequirement(i):progressionMessage(profile,i))+'">'+(i?'<img src="'+rankImage(i)+'" alt="">':'<span class="beginner-word" aria-hidden="true"></span>')+'<b>'+TIERS[i]+'</b>'+(locked?'<span class="tier-lock">'+lockIcon+'</span>':done?'<span class="tier-check" aria-label="Completed">✓</span>':'')+'</button>';}
 function tiers(){api.modal('tiers','TRAINING RANKS','<p id="tierRequirement" class="dialog-intro" role="status">'+progressionMessage(profile,profile.rank)+'</p><div class="tier-grid">'+TIERS.map((_,i)=>tierButton(i)).join('')+'</div>');}
 function pageChampions(){const buttons=[...$('#champions').querySelectorAll('[data-champ]')];if(lastChampion!==api.saved.champ){championPage=Math.floor(Math.max(0,buttons.findIndex(b=>+b.dataset.champ===api.saved.champ))/8);lastChampion=api.saved.champ;}const pages=Math.max(1,Math.ceil(buttons.length/8));championPage=Math.min(pages-1,Math.max(0,championPage));buttons.forEach((b,i)=>{b.hidden=Math.floor(i/8)!==championPage;});$('.champion-prev').disabled=championPage===0;$('.champion-next').disabled=championPage===pages-1;$('#championPageStatus').textContent='Champion page '+(championPage+1)+' of '+pages;}

 function exportSave(){const url=URL.createObjectURL(new Blob([exportProfile(profile)],{type:'application/json'}));const a=el('a',{href:url,download:`Rift-Reflex-${profileMode}.json`});a.click();setTimeout(()=>URL.revokeObjectURL(url),1000);}
 function settingsHtml(){return `<div class="shell-settings"><label>Camera sensitivity<input type="range" data-pref="cameraSensitivity" min="0.5" max="2" step="0.1" value="${profile.settings.cameraSensitivity}"></label><label>Edge-scroll speed<input type="range" data-pref="edgeSpeed" min="5" max="45" step="1" value="${profile.settings.edgeSpeed}"></label><label>Held-click interval (ms)<input type="number" data-pref="steerMs" min="35" max="150" value="${profile.settings.steerMs}"></label><label>HUD scale<input type="range" data-pref="hudScale" min="0.75" max="1.3" step="0.05" value="${profile.settings.hudScale}"></label><label>Cursor scale<input type="range" data-pref="cursorSize" min="0.75" max="1.75" step="0.05" value="${profile.settings.cursorSize}"></label><label>Lock camera key<input data-binding="lockKey" value="${profile.settings.lockKey.replace('Key','')}" maxlength="1"></label><label>Temporary follow key<input data-binding="followKey" value="${profile.settings.followKey==='Space'?'Space':profile.settings.followKey.replace('Key','')}" maxlength="5"></label><label><input type="checkbox" data-pref="swap" ${profile.settings.swap?'checked':''}> Swap Flash / Ghost between D and F</label>${['master','effects','voices','music'].map(k=>`<label>${k.toUpperCase()}<input type="range" data-pref="${k}" min="0" max="1" step="0.05" value="${profile.settings[k]}"></label>`).join('')}<p class="dialog-intro">Space follows and highlights your champion while held; release restores the chosen lock mode. Music is silent until an original track is supported.</p><button data-shell="audio-test">ORIGINAL SPELL AUDIO</button><button data-shell="diagnostics">PERFORMANCE DETAILS</button><button data-shell="export">EXPORT SAVE</button><button data-shell="import">IMPORT SAVE</button></div>`;}
 function replayPanel(){const frames=replay.slice();if(!frames.length)return;api.modal('replay','LAST ENCOUNTER REPLAY','<canvas id="replayCanvas" width="700" height="420"></canvas><input id="replayScrub" type="range" min="0" value="0" max="'+(frames.length-1)+'"><p class="dialog-intro">Recorded world positions and collision radii. Cyan: movement path. Gold: champion. Red: active projectile hitbox. Rendering sampled at 10 Hz; simulation runs at 60 Hz.</p>');const paint=()=>{const i=+$('#replayScrub').value,f=frames[i],ctx=$('#replayCanvas').getContext('2d'),center=f.pos;ctx.fillStyle='#06131b';ctx.fillRect(0,0,700,420);const p=v=>[350+(v[0]-center[0])*15,210-(v[1]-center[1])*15];ctx.strokeStyle='#55c6ce';ctx.beginPath();for(const x of frames.slice(Math.max(0,i-60),i+1)){const v=p(x.pos);ctx.lineTo(...v);}ctx.stroke();ctx.fillStyle='#ead4a0';ctx.beginPath();ctx.arc(350,210,0.45*15,0,Math.PI*2);ctx.fill();for(const t of f.threats||[]){const v=p(t.pos);ctx.strokeStyle='#f26a60';ctx.beginPath();ctx.arc(...v,t.radius*15,0,Math.PI*2);ctx.stroke();}};$('#replayScrub').oninput=paint;paint();}
 document.addEventListener('click',e=>{const b=e.target.closest('button');if(!b)return;
  if(b.dataset.rankPage){rankStart=Math.max(0,Math.min(TIERS.length-5,rankStart+Number(b.dataset.rankPage)));render();return;}
  if(b.dataset.championPage){championPage+=Number(b.dataset.championPage);pageChampions();return;}
  if(b.dataset.tier!==undefined){const selected=Number(b.dataset.tier);if(!tierAvailable(profile,selected)){const message=tierRequirement(selected);$('#rankNotice').textContent=message;$('#selectedRank p').textContent=message;if($('#tierRequirement'))$('#tierRequirement').textContent=message;return;}tier=selected;rankStart=rankWindow(tier)[0];stage=0;$('#rankNotice').textContent='';api.closeModal();render();return;}
  if(b.dataset.readyChamp!==undefined&&!b.disabled){const i=+b.dataset.readyChamp;if(i<0||i>=api.names.length)return;api.saved.champ=i;api.closeModal();api.renderMenu();api.send('select');render();return;}
  if(b.dataset.readyArena!==undefined&&!b.disabled){api.saved.arena=+b.dataset.readyArena;api.mapSource();api.closeModal();api.renderMenu();api.send('select');render();return;}
  const a=b.dataset.shell;if(a==='champions')championPanel();if(a==='arenas')arenas();if(a==='tiers')tiers();if(a==='records')api.records();if(a==='achievements')achievements.open();if(a==='settings')api.settings();if(a==='home')api.closeModal();if(a==='export')exportSave();if(a==='import')$('#profileImport').click();if(a==='replay')replayPanel();
  if(['home','champions','achievements','records','settings'].includes(a))nav.querySelectorAll('button').forEach(n=>n.classList.toggle('active',n.dataset.shell===a));
  if(a==='reset')api.modal('reset','RESET THIS PROFILE?',`<p>Clear ${esc(profileMode)} rank, records, name and avatar? Other profiles remain unchanged. Export first to retain a copy.</p><div class="dialog-actions"><button data-shell="export">EXPORT</button><button data-shell="confirm-reset">RESET ${esc(profileMode).toUpperCase()}</button></div>`);
  if(a==='confirm-reset'){profile=cleanProfile({},profileMode);tier=0;rankStart=0;write();api.closeModal();render();}
  if(a==='edit-name')editName();if(a==='avatar')$('#avatarFile').click();if(a==='audio-test')api.audioTest?.();if(a==='diagnostics')api.diagnostics?.();
 });
 function editName(){api.modal('name','Display name',`<label class="setting">Your local name<input id="nameEditor" maxlength="24" value="${esc(profile.name)}"></label><button class="primary" id="saveName">Save name</button>`);$('#saveName').onclick=()=>{profile.name=$('#nameEditor').value.trim().slice(0,24)||'Summoner';write();api.closeModal();};}
 $('#rankProfile').onclick=profilePanel;
 $('#avatarFile').onchange=async e=>{try{const f=e.target.files?.[0];if(!f)return;if(!['image/png','image/jpeg','image/webp'].includes(f.type)||f.size>4*1024*1024)throw Error('Use a PNG, JPEG or WebP below 4 MB.');const bitmap=await createImageBitmap(f);if(bitmap.width>12000||bitmap.height>12000){bitmap.close();throw Error('Image dimensions are too large.');}const c=document.createElement('canvas');c.width=c.height=192;const ctx=c.getContext('2d');const scale=Math.max(192/bitmap.width,192/bitmap.height);ctx.drawImage(bitmap,(192-bitmap.width*scale)/2,(192-bitmap.height*scale)/2,bitmap.width*scale,bitmap.height*scale);bitmap.close();profile.avatar=c.toDataURL('image/webp',0.8);write();}catch(err){api.modal('error','AVATAR NOT SAVED',`<p>${esc(err.message)}</p>`);}finally{e.target.value='';}};
 $('#profileImport').onchange=async e=>{try{const f=e.target.files?.[0];if(!f)return;if(f.size>2000000)throw Error('Save file too large.');const imported=importProfile(await f.text(),profileMode);api.modal('import','REPLACE THIS PROFILE?',`<p>Replace this ${esc(profileMode)} profile with ${esc(imported.name)}? Export the current save first if needed.</p><button data-shell="export">EXPORT CURRENT SAVE</button><button id="confirmImport">IMPORT VALIDATED SAVE</button>`);$('#confirmImport').onclick=()=>{profile=imported;tier=Math.min(tier,profile.rank);rankStart=rankWindow(tier)[0];write();api.closeModal();render();};}catch(err){api.modal('error','IMPORT FAILED',`<p>${esc(err.message)}</p>`);}finally{e.target.value='';}};
 for(const [event,state]of [['pointerenter','hover'],['pointerleave','default'],['pointerdown','pressed'],['pointerup','hover']])$('#cameraLock').addEventListener(event,()=>{$('#cameraLockImage').src='assets/ui-original/camera/'+(profile.settings.locked?'locked':'unlocked')+'-'+state+'.png';});
 $('#cameraLock').onclick=()=>{profile.settings.locked=!profile.settings.locked;write();};
 document.addEventListener('input',e=>{if(e.target.dataset.pref){const k=e.target.dataset.pref;profile.settings[k]=e.target.type==='checkbox'?e.target.checked:+e.target.value;profile=cleanProfile(profile,profileMode);write();}if(e.target.dataset.binding){const key=e.target.value.toUpperCase();if(key==='SPACE'||/^[A-Z]$/.test(key)){profile.settings[e.target.dataset.binding]=key==='SPACE'?'Space':'Key'+key;write();}}});
 document.addEventListener('pointermove',e=>{mouse=[e.clientX,e.clientY];overUI=!!e.target.closest('button,input,select,#modal,.spellbar,.minimap');});
 $('#map').onpointerdown=e=>{if(e.button!==0)return;const rect=e.target.getBoundingClientRect();cameraPoint=[(e.clientX-rect.left)/rect.width*148-75,(1-(e.clientY-rect.top)/rect.height)*148-75];profile.settings.locked=false;write();};
 document.addEventListener('keydown',e=>{if(e.target.closest('input,select,textarea')||api.getState()?.mode!=='play'||e.repeat)return;if(e.code===profile.settings.lockKey){e.preventDefault();profile.settings.locked=!profile.settings.locked;write();}});
 fetch('assets/ui-original/roster.json').then(r=>r.ok?r.json():[]).then(data=>{roster=(Array.isArray(data)?data:data.champions||[]).map(c=>({...c,portrait:"assets/ui-original/"+c.portrait}));renderCatalogue();}).catch(()=>{});
 window.addEventListener('pagehide',()=>{if(unsavedPlaytime>0)write();});
 render();
 return {
  canLaunch(){return tierAvailable(profile,tier);},
  advanceTier(s){if(!canAdvanceTier(s,profile.rank))return false;tier=nextTier(s.drill,true);rankStart=rankWindow(tier)[0];stage=0;travelTarget=null;travelFollow=false;render();return true;},
  render,settingsHtml,rankImage,records(){const records=profile.records;api.modal("records","TRAINING RECORDS",`<p>${esc(profileMode)} profile · patch ${PATCH}. Different presets are listed separately.</p>${records.map(x=>`<div class="record"><b>${esc(x.champion)}</b><span>${TIERS[x.tier]} · ${recordStage(x)}<br>${esc(x.preset)} · ${x.infinite?"Survival":x.practice?"Practice":x.passed?"Passed":"Not passed"}</span><strong>${x.dodged}/${x.dodged+x.hits} avoided</strong></div>`).join("")||"<p>No records in this profile.</p>"}`);},get profile(){return profile;},
  keySlot(slot){return slot>=4&&profile.settings.swap?9-slot:slot;},
  input(keys){const p=cameraPoint;cameraPoint=null;const destination=travelTarget;travelTarget=null;const margin=16,active=api.getState()?.mode==='play';return {world_target:active?destination:null,camera_locked:profile.settings.locked,camera_hold:keys.has(profile.settings.followKey)||travelFollow,champion_highlight:active&&keys.has(profile.settings.followKey),camera_point:p,camera_pan:active&&!overUI&&!travelFollow?[((mouse[0]>innerWidth-margin?1:0)-(mouse[0]<margin?1:0))*profile.settings.edgeSpeed*profile.settings.cameraSensitivity,((mouse[1]<margin?1:0)-(mouse[1]>innerHeight-margin?1:0))*profile.settings.edgeSpeed*profile.settings.cameraSensitivity]:[0,0],pattern:1,run_mode:profileMode,duration:TIMES[tier],difficulty:tier===0?0:tier>=8?3:tier>=5?2:1,tier,challenge_stage:stage,earned_rank:profile.rank,seed:65712+tier*137+stage*19};},
  onState(s){
   unsavedPlaytime+=trackPlaytime(profile.playtime,s,api.names[s.champ]);
   if(unsavedPlaytime>=10||unsavedPlaytime>0&&s.mode!=='play'){write();unsavedPlaytime=0;}
   if(s.mode==='menu'){travelFollow=false;travelTarget=null;return;}const d=s.drill;if(!d)return;if(d.phase!==0)travelFollow=false;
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
    const clock=Math.ceil(Math.max(0,view.returning?6-d.outside:d.remaining));$('#objectiveClock').textContent=!view.returning&&travel&&d.challengeStage===0&&d.tier===0?'':String(Math.floor(clock/60)).padStart(2,'0')+':'+String(clock%60).padStart(2,'0');
    $('#objectiveInstruction').textContent=view.instruction;
    objective.dataset.objective=key;objective.classList.toggle('pit-timer',view.illustrated);objective.classList.toggle('overtime',!!d.enraged);objective.classList.toggle('out-of-bounds',view.returning);
    $('#objectiveMove').hidden=!travel&&!view.returning;$('#objectiveMove').disabled=s.mode!=='play';
    objective.classList.toggle('urgent',(!travel||d.tier>0)&&d.remaining<=5||d.outside>0);
   }
   if(s.mode==='play'&&s.time<lastSample){replay=[];lastSample=-1;runId=Date.now().toString(36);}
   if(s.mode==='play'&&s.time-lastSample>=0.095){lastSample=s.time;replay.push({time:s.time,pos:s.pos,target:s.moveTarget,events:s.events,threats:d.threats||[]});if(replay.length>300)replay.shift();}
   if(['win','dead'].includes(s.mode)&&!d.visualReview){
    const id=runId+':'+s.time;if(seenResult===id)return;seenResult=id;
    profile=applyResult(profile,{id,arena:d.arena,milestones:{cleanDodges:d.cleanDodges,jukeWindows:d.jukeWindows},profile:profileMode,patch:PATCH,champion:api.names[s.champ],tier:d.tier,stage:d.challengeStage,hits:d.hits,dodged:d.dodged,best:d.best,seconds:d.encounterTime,passed:d.passed,fatalHit:d.fatalHit,completedLocations:d.completedLocations,practice:d.runMode==='practice',infinite:d.runMode==='infinite',objective:d.reached,preset:d.runMode==='infinite'?'infinite-v1':d.runMode==='practice'?'assisted-level'+s.level:'level6-route-v1',date:new Date().toISOString()});write();
    if($('#modalCard .result-earned'))$('#modalCard .result-earned').innerHTML=resultRankMarkup(d,s.mode==='win',profile.rank);
    $('#modalCard .result-extra')?.append(el('button',{'data-shell':'replay'},'Review movement ↗'));
    achievements.onResult();
    const request=indexedDB.open('rift-reflex-replays',1);request.onupgradeneeded=()=>request.result.createObjectStore('latest');request.onsuccess=()=>{const db=request.result;const tx=db.transaction('latest','readwrite');tx.objectStore('latest').put({profile:profileMode,frames:replay},profileMode);tx.oncomplete=()=>db.close();tx.onerror=()=>db.close();};
   }
  }
 };
}
