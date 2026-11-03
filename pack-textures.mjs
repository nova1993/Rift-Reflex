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
 let items=[],size=0;
 for(const name of fs.readdirSync(folder).sort()){
  if(!/\.(png|webp)$/i.test(name))continue;
  const bytes=fs.readFileSync(path.join(folder,name));
  if(size+bytes.length>4*1048576&&items.length){pack(dir.name,items);items=[];size=0;}
  items.push({key:`assets/${dir.name}/textures/${name}`,bytes});size+=bytes.length;
 }
 pack(dir.name,items);
}
fs.writeFileSync(manifestPath,JSON.stringify(manifest));
console.log(JSON.stringify({files,bundles,originalMB:+(original/1048576).toFixed(2),transportMB:+(transport/1048576).toFixed(2)}));
