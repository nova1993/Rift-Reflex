import {readFileSync,writeFileSync,unlinkSync} from 'node:fs';
import {gzipSync} from 'node:zlib';
const path = new URL('./dist/pkg/arcane_survivors_bg.wasm', import.meta.url);
const compressed=gzipSync(readFileSync(path),{level:9});
writeFileSync(new URL('./dist/pkg/arcane_survivors_bg.wasm.gz',import.meta.url),compressed);
unlinkSync(path);
console.log(`Engine packaged: ${(compressed.length/1048576).toFixed(1)} MB`);
