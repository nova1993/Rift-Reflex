import fs from 'node:fs';
import path from 'node:path';
import {gzipSync,gunzipSync} from 'node:zlib';
import {createHash} from 'node:crypto';
const root=process.cwd(),dist=path.join(root,'dist');
const manifestPath=path.join(dist,'asset-packs.json');
const manifest=JSON.parse(fs.readFileSync(manifestPath,'utf8'));
let before=0,after=0,count=0;
function scan(dir){for(const entry of fs.readdirSync(dir,{withFileTypes:true})){const file=path.join(dir,entry.name);if(entry.isDirectory()){scan(file);continue;}if(!file.endsWith('.glb'))continue;
 const rel=path.relative(dist,file).replaceAll('\\','/'),raw=fs.readFileSync(file),packed=gzipSync(raw,{level:9});
 if(!gunzipSync(packed).equals(raw))throw Error('Lossless round-trip failed: '+rel);
 if(!file.startsWith(dist+path.sep))throw Error('Unsafe asset path');
 fs.writeFileSync(file+'.gz',packed);fs.unlinkSync(file);
 manifest.files[rel]={file:rel+'.gz',bytes:raw.length,type:'model/gltf-binary',sha256:createHash('sha256').update(raw).digest('hex')};before+=raw.length;after+=packed.length;count++;
}}
scan(path.join(dist,'assets'));fs.writeFileSync(manifestPath,JSON.stringify(manifest));
console.log(JSON.stringify({packed:count,originalMiB:+(before/1048576).toFixed(2),transportMiB:+(after/1048576).toFixed(2),totalEntries:Object.keys(manifest.files).length}));
