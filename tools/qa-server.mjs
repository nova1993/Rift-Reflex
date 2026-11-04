// Release-file benchmark server. Isolated origin/saves; never uploads game records.
import http from 'node:http';
import {readFile,stat,mkdir,writeFile} from 'node:fs/promises';
import path from 'node:path';
import {fileURLToPath} from 'node:url';
const root=path.resolve(process.env.QA_ROOT||fileURLToPath(new URL('../dist/',import.meta.url)))+path.sep;
const evidence=fileURLToPath(new URL('../docs/qa/final/',import.meta.url));
await mkdir(evidence,{recursive:true});
const port=Number(process.env.QA_PORT||4176),rate=Number(process.env.QA_MBPS||0)*125000,latency=Number(process.env.QA_LATENCY||0);
const queues=[];let cursor=0,lastBudget=performance.now();
if(rate)setInterval(()=>{const now=performance.now();let budget=Math.floor(rate*Math.min(.1,(now-lastBudget)/1000));lastBudget=now;while(budget>0&&queues.length){cursor%=queues.length;const q=queues[cursor];if(q.res.destroyed){queues.splice(cursor,1);continue;}const n=Math.min(4096,budget,q.data.length-q.offset);q.res.write(q.data.subarray(q.offset,q.offset+n));q.offset+=n;budget-=n;if(q.offset===q.data.length){q.res.end();queues.splice(cursor,1);}else cursor++;}},10);
const types={'.html':'text/html; charset=utf-8','.js':'text/javascript','.mjs':'text/javascript','.css':'text/css','.json':'application/json','.wasm':'application/wasm','.jpg':'image/jpeg','.png':'image/png','.webp':'image/webp','.svg':'image/svg+xml','.mp4':'video/mp4','.webm':'video/webm','.wav':'audio/wav','.ogg':'audio/ogg','.otf':'font/otf'};
http.createServer(async(req,res)=>{
 try{
  const url=new URL(req.url,'http://localhost'),p=decodeURIComponent(url.pathname);
  if(req.method==='POST'&&p==='/__qa/report'){
   if(req.headers.origin!==`http://127.0.0.1:${port}`){res.writeHead(403).end();return;}
   let body='';for await(const b of req){body+=b;if(body.length>2e6)throw Error('Report too large');}
   const report=JSON.parse(body),name=String(report.label).replace(/[^a-z0-9_-]/gi,'').slice(0,80);
   await writeFile(path.join(evidence,name+'.json'),JSON.stringify({...report,network:{mbps:rate/125000,latencyMs:latency,simulation:'shared server byte budget; not real WAN shaping'}},null,2));res.writeHead(200).end('saved');return;
  }
  if(p==='/__qa/harness.mjs'){res.writeHead(200,{'Content-Type':'text/javascript','Cache-Control':'no-store'}).end(await readFile(new URL('./qa-harness.mjs',import.meta.url)));return;}
  const logical=p.replace(/^\/case\/[^/]+/,'')||'/';
  if(logical==='/records-config.json'){res.writeHead(503).end('QA has no global leaderboard connection');return;}
  const file=path.resolve(root,'.'+(logical==='/'?'/index.html':logical));
  if(!file.startsWith(root)){res.writeHead(403).end();return;}
  const info=await stat(file);if(!info.isFile())throw Error('missing');
  let data=await readFile(file);
  if(file.endsWith('index.html'))data=Buffer.from(data.toString().replace('<head>','<head><script type="module" src="/__qa/harness.mjs"></script>'));
  if(latency)await new Promise(r=>setTimeout(r,latency));
  res.writeHead(200,{'Content-Type':types[path.extname(file)]||'application/octet-stream','Content-Length':data.length,'Cache-Control':/\.(?:html|json|js|mjs|css)$/.test(file)?'no-cache':'public, max-age=31536000'});
  if(req.method==='HEAD')res.end();else if(rate)queues.push({res,data,offset:0});else res.end(data);
 }catch{res.writeHead(404,{'Content-Type':'text/plain','Cache-Control':'no-store'}).end('Not found');}
}).listen(port,'127.0.0.1',()=>console.log(`Release QA: http://127.0.0.1:${port}/case/baseline-a/ (${rate/125000} Mbps, ${latency} ms)`));
