import assert from 'node:assert/strict';
import fs from 'node:fs';
import {gunzipSync} from 'node:zlib';
const recipes=JSON.parse(fs.readFileSync('source-assets/runtime-recipes.json','utf8')).champions;
for(const [champ,slot,phases] of [['Lux','R',['cast','beamWarning','beam']],['Ashe','W',['missile','impact']],['Nidalee','Q',['cast','missile']],['Blitzcrank','Q',['cast','missile']],['Xerath','W',['warning','detonate']],['Xerath','R',['warning','detonate']],['Veigar','W',['warning','detonate']]]){
 for(const phase of phases)assert(recipes[champ][slot][phase].some(e=>e.texture&&!e.disabled),`${champ} ${slot} ${phase} requires visible original emitters`);
}
assert(recipes.Lux.R.beam.filter(e=>!e.disabled).every(e=>e.beamLength===34&&e.delay<0.1),'beam endpoints and release timing must agree');
for(const [champ,clips] of Object.entries(JSON.parse(fs.readFileSync('docs/aram-reference-models.json','utf8')))){
 const b=gunzipSync(fs.readFileSync(`dist/assets/models/${champ}.glb.gz`));const g=JSON.parse(b.subarray(20,20+b.readUInt32LE(12)));
 assert.deepEqual(g.animations.map(a=>a.name),clips,`${champ}: spell slots must preserve animation order`);
}
let grass=0;
for(const name of fs.readdirSync('dist/assets/maps/howling-abyss').filter(n=>n.endsWith('.glb.gz'))){
 const b=gunzipSync(fs.readFileSync(`dist/assets/maps/howling-abyss/${name}`));const size=b.readUInt32LE(12),g=JSON.parse(b.subarray(20,20+size)),data=b.subarray(28+size);
 for(const m of g.meshes)for(const p of m.primitives){if(!g.materials[p.material].name?.endsWith('/Wall_of_Grass'))continue;
  const a=g.accessors[p.attributes.COLOR_0],v=g.bufferViews[a.bufferView],start=(v.byteOffset||0)+(a.byteOffset||0);
  for(let i=0;i<a.count;i++){const o=start+i*(v.byteStride||4);assert(data[o+1]>data[o]&&data[o+1]>data[o+2]);assert.equal(data[o+3],255);}grass++;
 }
}
assert(grass>0);console.log('Reference spell assets, animation slots, beam timing and green ARAM brush pass');
