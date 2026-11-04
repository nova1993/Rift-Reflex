import assert from 'node:assert/strict';
import fs from 'node:fs';
import {OriginalAudio,AUDIO_CLIPS} from '../dist/threat-audio.mjs';

const audio=new OriginalAudio(),calls=[];
const live=new OriginalAudio(),effect={name:'jinx-r-travel',gain:{gain:{value:1}}},warning={name:'sion-r-warning',gain:{gain:{value:1}}};
live.voices.set('effect',effect);live.voices.set('warning',warning);
live.setVolume({master:.5,effects:.4,voices:.8});
assert.equal(effect.gain.gain.value,.2);assert.equal(warning.gain.gain.value,.4);
live.setVolume({master:0,effects:1,voices:1});assert.equal(effect.gain.gain.value,0);assert.equal(warning.gain.gain.value,0);
audio.play=(name,id)=>calls.push({name,id});
audio.stop=id=>calls.push({stop:id});
audio.event('spell9');audio.event('spell10');
assert.deepEqual(calls.map(c=>c.name),['briar-r-warning','sion-r-warning']);
for(const name of calls.map(c=>c.name)){
 const wav=fs.readFileSync(`dist/assets/threat-audio/${name}.wav`);
 assert.equal(wav.toString('ascii',0,4),'RIFF');
 assert.equal(wav.toString('ascii',8,12),'WAVE');
 assert(wav.length>10000,'Warning audio cannot be an empty placeholder');
}
calls.length=0;audio.event('spell7');audio.event('travel7:42');audio.event('impact7:42');
assert.deepEqual(calls,[{name:'ezreal-q-cast',id:undefined},{name:'ezreal-q-travel',id:'42'},{stop:'42'},{name:'ezreal-q-impact',id:undefined}]);
console.log('Original warning cues: Briar/Sion double-digit event routing and Ezreal lifecycle pass');

const nativeFetch=globalThis.fetch,nativeContext=globalThis.AudioContext;
try{
 let downloads=0;
 globalThis.AudioContext=class {resume(){return Promise.resolve();}decodeAudioData(){return Promise.resolve({duration:1});}};
 globalThis.fetch=async()=>{downloads++;return {ok:true,arrayBuffer:async()=>new ArrayBuffer(8)};};
 const preparing=new OriginalAudio(),progress=[];
 await Promise.all([preparing.unlock(n=>progress.push(n)),preparing.unlock()]);
 assert.equal(downloads,AUDIO_CLIPS.length,'concurrent launches share one sound preparation');
 assert.equal(progress.at(-1),AUDIO_CLIPS.length);
 await preparing.unlock();assert.equal(downloads,AUDIO_CLIPS.length,'loaded clips are reused');
 const blocked=new OriginalAudio({timeoutMs:5});
 blocked.context={resume:()=>new Promise(()=>{})};
 await assert.rejects(blocked.unlock(),/too long/,'a suspended audio device cannot block Start forever');
 assert.equal(blocked.loading,null,'a timeout releases the preparation lock');
 blocked.context=new AudioContext();await blocked.unlock();
 assert.equal(blocked.buffers.size,AUDIO_CLIPS.length,'preparation can succeed after a timeout');
}finally{globalThis.fetch=nativeFetch;globalThis.AudioContext=nativeContext;}
console.log('Sound preparation: progress, deduplication, cache reuse and timeout recovery pass');

for(const name of AUDIO_CLIPS)assert(fs.statSync(`dist/assets/threat-audio/${name}.wav`).size>1000);
calls.length=0;audio.event("spell12");audio.event("spell17");audio.event("burst14");assert.deepEqual(calls.map(c=>c.name),["ashe-w-cast","lux-r-cast","xerath-w-travel"]);
