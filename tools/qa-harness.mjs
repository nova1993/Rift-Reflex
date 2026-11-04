// Isolated release QA instrumentation. It observes the real engine bridge.
const params=new URLSearchParams(location.search),label=params.get('label')||location.pathname.split('/').filter(Boolean).pop();
const marks={},runs=[],resources=[],errors=[],frames=[],matrix=[];let state=null,handler,last=0,startClick=0,firstState=true,auto=params.has('auto'),lastRunTime=0,travelClicked=false,matrixRunning=false,readinessWait=null;
// Preserve actual displayed loading milestones for the performance report.
let previousLoading=-1;
setInterval(()=>{const node=document.querySelector('#loadingStatus');if(!node||node.hidden)return;const value=Number(node.getAttribute('aria-valuenow'));if(value!==previousLoading){(marks.loadingProgress||=[]).push({ms:performance.now(),percent:value,phase:node.querySelector('small')?.textContent});previousLoading=value;}},100);
performance.setResourceTimingBufferSize(5000);
new PerformanceObserver(list=>{for(const e of list.getEntries())resources.push({name:e.name.replace(location.origin,''),start:e.startTime,duration:e.duration,transfer:e.transferSize,encoded:e.encodedBodySize,decoded:e.decodedBodySize});}).observe({type:'resource',buffered:true});
try{new PerformanceObserver(list=>{for(const e of list.getEntries())(marks.longTasks||=[]).push({start:e.startTime,duration:e.duration});}).observe({type:'longtask',buffered:true});}catch{}
window.addEventListener('error',e=>errors.push(e.message));window.addEventListener('unhandledrejection',e=>errors.push(String(e.reason)));
Object.defineProperty(window,'arcaneState',{configurable:true,get:()=>handler,set:fn=>{handler=raw=>{const now=performance.now();state=JSON.parse(raw);if(firstState){marks.firstEngineStateMs=now;firstState=false;}if(state.modelReady&&!marks.firstModelReadyMs)marks.firstModelReadyMs=now;if(state.trainingReady&&!marks.assetsReadyMs)marks.assetsReadyMs=now;
 if(state.mode==='play'&&state.time>0&&state.modelReady&&state.trainingReady&&state.resume<=0){if(!marks.firstPlayableMs)marks.firstPlayableMs=now;if(startClick){runs.push({clickMs:startClick,readyMs:now,startDelayMs:now-startClick,champ:state.champ,tier:state.drill?.tier});startClick=0;}if(state.drill?.phase===1&&!marks.firstEncounterMs)marks.firstEncounterMs=now;if(state.drill?.casts>0&&!marks.firstCastMs)marks.firstCastMs=now;}
 if(state.mode==='play'&&!state.trainingReady&&!readinessWait)readinessWait={start:now,stage:state.drill?.challengeStage,simulation:state.time};
 if(readinessWait&&(state.trainingReady||state.mode!=='play')){(marks.readinessWaits||=[]).push({...readinessWait,end:now,ms:now-readinessWait.start});readinessWait=null;}
 fn(raw);};}});
const ui=document.createElement('aside');ui.id='qaEvidence';ui.style.cssText='position:fixed;z-index:10000;bottom:8px;left:8px;background:#071421f5;border:1px solid #c8aa6e;color:#eee;padding:8px;font:12px monospace;max-width:360px;max-height:260px;overflow:auto;pointer-events:auto';ui.innerHTML='<b>ISOLATED RELEASE QA</b> <button id="qaSave">Save evidence</button><button id="qaAuto">Auto start</button><output id="qaState" style="display:block;white-space:pre-wrap"></output>';
document.body.append(ui);const out=ui.querySelector('output');
if(params.has('loading')){ui.style.left='auto';ui.style.right='8px';}
document.addEventListener('click',e=>{if(e.target.closest('#startBtn,[data-action="retry"]'))startClick=performance.now();},true);
ui.querySelector('#qaAuto').onclick=()=>auto=true;
let gpu={};if(navigator.gpu)navigator.gpu.requestAdapter().then(a=>{gpu=a?.info?Object.fromEntries(['vendor','architecture','device','description'].map(k=>[k,a.info[k]])):{};});
function summary(){const sorted=[...frames].sort((a,b)=>a-b),p=q=>sorted.length?sorted[Math.floor((sorted.length-1)*q)]:null;return{samples:sorted.length,seconds:frames.reduce((a,b)=>a+b,0)/1000,p50:p(.5),p95:p(.95),p99:p(.99),max:sorted.at(-1),over50:frames.filter(v=>v>50).length};}
const snapshot=()=>({label,atMs:performance.now(),marks,runs,matrix,frames:summary(),errors,environment:{userAgent:navigator.userAgent,cores:navigator.hardwareConcurrency,deviceMemory:navigator.deviceMemory,gpu,viewport:[innerWidth,innerHeight],dpr:devicePixelRatio,heap:performance.memory?{used:performance.memory.usedJSHeapSize,total:performance.memory.totalJSHeapSize}:null},current:state?{mode:state.mode,time:state.time,champ:state.champ,trainingReady:state.trainingReady,modelReady:state.modelReady,drill:state.drill,resources:state.resources}:null,resources});
ui.querySelector('#qaSave').onclick=async()=>{const r=await fetch('/__qa/report',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(snapshot())});out.textContent=r.ok?'Evidence saved: '+label:'Save failed';};
setInterval(()=>{const menu=document.querySelector('#menu'),boot=document.querySelector('#boot'),start=document.querySelector('#startBtn');if(menu&&!menu.hidden&&(!boot||boot.hidden)&&!marks.usableMenuMs)marks.usableMenuMs=performance.now();if(auto&&start&&!start.disabled&&(!boot||boot.hidden)){auto=false;start.click();}
 if(state?.mode==='play'&&state.trainingReady&&!travelClicked&&document.querySelector('#objectiveMove:not(:disabled)')){travelClicked=true;marks.travelClickMs=performance.now();document.querySelector('#objectiveMove').click();}
 out.textContent=JSON.stringify({label,seconds:Math.round(performance.now()/1000),marks:{...marks,longTasks:marks.longTasks?.length,loadingProgress:marks.loadingProgress?.slice(-1)},mode:state?.mode,simTime:state?.time,ready:state?.trainingReady,matrix:matrix.slice(-2).map(x=>({kind:x.kind,index:x.index,mode:x.mode,time:x.time,entities:x.resources?.entities,error:x.error})),requests:resources.length,MB:+(resources.reduce((n,r)=>n+r.transfer,0)/1e6).toFixed(1),frames:summary()},null,1);},1000);
function tick(t){const active=state?.mode==='play'&&state.trainingReady&&state.modelReady&&state.resume<=0&&!document.hidden;if(active&&last){frames.push(t-last);if(frames.length>6000)frames.shift();}last=active?t:0;requestAnimationFrame(tick);}requestAnimationFrame(tick);
const sleep=ms=>new Promise(r=>setTimeout(r,ms));
async function until(fn,timeout=60000){const start=performance.now();while(!fn()){if(performance.now()-start>timeout)throw Error('QA condition timed out');await sleep(100);}}
const select=(node,value)=>{node.value=String(value);node.dispatchEvent(new Event('change',{bubbles:true}));};
const capture=(kind,index,extra={})=>matrix.push({kind,index,at:performance.now(),mode:state?.mode,time:state?.time,champ:state?.champ,drill:state?.drill,resources:state?.resources,heap:performance.memory?.usedJSHeapSize,frames:summary(),...extra});
async function menu(){document.querySelector('#vfxReview > button:last-child').click();await until(()=>state?.mode==='menu');await sleep(400);}
async function launched(){await until(()=>state?.mode==='play'&&state.time<3);await until(()=>state.trainingReady&&state.time>=2);}
const matrixButton=document.createElement('button');matrixButton.textContent='Run non-awarding matrix';matrixButton.id='qaMatrix';ui.append(matrixButton);
matrixButton.onclick=async()=>{
 if(matrixRunning)return;if(!document.querySelector('#vfxReview')){out.textContent='Open the explicit vfx-review fixture URL first';return;}
 matrixRunning=true;matrixButton.disabled=true;
 try{
  const panel=document.querySelector('#vfxReview'),freeze=panel.querySelector('input');if(freeze.checked)freeze.click();
  // Public visual-review controls use practice mode and never award progression.
  for(let i=params.has('cycles')?18:0;i<18;i++){
   await menu();select(panel.querySelector('[aria-label="Review enemy spell"]'),i);await launched();
   if(i>=14&&i<=16)document.body.dispatchEvent(new KeyboardEvent('keydown',{key:'ArrowRight',code:'ArrowRight',bubbles:true}));
   await until(()=>state.drill.casts>0,15000);document.body.dispatchEvent(new KeyboardEvent('keyup',{key:'ArrowRight',code:'ArrowRight',bubbles:true}));await sleep(1200);capture('spell',i);
  }
  for(let i=params.has('cycles')||params.has('spells')?11:0;i<11;i++){
   await menu();select(panel.querySelector('[aria-label="Review difficulty tier"]'),i);panel.querySelector('[data-fixture="8"]').click();await launched();
   await sleep(6000);capture('tier',i);
  }
  // Twenty identical warm cycles make entity/material/heap trends comparable.
  select(panel.querySelector('[aria-label="Review difficulty tier"]'),0);
  for(let i=params.has('spells')?20:0;i<20;i++){
   if(i%2===0)await menu();
   select(panel.querySelector('[aria-label="Review enemy spell"]'),12);await launched();await until(()=>state.drill.casts>0,15000);await sleep(500);
   capture('restart',i);if(i%2===1){await menu();capture('cleanup',i);}
  }
  capture('matrix-complete',0);
 }catch(e){errors.push('Matrix: '+e.message);capture('matrix-failed',matrix.length,{error:e.message});}
 finally{matrixRunning=false;matrixButton.disabled=false;ui.querySelector('#qaSave').click();}
};
// These controls exercise DOM input on this isolated QA origin. They never
// replace engine state, grant health, unlock ranks or modify progression.
const key=(code,down)=>document.body.dispatchEvent(new KeyboardEvent(down?'keydown':'keyup',{key:code,code,bubbles:true}));
const pressureButton=document.createElement('button');pressureButton.id='qaPressure';pressureButton.textContent='Check both overtime routes';ui.append(pressureButton);
pressureButton.onclick=async()=>{pressureButton.disabled=true;travelClicked=true;try{
 const panel=document.querySelector('#vfxReview');if(!panel)throw Error('Use visual review for non-awarding route fixtures');
 for(const stage of [1,2]){
  await menu();select(panel.querySelector('[aria-label="Review difficulty tier"]'),0);
  panel.querySelector(`[data-route="${stage}"]`).click();await launched();
  panel.querySelector('[data-expire]').click();await until(()=>state?.drill?.enraged&&state.trainingReady,90000);
  const casts=state.drill.casts,before=state.time;await until(()=>state.drill.casts>=casts+3,20000);
  capture('overtime-pressure',stage,{addedCasts:state.drill.casts-casts,simulationSeconds:state.time-before});
 }
 await menu();capture('pressure-complete',0);
}catch(e){errors.push('Pressure: '+e.message);capture('pressure-failed',0,{error:e.message});}finally{pressureButton.disabled=false;ui.querySelector('#qaSave').click();}};
let orbit=false,held=new Set(),lastLeg=-1,legMarks=[];
const orbitButton=document.createElement('button');orbitButton.id='qaOrbit';orbitButton.textContent='Toggle movement bot';ui.append(orbitButton);orbitButton.onclick=()=>{orbit=!orbit;orbitButton.textContent=orbit?'Movement bot ON':'Movement bot OFF';};
setInterval(()=>{
 const desired=new Set(),d=state?.drill;
 if(orbit&&state?.mode==='play'&&state.trainingReady){
  if(d?.phase===0){if(lastLeg!==d.challengeStage){document.querySelector('#objectiveMove')?.click();lastLeg=d.challengeStage;legMarks.push({stage:lastLeg,requested:performance.now()});}}
  else if(d?.phase===1){
   const leg=legMarks.at(-1);if(leg&&!leg.ready){leg.ready=performance.now();matrix.push({kind:'location-ready',...leg,delayMs:leg.ready-leg.requested});}
   const center=d.xpZone?.center||d.objective,angle=state.time*.9,radius=Number(params.get('orbit-radius')||1.6);
   const dx=center[0]+Math.cos(angle)*radius-state.pos[0],dz=center[1]+Math.sin(angle)*radius-state.pos[1];
   if(Math.abs(dx)>.16)desired.add(dx>0?'ArrowRight':'ArrowLeft');if(Math.abs(dz)>.16)desired.add(dz>0?'ArrowUp':'ArrowDown');
  }
 }
 for(const k of held)if(!desired.has(k))key(k,false);for(const k of desired)if(!held.has(k))key(k,true);held=desired;
},100);
async function normalMenu(){orbit=false;for(const k of held)key(k,false);held.clear();if(state?.mode==='menu')return;if(state?.mode==='play')key('Escape',true);await until(()=>state?.mode!=='play');document.querySelector('[data-action="menu"]')?.click();await until(()=>state?.mode==='menu');await sleep(400);}
async function normalStart(){await until(()=>!document.querySelector('#startBtn')?.disabled);document.querySelector('#startBtn').click();await launched();}
const configButton=document.createElement('button');configButton.id='qaConfigs';configButton.textContent='Run roster / ARAM';ui.append(configButton);
configButton.onclick=async()=>{configButton.disabled=true;try{
 if(document.querySelector('#vfxReview'))throw Error('Use a normal URL for configuration coverage');
 for(let i=0;i<12;i++){
  await normalMenu();document.querySelector('[data-game-mode="challenges"]').click();document.querySelector(`[data-champ="${i}"]`).click();await normalStart();
  const before=state.pos.slice();key('ArrowRight',true);await sleep(600);key('ArrowRight',false);capture('champion',i,{movement:Math.hypot(state.pos[0]-before[0],state.pos[1]-before[1])});
 }
 for(const hard of [0,1])for(const hp of [1,3,5]){
  await normalMenu();document.querySelector('[data-game-mode="arena"]').click();document.querySelector(`[data-arena-hard="${hard}"]`).click();document.querySelector(`[data-arena-hp="${hp}"]`).click();await normalStart();
  await until(()=>state.mode==='dead',90000);capture('aram-complete',`${hard}-${hp}`);
 }
 await normalMenu();capture('configs-complete',0);
}catch(e){errors.push('Configurations: '+e.message);capture('configs-failed',0,{error:e.message});}finally{configButton.disabled=false;ui.querySelector('#qaSave').click();}};
