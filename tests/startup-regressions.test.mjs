import assert from 'node:assert/strict';
import {storageAdapter} from '../dist/browser-storage.mjs';
import {readProfile,cleanProfile,applyResult,TIERS,TIMES,LIMITS,RATES,MIN_THREATS} from '../dist/progression.mjs';
import {requiredAudio,AUDIO_CLIPS,OriginalAudio} from '../dist/threat-audio.mjs';
const blocked=storageAdapter(()=>{throw Error('Storage denied');});
assert.equal(readProfile(blocked,'release').rank,0);
assert.throws(()=>blocked.setItem('rift-reflex-v4-release','{}'),/denied/);
const map=new Map([['rift-reflex-v4-release','{"name":"Keep me"']]);
const s=storageAdapter(()=>({getItem:k=>map.get(k)||null,setItem:(k,v)=>map.set(k,v)}));
s.setItem('rift-reflex-v4-release','{"name":"Recovered"}');
assert.equal(map.get('rift-reflex-v4-release.unreadable-backup'),'{{'.slice(0,1)+'"name":"Keep me"');
assert.equal(JSON.parse(map.get('rift-reflex-v4-release')).name,'Recovered');
let p=cleanProfile({},'release');
for(let tier=0;tier<TIERS.length;tier++){
 assert.equal(p.rank,tier);
 const result={id:'qa-'+tier,profile:'release',patch:'16.21',champion:'Yasuo',tier,stage:2,hits:0,dodged:MIN_THREATS[tier]+20,best:20,seconds:TIMES[tier],passed:true,objective:true,preset:'level6-route-v1',completedLocations:3};
 for(const invalid of [{tier:tier+1},{completedLocations:2},{seconds:TIMES[tier]-1},{hits:LIMITS[tier]+1},{dodged:0},{practice:true},{objective:false}]){
  const q=applyResult(p,{...result,...invalid});assert.deepEqual(q.completed,p.completed,`invalid result must not promote ${tier}`);
 }
 p=applyResult(p,result);assert.equal(p.completed[tier],7);assert.equal(p.rank,Math.min(10,tier+1));
 p=readProfile({getItem:()=>JSON.stringify(p)},'release');assert.equal(p.completed[tier],7);
 assert(requiredAudio({tier}).every(n=>AUDIO_CLIPS.includes(n)));
}
assert.equal(p.mastered,true);
assert(requiredAudio().length<AUDIO_CLIPS.length/2,'Copper must not preload the complete audio catalog');
assert(!requiredAudio({tier:0}).includes('sion-r-warning'));
assert(requiredAudio({tier:8}).includes('sion-r-warning'));
assert(requiredAudio({mode:'arena',seconds:180}).includes('lux-r-cast'));
const native={fetch:globalThis.fetch,AudioContext:globalThis.AudioContext};let calls=0;
try{
 globalThis.AudioContext=class{resume(){return Promise.resolve();}decodeAudioData(){return Promise.resolve({});}};
 globalThis.fetch=async()=>{calls++;return {ok:true,arrayBuffer:async()=>new ArrayBuffer(8)};};
 const a=new OriginalAudio();await a.unlock(()=>{},requiredAudio());assert.equal(calls,requiredAudio().length);
 await a.unlock(()=>{},requiredAudio());assert.equal(calls,requiredAudio().length);
 await a.unlock(()=>{},requiredAudio({tier:1}));assert.equal(calls,requiredAudio({tier:1}).length);
}finally{Object.assign(globalThis,native);}
console.log('Startup regressions: blocked/corrupt storage, all 11 rank promotions, rejected invalid results, lazy audio and retry reuse passed');
