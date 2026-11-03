import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import {gzipSync,gunzipSync} from 'node:zlib';
import {installAssetPacks} from '../dist/asset-packs.mjs';

const dist=path.resolve('dist'),manifest=JSON.parse(fs.readFileSync(path.join(dist,'asset-packs.json')));
const decoded=new Map();
for(const [logical,entry] of Object.entries(manifest.bundledFiles)){
 if(!decoded.has(entry.file))decoded.set(entry.file,gunzipSync(fs.readFileSync(path.join(dist,entry.file))));
 const bytes=decoded.get(entry.file);
 assert.equal(bytes.length,entry.bundleBytes);
 assert.deepEqual(bytes.subarray(entry.offset,entry.offset+entry.bytes),fs.readFileSync(path.join(dist,logical)),logical);
}
console.log(`Lossless textures: ${Object.keys(manifest.bundledFiles).length} original files verified in ${decoded.size} bundles`);

const saved={fetch:globalThis.fetch,window:globalThis.window,location:globalThis.location};
const origin='https://trainer.test/',events=[],calls=[];
const payload=Buffer.from('firstsecond'),compressed=gzipSync(payload);
const index={bundledFiles:{
 'assets/first.png':{file:'assets/bundle.gz',offset:0,bytes:5,bundleBytes:11,type:'image/png'},
 'assets/second.webp':{file:'assets/bundle.gz',offset:5,bytes:6,bundleBytes:11,type:'image/webp'},
},files:{'assets/model.glb':{file:'assets/model.glb.gz',bytes:11,type:'model/gltf-binary'}}};
globalThis.window={dispatchEvent:event=>events.push(event)};
globalThis.location={href:origin};
let bundleFailures=0,alwaysFail=false;
function mock(){
 globalThis.fetch=async input=>{
  const url=new URL(typeof input==='string'?input:input.url||input,origin).pathname;
  calls.push(url);
  if(url==='/asset-packs.json')return Response.json(index);
  if(url==='/assets/bundle.gz'){
   if(alwaysFail||bundleFailures-->0)return new Response('unavailable',{status:503});
   return new Response(compressed);
  }
  if(url==='/assets/model.glb.gz')return new Response(compressed);
  if(url==='/assets/first.png')return new Response('first');
  if(url==='/assets/second.webp')return new Response('second');
  return new Response('unrelated');
 };
}
try{
 mock();await installAssetPacks();
 const [first,second]=await Promise.all([fetch(origin+'assets/first.png'),fetch(origin+'assets/second.webp')]);
 assert.equal(await first.text(),'first');assert.equal(await second.text(),'second');
 assert.equal(first.headers.get('content-type'),'image/png');assert.equal(second.headers.get('content-type'),'image/webp');
 assert.equal(calls.filter(x=>x==='/assets/bundle.gz').length,1,'Concurrent textures share a download');
 assert.equal(await (await fetch(origin+'assets/first.png')).text(),'first');
 assert.equal(calls.filter(x=>x==='/assets/bundle.gz').length,1,'Loaded bundles are reused');
 assert.equal(await (await fetch(origin+'assets/model.glb')).text(),'firstsecond','Existing model packs remain supported');
 assert.equal(await (await fetch(origin+'other')).text(),'unrelated');
 const aborted=new AbortController();aborted.abort();
 await assert.rejects(fetch(origin+'assets/first.png',{signal:aborted.signal}),error=>error.name==='AbortError');
 assert.equal(events.filter(x=>x.type==='asset-error').length,0,'Cancellation is not an asset failure');
 calls.length=0;bundleFailures=1;mock();await installAssetPacks();
 assert.equal(await (await fetch(origin+'assets/first.png')).text(),'first');
 assert.equal(calls.filter(x=>x==='/assets/bundle.gz').length,2,'One interrupted bundle retries successfully');
 calls.length=0;alwaysFail=true;mock();await installAssetPacks();
 const fallback=await Promise.all([fetch(origin+'assets/first.png'),fetch(origin+'assets/second.webp')]);
 assert.deepEqual(await Promise.all(fallback.map(x=>x.text())),['first','second']);
 assert.equal(await (await fetch(origin+'assets/first.png')).text(),'first');
 assert.equal(calls.filter(x=>x==='/assets/bundle.gz').length,2,'Failed bundle cannot start a retry storm');
 assert.equal(events.filter(x=>x.type==='asset-error').length,0,'Successful original-file fallback keeps the game usable');
 console.log('Transport: concurrent downloads, reuse, model compatibility, cancellation, retry and fallback pass');
}finally{
 for(const [key,value] of Object.entries(saved)){if(value===undefined)delete globalThis[key];else globalThis[key]=value;}
}
