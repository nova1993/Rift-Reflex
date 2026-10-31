import {FrameTimings} from './frame-timings.mjs';
export function createDiagnostics(){
 const frames=new FrameTimings(), inputs=[];let active=false,last=0,ready=0,started=performance.now(),previousTime=0,mode='menu';
 function frame(now){if(active&&!document.hidden&&last)frames.record(now-last);last=active&&!document.hidden?now:0;requestAnimationFrame(frame);}requestAnimationFrame(frame);
 document.addEventListener('visibilitychange',()=>{last=0;});
 return {
  state(s){if(s.mode==='play'&&(['menu','win','dead'].includes(mode)||s.time<previousTime)){frames.reset();last=0;inputs.length=0;}mode=s.mode;previousTime=s.time;active=s.mode==='play'&&s.resume<=0&&s.trainingReady&&!document.hidden;if(!active)last=0;if(s.modelReady&&!ready)ready=performance.now()-started;},
  input(v,time){if(v.cmd||v.target||v.world_target||v.stop){inputs.push({time,cmd:v.cmd,arg:v.arg,target:v.target,worldTarget:v.world_target,stop:v.stop});if(inputs.length>600)inputs.shift();}},
  snapshot(){const canvas=document.querySelector('#game');return {build:'local',...frames.summary(),startupReadyMs:Math.round(ready),simHz:60,viewport:[innerWidth,innerHeight],renderPixels:canvas?[canvas.width,canvas.height]:null,dpr:devicePixelRatio,inputEvents:inputs.slice()};},
 };
}
