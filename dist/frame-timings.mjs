// Bounded O(1) recording; long visible-page stalls must remain in the report.
export class FrameTimings {
 constructor(capacity=1800){this.capacity=capacity;this.reset();}
 reset(){this.frames=[];this.index=0;this.samples=0;}
 record(ms){if(!Number.isFinite(ms)||ms<=0)return;this.frames[this.index]=ms;this.index=(this.index+1)%this.capacity;this.samples++;}
 summary(){const a=this.frames.slice().sort((x,y)=>x-y),n=a.length,p=q=>n?+a[Math.floor((n-1)*q)].toFixed(2):null,total=a.reduce((sum,v)=>sum+v,0);return {renderSamples:this.samples,windowSamples:n,windowSeconds:+(total/1000).toFixed(2),averageFps:n?+(1000*n/total).toFixed(1):null,frameMs:{p50:p(.5),p95:p(.95),p99:p(.99),max:n?+a[n-1].toFixed(2):null},framesOver50ms:a.filter(v=>v>50).length};}
}
