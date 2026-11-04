// Weighted loading phases, driven by measured work (never an elapsed timer).
// Scene dependencies are discovered by the engine; reserve the final 5% for
// their decoding/GPU preparation and only report 100 after its readiness gate.
export class LoadingProgress {
 constructor(){this.engine=0;this.sceneStarted=false;this.received=0;this.total=0;this.percent=0;this.complete=false;}
 engineBytes(received,total){if(total>0)this.engine=Math.min(1,received/total);return this.value();}
 engineReady(){this.engine=1;this.sceneStarted=true;this.received=0;this.total=0;return this.value();}
 assets({received=0,total=0}){this.received=received;this.total=total;return this.value();}
 value(){
  if(this.complete)return 100;
  const downloaded=this.sceneStarted&&this.total>0?Math.min(1,this.received/this.total):0;
  this.percent=Math.max(this.percent,Math.floor(this.engine*30+downloaded*65));
  return this.percent;
 }
 ready(){this.complete=true;this.percent=100;return 100;}
 restart(){this.complete=false;this.percent=30;this.received=0;this.total=0;}
}
