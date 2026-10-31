export function createDiagnostics(){
 const frames=[], inputs=[];let active=false,last=0,ready=0,started=performance.now(),samples=0;
 function frame(now){if(active&&last){const ms=now-last;if(ms<1000){frames.push(ms);if(frames.length>1800)frames.shift();samples++;}}last=active?now:0;requestAnimationFrame(frame);}requestAnimationFrame(frame);
 return {
  state(s){active=s.mode==='play'&&s.resume<=0&&!document.hidden;if(s.modelReady&&!ready)ready=performance.now()-started;},
  input(v,time){if(v.cmd||v.target||v.world_target||v.stop){inputs.push({time,cmd:v.cmd,arg:v.arg,target:v.target,worldTarget:v.world_target,stop:v.stop});if(inputs.length>600)inputs.shift();}},
  snapshot(){const sorted=frames.slice().sort((a,b)=>a-b),p=q=>sorted.length?+sorted[Math.floor((sorted.length-1)*q)].toFixed(2):null;return {build:'testing',renderSamples:samples,windowSamples:sorted.length,frameMs:{p50:p(.5),p95:p(.95),p99:p(.99)},startupReadyMs:Math.round(ready),simHz:60,viewport:[innerWidth,innerHeight],dpr:devicePixelRatio,inputEvents:inputs.slice()};},
 };
}
