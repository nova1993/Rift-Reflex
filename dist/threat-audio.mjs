const SPELLS=['jinx-w','caitlyn-q','jayce-q','jinx-r','lux-q','morgana-q','ashe-r','ezreal-q',null,'briar-r','sion-r','nidalee-q','ashe-w','blitzcrank-q','xerath-w','xerath-r','veigar-w','lux-r'];
export const AUDIO_CLIPS=[...SPELLS.slice(0,8).filter(Boolean).flatMap(n=>['cast','travel','impact'].map(p=>n+'-'+p)),'sion-r-warning','briar-r-warning'].concat(["nidalee-q-cast", "nidalee-q-travel", "nidalee-q-impact", "ashe-w-cast", "ashe-w-travel", "ashe-w-impact", "blitzcrank-q-cast", "blitzcrank-q-travel", "blitzcrank-q-impact", "lux-r-cast", "lux-r-travel", "lux-r-impact", "xerath-w-cast", "xerath-w-travel", "xerath-r-cast", "xerath-r-travel", "veigar-w-cast", "veigar-w-travel"]);
export class OriginalAudio {
 constructor({timeoutMs=30000}={}){this.context=null;this.buffers=new Map();this.voices=new Map();this.volume={};this.loading=null;this.serial=0;this.lastPlayed="none";this.played=0;this.timeoutMs=timeoutMs;}
 async unlock(onProgress=()=>{}){
  if(this.loading){void this.context?.resume().catch(()=>{});return this.loading;}
  this.context ||= new AudioContext();
  const controller=new AbortController();let timer;
  const timeout=new Promise((_,reject)=>{timer=setTimeout(()=>{controller.abort();reject(Error('Sound preparation took too long. Retry, or start without sound.'));},this.timeoutMs);});
  const prepare=(async()=>{
   await this.context.resume();controller.signal.throwIfAborted();
   onProgress(this.buffers.size,AUDIO_CLIPS.length);
   await Promise.all(AUDIO_CLIPS.filter(name=>!this.buffers.has(name)).map(async name=>{
    const r=await fetch('assets/threat-audio/'+name+'.wav',{signal:controller.signal});if(!r.ok)throw Error('Original sound unavailable: '+name);
    const audio=await this.context.decodeAudioData(await r.arrayBuffer());controller.signal.throwIfAborted();this.buffers.set(name,audio);onProgress(this.buffers.size,AUDIO_CLIPS.length);
   }));
  })();
  this.loading=Promise.race([prepare,timeout]).finally(()=>{clearTimeout(timer);controller.abort();this.loading=null;});
  return this.loading;
 }
 play(name,id){
  if(!this.context||this.context.state!=='running'||!this.buffers.has(name))return;
  const key=id??'one-'+this.serial++;this.stop(key);
  if(this.voices.size>=12)this.stop(this.voices.keys().next().value);
  const source=this.context.createBufferSource(),gain=this.context.createGain();source.buffer=this.buffers.get(name);source.loop=name==='jinx-r-travel';if(source.loop){source.loopStart=0;source.loopEnd=source.buffer.duration;}
  gain.gain.value=(this.volume.master??0.75)*(name.includes('warning')?(this.volume.voices??0.8):(this.volume.effects??0.7));source.connect(gain);gain.connect(this.context.destination);this.voices.set(key,{source,gain});source.onended=()=>{if(this.voices.get(key)?.source===source)this.voices.delete(key);source.disconnect();gain.disconnect();};source.start();this.lastPlayed=name;this.played++;
 }
 status(){return `${this.context?.state||"locked"} · ${this.buffers.size} clips · ${this.lastPlayed} · ${this.played} cues`; }
 stop(id){const v=this.voices.get(id);if(v){this.voices.delete(id);try{v.source.stop();}catch{}v.source.disconnect();v.gain.disconnect();}}
 stopAll(){for(const id of [...this.voices.keys()])this.stop(id);}
 event(event){let m;if((m=/^arenaCast:(\d+):(\d+)$/.exec(event))){const n={'0:1':'jinx-w','0:3':'jinx-r','3:0':'caitlyn-q','4:0':'jayce-q','15:0':'ezreal-q'}[m[1]+':'+m[2]];if(n)this.play(n+'-cast');}else if((m=/^spell(\d+)$/.exec(event)))this.play(SPELLS[+m[1]]+([9,10].includes(+m[1])?'-warning':'-cast'));else if((m=/^burst(\d+)$/.exec(event)))this.play(SPELLS[+m[1]]+'-travel');else if((m=/^travel(\d+):(\d+)$/.exec(event)))this.play(SPELLS[+m[1]]+'-travel',m[2]);else if((m=/^impact(\d+):(\d+)$/.exec(event))){this.stop(m[2]);this.play(SPELLS[+m[1]]+'-impact');}else if((m=/^stop:(\d+)$/.exec(event)))this.stop(m[1]);}
}
