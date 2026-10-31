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
