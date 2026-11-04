function playLoadingAnimation(){
 const video=document.querySelector('#bootVideo');
 if(!video)return ()=>{};
 const motion=matchMedia('(prefers-reduced-motion: reduce)');
 let stopped=false,loaded=false;
 const poster=()=>video.parentElement.classList.remove('playing');
 const playing=()=>{if(stopped||motion.matches){video.pause();return;}video.parentElement.classList.add('playing');};
 const update=()=>{
  if(stopped||document.hidden||motion.matches){video.pause();if(motion.matches)poster();return;}
  if(!loaded){for(const source of video.querySelectorAll('source'))source.src=source.dataset.src;video.load();loaded=true;}
  video.muted=true;video.play().catch(poster);
 };
 video.addEventListener('playing',playing);video.addEventListener('error',poster);
 motion.addEventListener('change',update);document.addEventListener('visibilitychange',update);update();
 return ()=>{if(stopped)return;stopped=true;video.pause();motion.removeEventListener('change',update);document.removeEventListener('visibilitychange',update);video.removeEventListener('playing',playing);video.removeEventListener('error',poster);video.removeAttribute('src');for(const source of video.querySelectorAll('source'))source.removeAttribute('src');video.load();};
}
export function createBootScreen(){
 const screen=document.querySelector('#boot'),title=document.querySelector('#bootText'),detail=document.querySelector('#bootDetail'),bar=document.querySelector('#bootProgress'),retry=document.querySelector('#retryBoot');
 let finished=false,failed=false;
 const stopAnimation=playLoadingAnimation();
 const phase=(name,info='')=>{if(finished||failed)return;title.textContent=name;detail.textContent=info;screen.classList.add('preparing');};
 return {
  phase,
  showMenu(){screen.hidden=true;stopAnimation();document.body.classList.add('lobby-ready');},
  async download(url){
   title.textContent='Loading the engine';screen.classList.add('preparing');
   const response=await fetch(url,{cache:'force-cache',signal:AbortSignal.timeout(120000)});if(!response.ok)throw Error('The engine could not download. Please retry.');
   const total=Number(response.headers.get('Content-Length'));
   if(total>0)screen.classList.remove('preparing');
   let received=0;
   const progress=new TransformStream({transform(value,controller){received+=value.byteLength;
    detail.textContent=(received/1048576).toFixed(1)+' MB'+(total?' / '+(total/1048576).toFixed(1)+' MB':'');
    bar.style.width=total?Math.min(100,received/total*100)+'%':'40%';
    controller.enqueue(value);
   }});
   return new Response(response.body.pipeThrough(progress).pipeThrough(new DecompressionStream('gzip')),{headers:{'Content-Type':'application/wasm'}});
  },
  assets(){if(finished||failed)return;phase('Preparing the Rift','Champions, terrain and spell effects');},
  slow(){if(!finished&&!failed){screen.hidden=false;title.textContent='Loading is taking longer than expected';detail.textContent='Still preparing the original assets. You can retry if loading has stopped.';retry.hidden=false;}},
  fail(message,file=''){failed=true;stopAnimation();screen.hidden=false;screen.classList.remove('leaving','preparing');title.textContent=message;detail.textContent=file;retry.hidden=false;},
  async finish(){if(finished||failed)return;finished=true;stopAnimation();retry.hidden=true;await document.fonts.ready;title.textContent='Ready to play';detail.textContent='';screen.classList.remove('preparing');bar.style.width='100%';screen.classList.add('leaving');document.body.classList.add('lobby-ready');setTimeout(()=>{screen.hidden=true;},450);}
 };
}
