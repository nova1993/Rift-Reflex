import assert from 'node:assert/strict';
import fs from 'node:fs';
import {OriginalAudio} from '../dist/threat-audio.mjs';

const audio=new OriginalAudio(),calls=[];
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
 assert.equal(downloads,26,'concurrent launches share one sound preparation');
 assert.equal(progress.at(-1),26);
 await preparing.unlock();assert.equal(downloads,26,'loaded clips are reused');
 const blocked=new OriginalAudio({timeoutMs:5});
 blocked.context={resume:()=>new Promise(()=>{})};
 await assert.rejects(blocked.unlock(),/too long/,'a suspended audio device cannot block Start forever');
 assert.equal(blocked.loading,null,'a timeout releases the preparation lock');
 blocked.context=new AudioContext();await blocked.unlock();
 assert.equal(blocked.buffers.size,26,'preparation can succeed after a timeout');
}finally{globalThis.fetch=nativeFetch;globalThis.AudioContext=nativeContext;}
console.log('Sound preparation: progress, deduplication, cache reuse and timeout recovery pass');
