// Explicit opt-in visual inspection. Never enabled on a normal training URL.
export function mountVfxReview(send,onReward,audioStatus=()=>"",performanceReport=()=>({}),prepareAudio=()=>Promise.resolve()){
 const enabled=new URLSearchParams(location.search).has('vfx-review');
 if(!enabled)return null;
 let spell=6,layer=0,speed=1,freeze=true,route=0,fixture=0,mode="menu",arena=0,freezePoint=null,freezeOracle=false;
 const panel=document.createElement('aside');panel.id='vfxReview';
 panel.innerHTML='<b>VISUAL REVIEW · NO PROGRESS</b><select aria-label="Review enemy spell">'+['Jinx W','Caitlyn Q','Jayce Q','Jinx R','Lux Q','Morgana Q','Ashe R','Ezreal Q','Yasuo Q3','Briar R','Sion R'].map((name,i)=>`<option value="${i}" ${i===spell?'selected':''}>${name}</option>`).join('')+'</select><select aria-label="Review effect layers"><option value="0">Complete effect</option><option value="1">Mesh only</option><option value="2">Sprites only</option><option value="3">Trails only</option><option value="4">Animated mesh only</option><option value="5">Static mesh only</option><option value="6">Complete without bloom</option></select><select aria-label="Playback speed"><option value="1">Real time</option><option value="0.25">Quarter speed</option></select><button type="button">Replay effect</button><label><input type="checkbox" checked>Freeze in flight</label><output></output>';
 panel.style.cssText='position:fixed;z-index:150;top:72px;left:12px;max-width:260px;display:grid;gap:10px;padding:14px;background:#061724f5;border:1px solid #c8aa6e;color:#eee;font:13px Spiegel,sans-serif;pointer-events:auto';
 document.body.append(panel);
 const start=()=>{perfReport.textContent='';Promise.resolve(prepareAudio()).then(()=>send('start')).catch(error=>{panel.querySelector('output').textContent='Audio could not start: '+error.message;});};
 const perfButton=document.createElement('button');perfButton.textContent='Measure performance';const perfReport=document.createElement('pre');perfReport.id='reviewPerformance';perfReport.style.cssText='font-size:11px;white-space:pre-wrap;margin:0;max-height:220px;overflow:auto';perfButton.onclick=()=>{perfReport.textContent=JSON.stringify(performanceReport(),null,2);};panel.append(perfButton,perfReport);
 const qa=document.createElement('div');qa.innerHTML='<button data-route="1">Baron route</button> <button data-route="2">Dragon route</button> <button data-expire>Expire timer</button> <button data-reward>Preview rank reward</button>';panel.append(qa);qa.querySelectorAll('[data-route]').forEach(b=>b.onclick=()=>{route=+b.dataset.route;speed=1;panel.querySelectorAll('select')[2].value='1';freeze=false;panel.querySelector('input').checked=false;start();});qa.querySelector('[data-expire]').onclick=()=>send('review_timeout');qa.querySelector('[data-reward]').onclick=()=>{if(mode==='play')send('pause');onReward?.();};
 const fixtures=document.createElement('div');fixtures.innerHTML='<button data-fixture="1">Mid boundary</button> <button data-fixture="2">Wall hop position</button> <button data-fixture="3">Oracle left brush</button> <button data-fixture="4">Oracle right brush</button>';panel.append(fixtures);fixtures.querySelectorAll('button').forEach(b=>b.onclick=()=>{fixture=+b.dataset.fixture;freezeOracle=fixture===3||fixture===4;route=0;freeze=false;speed=1;panel.querySelector('input').checked=false;start();});
 qa.querySelectorAll('[data-route]').forEach(b=>b.addEventListener('click',()=>{fixture=0;}));
 const followup=document.createElement('div');followup.innerHTML=['marked','lunging','feared','recovered'].map(p=>`<button data-briar="${p}">Briar ${p}</button>`).join(' ');panel.append(followup);followup.querySelectorAll('button').forEach(b=>b.onclick=()=>{spell=9;route=0;fixture=0;freeze=false;freezePoint=b.dataset.briar;speed=1;panel.querySelector('select').value='9';panel.querySelectorAll('select')[2].value='1';panel.querySelector('input').checked=false;start();});
 const menu=document.createElement('button');menu.textContent='Return to training menu';menu.onclick=()=>send('menu');panel.append(menu);
 panel.querySelector('select').onchange=e=>{route=0;fixture=0;spell=+e.target.value;freeze=panel.querySelector('input').checked;start();};
 panel.querySelectorAll('select')[1].onchange=e=>{layer=+e.target.value;freeze=panel.querySelector('input').checked;start();};
 panel.querySelectorAll('select')[2].onchange=e=>{speed=+e.target.value;freeze=panel.querySelector('input').checked;start();};
 panel.querySelector('button').onclick=()=>{freeze=panel.querySelector('input').checked;start();};
 return {input:()=>({camera_locked:true,camera_pan:[0,0],review_layer:layer,review_spell:route||fixture?null:spell,review_route:route,review_fixture:fixture,review_speed:speed,run_mode:'practice'}),state(s){
  mode=s.mode;
  if(arena!==s.arena){arena=s.arena;panel.querySelectorAll('[data-route], [data-fixture="3"], [data-fixture="4"]').forEach(b=>b.disabled=arena!==0);}
  if(freezeOracle&&s.mode==='play'&&s.drill?.oracleRemaining>0&&s.drill.oracleRemaining<7.7){freezeOracle=false;send('pause');}
  const shot=s.drill?.threats?.find(t=>t.spell===spell);
  panel.querySelector('output').textContent=shot?`Flight ${shot.age.toFixed(2)}s · ${s.mode}`:`${s.mode} · awaiting cast`;
  panel.querySelector("output").textContent+=" · Audio: "+audioStatus();
  if((fixture||route)&&s.drill)panel.querySelector('output').textContent+=` · Position ${s.pos.map(x=>x.toFixed(2)).join(', ')} · Combat ${s.drill.remaining.toFixed(2)}s · Outside ${s.drill.outside.toFixed(2)}s · Oracle ${(s.drill.oracleRemaining||0).toFixed(1)}s · Used ${(s.drill.oracleUsed||[]).filter(Boolean).length}/2`;
  if(spell===9&&s.drill){panel.querySelector('output').textContent+=` · Briar ${s.drill.briarPhase} ${s.drill.briarTime.toFixed(2)}s · Hits ${s.drill.hits} · Fear ${(s.mobility?.control?.remaining||0).toFixed(2)}s · Position ${s.pos.map(x=>x.toFixed(2)).join(', ')}`;if(s.mode==='play'&&((s.drill.briarPhase===freezePoint&&s.drill.briarTime>(freezePoint==='marked'?0.4:0.14))||(freezePoint==='recovered'&&s.drill.briarPhase==='idle'&&s.drill.hits>0))){freezePoint=null;send('pause');}}
  if(s.mode==='play'&&shot?.age>(spell===0?0.05:0.22)&&freeze){freeze=false;send('pause');}
 }};
}
