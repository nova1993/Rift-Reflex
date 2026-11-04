// Lossless transport bundles. Keep the original files and their logical URLs.
import fs from 'node:fs';
import path from 'node:path';
import {gzipSync,gunzipSync} from 'node:zlib';
import {createHash} from 'node:crypto';
const dist=path.resolve('dist'),output=path.join(dist,'assets/bundles');
const manifestPath=path.join(dist,'asset-packs.json');
const manifest=JSON.parse(fs.readFileSync(manifestPath));
manifest.bundledFiles={};fs.mkdirSync(output,{recursive:true});
let files=0,original=0,transport=0,bundles=0;
const owners=new Map(),groups=new Map();
const recipes=JSON.parse(fs.readFileSync('source-assets/runtime-recipes.json'));
for(const [champ,spells] of Object.entries(recipes.champions))for(const [slot,phases] of Object.entries(spells))for(const list of Object.values(phases))for(const r of list){
 if(r.disabled)continue;
 for(const p of [r.texture,...Object.values(r.shader||{}).map(s=>s?.texture)].filter(Boolean)){
  const key='assets/'+p;if(!owners.has(key))owners.set(key,new Set());owners.get(key).add(champ+'-'+slot);
 }
}
function pack(group,items){
 if(!items.length)return;
 const raw=Buffer.concat(items.map(x=>x.bytes)),gzip=gzipSync(raw,{level:9});
 if(!gunzipSync(gzip).equals(raw))throw Error('Bundle round-trip failed');
 const hash=createHash('sha256').update(gzip).digest('hex').slice(0,16);
 const file=`assets/bundles/${group}-${hash}.bin.gz`;fs.writeFileSync(path.join(dist,file),gzip);
 let offset=0;for(const item of items){manifest.bundledFiles[item.key]={file,offset,bytes:item.bytes.length,bundleBytes:raw.length,type:item.key.endsWith('.webp')?'image/webp':'image/png'};offset+=item.bytes.length;files++;}
 original+=raw.length;transport+=gzip.length;bundles++;
}
for(const dir of fs.readdirSync(path.join(dist,'assets'),{withFileTypes:true}).filter(x=>x.isDirectory()&&x.name.startsWith('vfx')).sort((a,b)=>a.name.localeCompare(b.name))){
 const folder=path.join(dist,'assets',dir.name,'textures');if(!fs.existsSync(folder))continue;
 for(const name of fs.readdirSync(folder).sort()){
  if(!/\.(png|webp)$/i.test(name))continue;
  const bytes=fs.readFileSync(path.join(folder,name));
  const key=`assets/${dir.name}/textures/${name}`,users=[...(owners.get(key)||[])].sort();
  const group=users.length?users.join('-').toLowerCase():'unused';
  if(!groups.has(group))groups.set(group,[]);groups.get(group).push({key,bytes});
 }
}
for(const [group,all] of groups){let items=[],size=0;for(const item of all){if(size+item.bytes.length>512*1024&&items.length){pack(group,items);items=[];size=0;}items.push(item);size+=item.bytes.length;}pack(group,items);}
fs.writeFileSync(manifestPath,JSON.stringify(manifest));
console.log(JSON.stringify({files,bundles,originalMB:+(original/1048576).toFixed(2),transportMB:+(transport/1048576).toFixed(2)}));
