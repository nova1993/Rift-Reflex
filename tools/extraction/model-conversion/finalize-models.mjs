import fs from 'node:fs';
import path from 'node:path';
const out='C:/Users/EM/Documents/Codex/2026-10-30/i-x20/outputs/arcane-survivors/dist/assets/models';
const index=JSON.parse(fs.readFileSync(path.join(out,'model-index.json')));
const hidden={Vi:new Set(['Teacup']),Caitlyn:new Set(['Flag','Teacup']),DrMundo:new Set(['BodyUlt','WeaponUlt','R_CapacitorUlt','L_CapacitorUlt','Bag','ToeTag','Clipboard','BagProps'])};
let total=0;
for(const [name,meta] of Object.entries(index)){
 const file=path.join(out,meta.file), buf=fs.readFileSync(file);
 if(buf.readUInt32LE(0)!==0x46546c67 || buf.readUInt32LE(4)!==2 || buf.readUInt32LE(8)!==buf.length) throw Error('Invalid GLB header: '+name);
 const jsonLength=buf.readUInt32LE(12), dataStart=20+jsonLength;
 const j=JSON.parse(buf.subarray(20,dataStart));
 const bin=buf.subarray(dataStart+8,dataStart+8+buf.readUInt32LE(dataStart));
 const removed=[];
 for(const mesh of j.meshes??[]){mesh.primitives=mesh.primitives.filter(p=>{
  const mat=j.materials?.[p.material]?.name;
  if(hidden[name]?.has(mat)){removed.push(mat);return false;}return true;
 });}
 for(const image of j.images??[]){if(image.uri || image.mimeType!=='image/png')throw Error('Nonembedded/nonPNG texture: '+name);}
 for(const view of j.bufferViews??[]){if((view.byteOffset??0)+view.byteLength>bin.length)throw Error('Buffer overflow: '+name);}
 for(const anim of j.animations??[]){for(const channel of anim.channels){if(channel.target.node>=j.nodes.length)throw Error('Invalid animated node: '+name);}}
 for(const mat of j.materials??[]){if(mat.pbrMetallicRoughness){mat.pbrMetallicRoughness.metallicFactor=0;mat.pbrMetallicRoughness.roughnessFactor=1;}}
 const json=Buffer.from(JSON.stringify(j));
 const paddedJson=Buffer.alloc(Math.ceil(json.length/4)*4,32);json.copy(paddedJson);
 const result=Buffer.alloc(12+8+paddedJson.length+8+bin.length);
 result.writeUInt32LE(0x46546c67,0);result.writeUInt32LE(2,4);result.writeUInt32LE(result.length,8);
 result.writeUInt32LE(paddedJson.length,12);result.writeUInt32LE(0x4e4f534a,16);paddedJson.copy(result,20);
 const p=20+paddedJson.length;result.writeUInt32LE(bin.length,p);result.writeUInt32LE(0x004e4942,p+4);bin.copy(result,p+8);
 fs.writeFileSync(file,result);
 meta.bytes=result.length;meta.animationRoles={attack:0,idle:1,run:2};meta.recommendedScale=0.01;meta.removedInactiveSubmeshes=removed;
 meta.sourceMesh=meta.sourceMesh.replaceAll('\\','/').split('/extracted/')[1];
 meta.sourceWad=meta.sourceWad.replace('C:/Riot Games/League of Legends/','');
 total+=result.length;
 console.log(JSON.stringify({name,file:meta.file,bytes:result.length,animations:meta.animations.length,removedInactiveSubmeshes:removed}));
}
fs.writeFileSync(path.join(out,'model-index.json'),JSON.stringify(index,null,2)+'\n');
console.log('Verified '+Object.keys(index).length+' GLBs; total '+total+' bytes');
