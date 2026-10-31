// Lossless transport only. Bevy receives the original GLB bytes and logical
// asset URL; no geometry, animation samples or textures are simplified here.
export async function installAssetPacks(manifestUrl = './asset-packs.json') {
  const nativeFetch = globalThis.fetch.bind(globalThis);
  const manifestResponse = await nativeFetch(manifestUrl, {cache:'no-cache'});
  if (!manifestResponse.ok) throw Error('The asset index could not be loaded. Please reload.');
  const manifest = await manifestResponse.json();
  const base = new URL('.', new URL(manifestUrl, location.href));
  let loaded=0,decodedBytes=0;
  const failure=file=>window.dispatchEvent(new CustomEvent('asset-error',{detail:{file}}));
  const tracked=(stream,file)=>stream.pipeThrough(new TransformStream({transform(chunk,controller){decodedBytes+=chunk.byteLength;controller.enqueue(chunk);},flush(){loaded++;window.dispatchEvent(new CustomEvent('asset-progress',{detail:{loaded,decodedBytes,file}}));}}));
  globalThis.fetch = async function(input, options) {
    const request = new Request(input, options);
    const url = new URL(request.url);
    if (request.method !== 'GET' || url.origin !== base.origin || !url.pathname.startsWith(base.pathname)) return nativeFetch(request);
    const key = decodeURIComponent(url.pathname.slice(base.pathname.length));
    const entry = manifest.files?.[key];
    if (!entry) {const response=await nativeFetch(request);if(key.startsWith('assets/')){if(!response.ok){failure(key);return response;}if(response.body)return new Response(tracked(response.body,key),{status:response.status,headers:response.headers});}return response;}
    const response = await nativeFetch(new URL(entry.file, base), {
      signal:request.signal, credentials:request.credentials, mode:'same-origin', cache:request.cache,
    });
    if (!response.ok) {failure(key);return response;}
    const stream = tracked(response.body.pipeThrough(new DecompressionStream('gzip')),key);
    return new Response(stream, {status:200,headers:{'Content-Type':entry.type||'application/octet-stream','Content-Length':String(entry.bytes),'Cache-Control':'no-cache'}});
  };
  return manifest;
}
