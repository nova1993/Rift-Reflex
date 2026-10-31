// Fit the live preview to the space left by the interface, including portrait layouts.
export function mountResponsive(){
 let framing={zoom:15,preview_center:[0,0]};
 const measure=()=>{
  const hero=document.querySelector('.hero-info');if(!hero||!hero.getClientRects().length)return;
  const r=hero.getBoundingClientRect(),h=innerHeight,w=innerWidth;
  const height=Math.max(180,Math.min(r.height*.88,r.width*.95));
  framing={zoom:Math.min(30,Math.max(9,8.9*h/height)),preview_center:[(r.left+r.width*.65)/w*2-1,1-(r.top+r.height*.47)/h*2]};
 };
 const observer=new ResizeObserver(measure);observer.observe(document.documentElement);observer.observe(document.querySelector('.hero-info'));
 document.querySelector('#menu').addEventListener('scroll',measure,{passive:true});
 const coarse=matchMedia('(pointer:coarse)');
 const touchQA=new URLSearchParams(location.search).has('touch-review');
 const enable=()=>{document.body.classList.add('touch-controls');};
 if(coarse.matches||touchQA)enable();
 coarse.addEventListener('change',e=>{if(e.matches)enable();});
 document.addEventListener('pointerdown',e=>{if(e.pointerType==='touch')enable();},{passive:true});
 return {preview:()=>framing,touch:()=>document.body.classList.contains('touch-controls')};
}
