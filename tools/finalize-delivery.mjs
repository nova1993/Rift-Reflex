import fs from 'node:fs';
import path from 'node:path';
import {createHash} from 'node:crypto';
import {gunzipSync} from 'node:zlib';
const root=path.resolve('dist'),index=path.join(root,'asset-packs.json'),m=JSON.parse(fs.readFileSync(index));
const rewrites=[];
const cells=new Set();
for(const folder of ['assets/rift','assets/maps/howling-abyss'])for(const c of JSON.parse(fs.readFileSync(path.join(root,folder,'stream-index.json'))).chunks)cells.add(folder+'/'+c.file);
for(const logical of Object.keys(m.files))if(/\/stream-[a-f0-9]{20}\.glb$/.test(logical)&&!cells.has(logical)){
 const target=path.resolve(root,m.files[logical].file);if(!target.startsWith(root+path.sep))throw Error('Unsafe generated cell');fs.unlinkSync(target);delete m.files[logical];
}
const pkg=path.join(root,'pkg');for(const name of fs.readdirSync(pkg))if(/^engine-[a-f0-9]{20}\.wasm\.gz$/.test(name)&&'pkg/'+name!==m.engine.file){const target=path.resolve(pkg,name);if(!target.startsWith(pkg+path.sep))throw Error('Unsafe generated engine');fs.unlinkSync(target);}
for(const [logical,e]of Object.entries(m.files)){
 const file=path.resolve(root,e.file);if(!file.startsWith(root+path.sep))throw Error('Invalid delivery path');
 const data=fs.readFileSync(file);e.transferBytes=data.length;e.sha256=createHash('sha256').update(e.encoding==='identity'?data:gunzipSync(data)).digest('hex');
 if(e.encoding==='identity'&&e.type==='image/webp')rewrites.push('/'+logical+' /'+e.file+' 200');
}
// Backward-compatible logical terrain URLs for an already-open older client.
fs.writeFileSync(path.join(root,'_redirects'),rewrites.join('\n')+'\n');
const bundleSizes=new Map();for(const e of Object.values(m.bundledFiles)){if(!bundleSizes.has(e.file))bundleSizes.set(e.file,fs.statSync(path.join(root,e.file)).size);e.transferBytes=bundleSizes.get(e.file);}
delete m.versionHash;m.versionHash=createHash('sha256').update(JSON.stringify(m)).digest('hex').slice(0,20);
fs.writeFileSync(index,JSON.stringify(m));
const bundleDir=path.join(root,'assets','bundles'),used=new Set(Object.values(m.bundledFiles).map(e=>path.resolve(root,e.file)));
for(const name of fs.readdirSync(bundleDir)){const target=path.resolve(bundleDir,name);if(target.startsWith(bundleDir+path.sep)&&name.endsWith('.bin.gz')&&!used.has(target))fs.unlinkSync(target);}
console.log(JSON.stringify({version:m.versionHash,compatibilityRewrites:rewrites.length,files:Object.keys(m.files).length,bundles:used.size}));
