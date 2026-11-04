import http from 'node:http';
import {readFile,writeFile,mkdir} from 'node:fs/promises';
import path from 'node:path';
import {fileURLToPath} from 'node:url';
const root=fileURLToPath(new URL('./',import.meta.url));
const model=fileURLToPath(new URL('../../dist/assets/models/Riven.glb.gz',import.meta.url));
await mkdir(path.join(root,'frames'),{recursive:true});
http.createServer(async(req,res)=>{
 try{
  const url=new URL(req.url,'http://localhost');
  if(req.method==='POST'&&/^\/frames\/\d{3}\.jpg$/.test(url.pathname)){
   const chunks=[];let size=0;for await(const chunk of req){size+=chunk.length;if(size>2e6)throw Error('Frame too large');chunks.push(chunk);}
   await writeFile(path.join(root,url.pathname.slice(1)),Buffer.concat(chunks));res.writeHead(200).end('saved');return;
  }
  const file=url.pathname==='/Riven.glb.gz'?model:path.resolve(root,'.'+(url.pathname==='/'?'/index.html':decodeURIComponent(url.pathname)));
  if(file!==model&&!file.startsWith(root)){res.writeHead(403).end();return;}
  const data=await readFile(file);const ext=path.extname(file);
  res.writeHead(200,{'Content-Type':{'.html':'text/html; charset=utf-8','.js':'text/javascript','.mjs':'text/javascript','.jpg':'image/jpeg'}[ext]||'application/octet-stream','Cache-Control':'no-cache'});res.end(data);
 }catch(error){res.writeHead(400).end(error.message);}
}).listen(4175,'127.0.0.1',()=>console.log('Riven renderer: http://127.0.0.1:4175/'));
