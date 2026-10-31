// Select mutually exclusive original terrain variants; retain all source bytes.
import fs from 'node:fs';
import path from 'node:path';
import zlib from 'node:zlib';
import crypto from 'node:crypto';
const root=path.resolve(import.meta.dirname,'../../..');
const folder=path.join(root,'dist/assets/rift');
const packsPath=path.join(root,'dist/asset-packs.json');
const packs=JSON.parse(fs.readFileSync(packsPath));
const indexPath=path.join(folder,'rift-index.json');
const index=JSON.parse(fs.readFileSync(indexPath));
const report=[];
for(const file of ['rift-chunk-06.glb','rift-chunk-09.glb']){
 const target=path.join(folder,file+'.gz'),raw=zlib.gunzipSync(fs.readFileSync(target));
 const length=raw.readUInt32LE(12),g=JSON.parse(raw.subarray(20,20+length));
 const binary=raw.subarray(20+length); // includes original BIN header/data
 const variants=new Set();
 for(const [i,node] of g.nodes.entries()){
  if(node.mesh===undefined)continue;
  const names=g.meshes[node.mesh].primitives.map(p=>g.materials[p.material]?.name||'');
  if(names.some(n=>/Baron_(Tunnel|Walled|Upgraded)_|DragonPit_Ocean_/i.test(n))){
   variants.add(i);report.push({file,node:node.name,materials:names});
  }
 }
 for(const scene of g.scenes)scene.nodes=scene.nodes.filter(i=>!variants.has(i));
 let json=Buffer.from(JSON.stringify(g));json=Buffer.concat([json,Buffer.alloc((4-json.length%4)%4,32)]);
 const header=Buffer.alloc(20);header.write('glTF');header.writeUInt32LE(2,4);header.writeUInt32LE(20+json.length+binary.length,8);header.writeUInt32LE(json.length,12);header.writeUInt32LE(0x4e4f534a,16);
 const output=Buffer.concat([header,json,binary]);fs.writeFileSync(target,zlib.gzipSync(output,{level:9}));
 const logical='assets/rift/'+file;packs.files[logical].bytes=output.length;
 packs.files[logical].sha256=crypto.createHash('sha256').update(output).digest('hex');
 const chunk=index.chunks.find(c=>c.file===file);chunk.bytes=output.length;chunk.visibleMeshes=g.scenes[0].nodes.length;
}
index.pitVariantSelection='Original base Baron and Dragon terrain only. Tunnel, Walled, Upgraded Baron and Ocean Dragon variants are excluded from the default scene; their source binary data is retained.';
fs.writeFileSync(indexPath,JSON.stringify(index,null,2)+'\n');
fs.writeFileSync(packsPath,JSON.stringify(packs)+'\n');
fs.writeFileSync(path.join(folder,'pit-variant-selection.json'),JSON.stringify({selection:'base',excluded:report},null,2)+'\n');
console.log(JSON.stringify({excludedVariants:report.length,files:2}));
