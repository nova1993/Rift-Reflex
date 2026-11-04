// Local visual fixture uses the real production markup, CSS and state helpers.
// Run directly with Node. Never shipped in dist or connected to saved progress.
import http from 'node:http';
import {readFile} from 'node:fs/promises';
import path from 'node:path';
import {fileURLToPath} from 'node:url';
const index=await readFile(new URL('../dist/index.html',import.meta.url),'utf8');
const boot=index.slice(index.indexOf('    <div id="boot"'),index.indexOf('    <main id="menu"'));
const shell=await readFile(new URL('../dist/trainer-shell.mjs',import.meta.url),'utf8');
const objective=shell.match(/id:'objectiveAlert'.*?,hidden:''},'([^']+)'/)[1];
const styles=[...index.matchAll(/<link rel="stylesheet"[^>]+>/g)].map(m=>m[0]).join('');
const html=`<!doctype html><html lang="en"><head><meta name="viewport" content="width=device-width,initial-scale=1"><base href="http://127.0.0.1:4174/">${styles}<title>Reflex Diff local UI review</title><style>#previewControls{position:fixed;bottom:8px;right:8px;z-index:200;display:flex;gap:6px}#previewControls button{font:12px Spiegel;padding:6px 10px}#objectiveAlert{top:23%;transform:translateX(-50%) scale(1)!important}#previewBackdrop{position:fixed;inset:0;background:linear-gradient(#06131abb,#06131abb),url('assets/rift/minimap.png') center/cover}#boot{z-index:101}</style></head><body><div id="previewBackdrop"></div>${boot}<div id="objectiveAlert" class="objective-alert pit-timer" hidden>${objective}</div><div id="previewControls"><button id="previewBoot">Loader</button><button id="previewFail">Loading error</button><button id="previewReady">Ready</button><button data-pit="1">Baron</button><button data-pit="2">Dragon</button><button id="previewFive">5 seconds</button><button id="previewZero">Overtime</button></div><script type="module">
import {createBootScreen} from './boot-screen.mjs';
import {objectiveHud} from './objective-hud.mjs';
let boot=createBootScreen(),state={arena:0,challengeStage:1,phase:0,outside:0,enraged:false,runMode:'release',tier:0,remaining:20};
const show=()=>{document.querySelector('#boot').hidden=true;const n=document.querySelector('#objectiveAlert'),v=objectiveHud(state,'play');n.hidden=false;n.dataset.objective=v.key;n.classList.toggle('urgent',v.urgent);n.classList.toggle('overtime',state.enraged);n.querySelector('#objectiveClock').textContent=v.clockText;n.querySelector('#objectiveInstruction').textContent=v.instruction;};
document.querySelectorAll('[data-pit]').forEach(n=>n.onclick=()=>{state.challengeStage=+n.dataset.pit;state.remaining=20;state.enraged=false;show();});
document.querySelector('#previewFive').onclick=()=>{state.remaining=5;state.enraged=false;show();};
document.querySelector('#previewZero').onclick=()=>{state.remaining=0;state.enraged=true;show();};
document.querySelector('#previewBoot').onclick=()=>location.reload();
document.querySelector('#previewFail').onclick=()=>boot.fail('Unable to load. Please retry.');
document.querySelector('#retryBoot').onclick=()=>location.reload();
document.querySelector('#previewReady').onclick=()=>boot.finish();
boot.assets({loaded:10,decodedBytes:1024});
</script></body></html>`;
const root=fileURLToPath(new URL('../dist/',import.meta.url));
http.createServer(async(req,res)=>{
 const pathname=new URL(req.url,'http://127.0.0.1').pathname;
 if(pathname==='/'){res.writeHead(200,{'Content-Type':'text/html; charset=utf-8','Cache-Control':'no-store'});res.end(html);return;}
 const file=path.resolve(root,'.'+decodeURIComponent(pathname));
 if(!file.startsWith(root)){res.writeHead(403).end();return;}
 try{const data=await readFile(file);res.writeHead(200,{'Content-Type':{'.mjs':'text/javascript','.css':'text/css','.svg':'image/svg+xml','.png':'image/png','.webp':'image/webp','.jpg':'image/jpeg','.mp4':'video/mp4','.webm':'video/webm'}[path.extname(file)]||'application/octet-stream'});res.end(data);}catch{res.writeHead(404).end();}
}).listen(4174,'127.0.0.1',()=>console.log('UI fixture: http://127.0.0.1:4174/'));
