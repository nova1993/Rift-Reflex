import fs from 'node:fs';
import path from 'node:path';
import {gunzipSync} from 'node:zlib';
import {createHash} from 'node:crypto';
import assert from 'node:assert/strict';
const read=f=>{const b=gunzipSync(fs.readFileSync(f+'.gz')),n=b.readUInt32LE(12);return{j:JSON.parse(b.subarray(20,20+n)),bin:b.subarray(n+28)};};
// Compare every active primitive's actual attribute/index bytes and its
// original material name. This catches dropped geometry and resurrected pits.
function signatures(folder,index){
 const result=[];
 for(const chunk of index.chunks){const{j,bin}=read(path.join(folder,chunk.file));
  for(const i of j.scenes[j.scene||0].nodes){const n=j.nodes[i];if(n.mesh===undefined)continue;
   for(const p of j.meshes[n.mesh].primitives){const hash=createHash('sha256');
    hash.update(JSON.stringify(n.matrix||null));hash.update(j.materials[p.material]?.name||'');
    for(const [name,idx]of Object.entries({...p.attributes,indices:p.indices}).sort()){
     const a=j.accessors[idx],v=j.bufferViews[a.bufferView];hash.update(name);hash.update(JSON.stringify([a.count,a.componentType,a.type,a.byteOffset||0]));
     hash.update(bin.subarray(v.byteOffset||0,(v.byteOffset||0)+v.byteLength));
    }result.push(hash.digest('hex'));
   }
  }
 }return result.sort();
}
for(const [folder,name]of [['dist/assets/rift','rift-index.json'],['dist/assets/maps/howling-abyss','map-index.json']]){
 const original=JSON.parse(fs.readFileSync(path.join(folder,name))),streamed=JSON.parse(fs.readFileSync(path.join(folder,'stream-index.json')));
 assert.deepEqual(signatures(folder,streamed),signatures(folder,original),'Streaming must preserve exactly the active source geometry');
}
console.log('Streamed terrain preserves all active vertices, indices, materials and pit visibility');
