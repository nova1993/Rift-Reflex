// Run after exporting/replacing Morgana.glb.gz. Preserve the installed game's
// textures, rig and animation bytes; correct its normalized-white vertex stream.
import fs from 'node:fs';
import {gunzipSync,gzipSync} from 'node:zlib';
import {createHash} from 'node:crypto';
import assert from 'node:assert/strict';
const root=new URL('../../../',import.meta.url);
const file=new URL('dist/assets/models/Morgana.glb.gz',root);
const raw=gunzipSync(fs.readFileSync(file));
const length=raw.readUInt32LE(12),g=JSON.parse(raw.subarray(20,20+length));
const binary=Buffer.from(raw.subarray(28+length));let corrected=0;
for(const mesh of g.meshes)for(const p of mesh.primitives){
 const a=g.accessors[p.attributes.COLOR_0];if(!a)continue;
 assert.equal(a.componentType,5121);assert.equal(a.normalized,true);assert.equal(a.type,'VEC4');
 const v=g.bufferViews[a.bufferView];
 for(let i=0;i<a.count;i++)for(let c=0;c<4;c++){
  const offset=(v.byteOffset||0)+(a.byteOffset||0)+i*(v.byteStride||4)+c;
  assert([1,255].includes(binary[offset]),'Unexpected color data: do not overwrite real vertex paint');
  if(binary[offset]===1){binary[offset]=255;corrected++;}
 }
}
// The source skin explicitly hides these submeshes until their animation events.
const hidden=new Set(['wings_open','flower']);
for(const mesh of g.meshes)mesh.primitives=mesh.primitives.filter(p=>!hidden.has(g.materials[p.material].name));
let json=Buffer.from(JSON.stringify(g));json=Buffer.concat([json,Buffer.alloc((4-json.length%4)%4,32)]);
const header=Buffer.alloc(20);header.write('glTF');header.writeUInt32LE(2,4);header.writeUInt32LE(28+json.length+binary.length,8);header.writeUInt32LE(json.length,12);header.writeUInt32LE(0x4e4f534a,16);
const bh=Buffer.alloc(8);bh.writeUInt32LE(binary.length);bh.writeUInt32LE(0x004e4942,4);
const packed=Buffer.concat([header,json,bh,binary]),gzip=gzipSync(packed,{level:9});fs.writeFileSync(file,gzip);
const sha256=createHash('sha256').update(gzip).digest('hex');
const indexFile=new URL('docs/model-index.json',root),index=JSON.parse(fs.readFileSync(indexFile));
Object.assign(index.Morgana,{bytes:packed.length,gzipBytes:gzip.length,sha256,materialCorrection:'Normalized unsigned-byte white must be 255, not 1. Source-hidden wings_open and flower excluded; original diffuse textures and animations preserved.'});fs.writeFileSync(indexFile,JSON.stringify(index,null,2)+'\n');
const packsFile=new URL('dist/asset-packs.json',root),packs=JSON.parse(fs.readFileSync(packsFile));Object.assign(packs.files['assets/models/Morgana.glb'],{bytes:packed.length,sha256});fs.writeFileSync(packsFile,JSON.stringify(packs));
console.log(JSON.stringify({correctedComponents:corrected,gzipBytes:gzip.length,sha256}));
