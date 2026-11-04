// Content-addressed transport. A shared request has an inactivity deadline,
// not a short total deadline that repeatedly kills healthy slow downloads.
export async function installAssetPacks(manifestUrl='./asset-packs.json') {
 const nativeFetch=globalThis.fetch.bind(globalThis),base=new URL('.',new URL(manifestUrl,location.href));
 const response=await nativeFetch(manifestUrl,{cache:'no-cache'});
 if(!response.ok)throw Error('The asset index could not load. Please retry.');
 const manifest=await response.json(),pending=new Map(),bundles=new Map(),transfers=new Map();
 const sizes=new Map([...Object.values(manifest.files||{}),...Object.values(manifest.bundledFiles||{})].map(e=>[e.file,e.transferBytes||0]));
 let lastTransferEvent=0;
 const transferProgress=(force=false)=>{
  const now=performance.now();if(!force&&now-lastTransferEvent<80)return;lastTransferEvent=now;
  let received=0,total=0;for(const t of transfers.values()){received+=t.received;total+=Math.max(t.total,t.received);}
  window.dispatchEvent(new CustomEvent('asset-transfer',{detail:{received,total}}));
 };
 let loaded=0,decodedBytes=0,active=0;const queue=[];
 const slot=()=>active<8?(active++,Promise.resolve()):new Promise(resolve=>queue.push(resolve));
 const release=()=>{if(queue.length)queue.shift()();else active--;};
 const progress=(file,bytes)=>{loaded++;decodedBytes+=bytes;window.dispatchEvent(new CustomEvent('asset-progress',{detail:{loaded,decodedBytes,file}}));};
 const failure=file=>window.dispatchEvent(new CustomEvent('asset-error',{detail:{file}}));
 async function download(file){
  if(pending.has(file))return pending.get(file);
  const transfer={received:0,total:sizes.get(file.split('?')[0])||0};transfers.set(file,transfer);transferProgress(true);
  const promise=(async()=>{await slot();try{
   for(let attempt=0;attempt<2;attempt++){
    const controller=new AbortController();let timer;const heartbeat=()=>{clearTimeout(timer);timer=setTimeout(()=>controller.abort(),45000);};
    try{
     heartbeat();const r=await nativeFetch(new URL(file,base),{signal:controller.signal,cache:'force-cache'});
     if(!r.ok)throw Error(`Asset download returned ${r.status}: ${file}`);
     transfer.total=Number(r.headers.get('Content-Length'))||transfer.total;transfer.received=0;
     const reader=r.body?.getReader();if(!reader)return new Uint8Array(await r.arrayBuffer());
     const chunks=[];let size=0;
     while(true){const {value,done}=await reader.read();if(done)break;heartbeat();chunks.push(value);size+=value.length;transfer.received=size;transferProgress();}
     transfer.total=size;transferProgress(true);
     const bytes=new Uint8Array(size);let offset=0;for(const c of chunks){bytes.set(c,offset);offset+=c.length;}return bytes;
    }catch(error){if(attempt===1)throw error;}finally{clearTimeout(timer);}
   }
  }finally{release();}})();
  pending.set(file,promise);promise.finally(()=>pending.delete(file)).catch(()=>{});return promise;
 }
 const expand=async bytes=>new Uint8Array(await new Response(new Blob([bytes]).stream().pipeThrough(new DecompressionStream('gzip'))).arrayBuffer());
 function bundle(entry){
  if(!bundles.has(entry.file))bundles.set(entry.file,(async()=>{const bytes=await expand(await download(entry.file));if(bytes.length!==entry.bundleBytes)throw Error('Incomplete asset bundle');return bytes;})());
  return bundles.get(entry.file);
 }
 globalThis.fetch=async function(input,options){
  const request=new Request(input,options),url=new URL(request.url);
  if(request.method!=='GET'||url.origin!==base.origin||!url.pathname.startsWith(base.pathname))return nativeFetch(request);
  const key=decodeURIComponent(url.pathname.slice(base.pathname.length)),entry=manifest.files?.[key],packed=manifest.bundledFiles?.[key];
  if(!entry&&!packed&&!/^assets\/.+\.(png|webp|jpg|glb|wgsl|bin)$/.test(key))return nativeFetch(request);
  request.signal.throwIfAborted();
  try{
   let bytes,type;
   if(packed){
    try{const all=await bundle(packed);bytes=all.subarray(packed.offset,packed.offset+packed.bytes);}
    catch{bytes=await download(key+(manifest.versionHash?'?v='+manifest.versionHash:''));}
    type=packed.type;
   }else if(entry){
    const file=entry.file+(entry.sha256&&!entry.file.includes(entry.sha256.slice(0,16))?'?v='+entry.sha256.slice(0,16):'');
    const raw=await download(file);bytes=entry.encoding==='identity'?raw:await expand(raw);type=entry.type;
    if(bytes.length!==entry.bytes)throw Error('Incomplete asset: '+key);
   }else{bytes=await download(key+(manifest.versionHash?'?v='+manifest.versionHash:''));type=key.endsWith('.wgsl')?'text/plain':undefined;}
   request.signal.throwIfAborted();progress(key,bytes.length);
   return new Response(bytes,{headers:{'Content-Type':type||'application/octet-stream','Content-Length':String(bytes.length)}});
  }catch(error){if(!request.signal.aborted)failure(key);throw error;}
 };
 return manifest;
}
