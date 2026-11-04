import {readFileSync,writeFileSync,unlinkSync} from 'node:fs';
import {gzipSync} from 'node:zlib';
import {createHash} from 'node:crypto';
const path = new URL('./dist/pkg/arcane_survivors_bg.wasm', import.meta.url);
const compressed=gzipSync(readFileSync(path),{level:9});
writeFileSync(new URL('./dist/pkg/arcane_survivors_bg.wasm.gz',import.meta.url),compressed);
const hash=createHash('sha256').update(compressed).digest('hex').slice(0,20);
const file=`pkg/engine-${hash}.wasm.gz`;
writeFileSync(new URL('./dist/'+file,import.meta.url),compressed);
const indexPath=new URL('./dist/asset-packs.json',import.meta.url),manifest=JSON.parse(readFileSync(indexPath));
manifest.engine={file,bytes:compressed.length};writeFileSync(indexPath,JSON.stringify(manifest));
// Discover the large engine download in the HTML head, in parallel with the
// small menu modules/index, instead of starting it after those round trips.
const htmlPath=new URL('./dist/index.html',import.meta.url);
let html=readFileSync(htmlPath,'utf8').replace(/\s*<link id="enginePreload"[^>]*>/,'');
html=html.replace('</title>',`</title>\n    <link id="enginePreload" rel="preload" href="${file}" as="fetch" type="application/gzip" crossorigin fetchpriority="high">`);
writeFileSync(htmlPath,html);
unlinkSync(path);
console.log(`Engine packaged: ${(compressed.length/1048576).toFixed(1)} MB`);
