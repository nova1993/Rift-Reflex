import fs from 'node:fs';
import path from 'node:path';
import {gunzipSync} from 'node:zlib';
import assert from 'node:assert/strict';

const dist=path.resolve('dist');
const packs=JSON.parse(fs.readFileSync(path.join(dist,'asset-packs.json'))).files;
const files=[];
function walk(dir){for(const e of fs.readdirSync(dir,{withFileTypes:true})){const f=path.join(dir,e.name);if(e.isDirectory())walk(f);else files.push(f);}}
walk(dist);
function exists(logical){return fs.existsSync(path.join(dist,logical))||!!packs[logical];}
let bytes=0,largest=0,glbs=0,emitters=0;
const skinnedEffects=new Set();
for(const f of files){const size=fs.statSync(f).size;bytes+=size;largest=Math.max(largest,size);assert(size<25*1048576,`File too large: ${f}`);}
// Cloudflare Pages hosts this project; keep a 320 MiB project budget and its 25 MiB per-file limit.
assert(bytes<320*1048576,'Deployment exceeds project asset budget');
for(const [logical,entry] of Object.entries(packs)){
  const raw=fs.readFileSync(path.join(dist,entry.file));
  const b=entry.encoding==='identity'?raw:gunzipSync(raw);
  assert.equal(b.length,entry.bytes,logical);
  if(!logical.endsWith('.glb'))continue;
  glbs++;assert.equal(b.toString('ascii',0,4),'glTF',logical);assert.equal(b.readUInt32LE(8),b.length,logical);
  const j=JSON.parse(b.subarray(20,20+b.readUInt32LE(12)).toString());
  if(logical.startsWith('assets/rift/rift-chunk-')){
    const bin=b.subarray(28+b.readUInt32LE(12));
    for(const mesh of j.meshes)for(const p of mesh.primitives){
      if(!j.materials[p.material].name?.includes('VertexDeform'))continue;
      const a=j.accessors[p.attributes.COLOR_0],v=j.bufferViews[a.bufferView],offset=(v.byteOffset||0)+(a.byteOffset||0);
      assert(bin[offset+1]>bin[offset]&&bin[offset+1]>bin[offset+2],'Grass tint must be green, not map-padding blue');
      for(let i=0;i<a.count;i++)assert.equal(bin[offset+i*(v.byteStride||4)+3],255,'Wind weights cannot become leaf opacity');
    }
  }
  if(logical.includes('/vfx-')&&j.skins?.length){
    skinnedEffects.add(logical);
    assert(j.scenes?.length&&j.animations?.length,`Effect needs its complete animated scene: ${logical}`);
    for(const skin of j.skins)for(const joint of skin.joints)assert(j.nodes[joint],`Missing effect joint: ${logical}`);
  }
  if(logical==='assets/rift/rift-chunk-06.glb'||logical==='assets/rift/rift-chunk-09.glb'){
    const active=j.scenes[j.scene||0].nodes.flatMap(i=>j.meshes[j.nodes[i].mesh]?.primitives.map(p=>j.materials[p.material]?.name)||[]);
    assert(active.every(n=>!/Baron_(Tunnel|Walled|Upgraded)_|DragonPit_Ocean_/i.test(n)),'Mutually exclusive pit variants must not cover the base entrance');
    assert(active.some(n=>/Ground_B2_BaronPit_A_MAT|Ground_D4_DragonPit_A_MAT/.test(n)),'Original base pit floor remains active');
    if(logical.endsWith('06.glb'))assert(active.some(n=>/Chaos_Baron_A_MAT/.test(n))&&active.some(n=>/Chaos_Baron_B_MAT/.test(n)),'Base pit wall geometry retained');
  }
  if(['assets/models/Morgana.glb','assets/models/Briar.glb'].includes(logical)){
    const bin=b.subarray(28+b.readUInt32LE(12));
    for(const mesh of j.meshes)for(const p of mesh.primitives){
      assert(!['wings_open','flower','HeadFrenzy','FrenzyDaggers'].includes(j.materials[p.material].name),'Source-hidden submesh is visible');
      const a=j.accessors[p.attributes.COLOR_0],v=j.bufferViews[a.bufferView];
      for(let i=0;i<a.count;i++)for(let c=0;c<4;c++)assert.equal(bin[(v.byteOffset||0)+(a.byteOffset||0)+i*(v.byteStride||4)+c],255,'Vertex colors darken original textures');
    }
  }
  assert(!(j.extensionsRequired??[]).includes('EXT_texture_webp'),`Use Bevy image loading, not unsupported glTF WebP extension: ${logical}`);
  for(const ref of [...(j.images??[]),...(j.buffers??[])])if(ref.uri&&!ref.uri.startsWith('data:')){
    const dep=path.posix.normalize(path.posix.join(path.posix.dirname(logical),decodeURIComponent(ref.uri)));
    assert(exists(dep),`${logical} missing ${dep}`);
  }
  for(const node of j.nodes??[])if(node.mesh!==undefined)assert(node.mesh<j.meshes.length,`Invalid mesh in ${logical}`);
}
const recipes=JSON.parse(fs.readFileSync(path.resolve('source-assets/runtime-recipes.json')));
for(const champ of Object.values(recipes.champions))for(const spell of Object.values(champ))for(const phase of Object.values(spell))for(const recipe of phase){
  emitters++;for(const p of [recipe.texture,recipe.mesh,...Object.values(recipe.shader??{}).map(s=>s?.texture)].filter(Boolean))assert(exists('assets/'+p),`Missing VFX asset: ${p}`);
  if(skinnedEffects.has('assets/'+recipe.mesh))assert(recipe.meshAnimated,`Joint-weighted effect must load its skeleton: ${recipe.mesh}`);
}
console.log(JSON.stringify({files:files.length,packedGlbs:glbs,effectEmitters:emitters,archiveMiB:+(bytes/1048576).toFixed(2),largestFileMiB:+(largest/1048576).toFixed(2)}));
