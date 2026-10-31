export function createBootScreen(){
 const screen=document.querySelector('#boot'),title=document.querySelector('#bootText'),detail=document.querySelector('#bootDetail'),bar=document.querySelector('#bootProgress'),retry=document.querySelector('#retryBoot');
 let finished=false,failed=false;
 const phase=(name,info='')=>{if(finished||failed)return;title.textContent=name;detail.textContent=info;screen.classList.add('preparing');};
 return {
  phase,
  async download(url){
   title.textContent='Loading the engine';screen.classList.remove('preparing');
   const response=await fetch(url);if(!response.ok)throw Error('The engine could not download. Please retry.');
   const total=Number(response.headers.get('Content-Length')),reader=response.body?.getReader();
   if(!reader)return response.arrayBuffer();
   const chunks=[];let received=0;
   while(true){const {done,value}=await reader.read();if(done)break;chunks.push(value);received+=value.byteLength;
    detail.textContent=(received/1048576).toFixed(1)+' MB'+(total?' / '+(total/1048576).toFixed(1)+' MB':'');
    bar.style.width=total?Math.min(100,received/total*100)+'%':'40%';
   }
   const bytes=new Uint8Array(received);let offset=0;for(const chunk of chunks){bytes.set(chunk,offset);offset+=chunk.byteLength;}return bytes.buffer;
  },
  assets({loaded,decodedBytes}){if(finished||failed)return;phase('Preparing the Rift',`${loaded} original assets ready · ${Math.round(decodedBytes/1048576)} MB decoded`);},
  slow(){if(!finished&&!failed){detail.textContent='Still preparing the original assets. You can retry if loading has stopped.';retry.hidden=false;}},
  fail(message,file=''){failed=true;screen.hidden=false;screen.classList.remove('leaving','preparing');title.textContent=message;detail.textContent=file;retry.hidden=false;},
  async finish(){if(finished||failed)return;finished=true;retry.hidden=true;await document.fonts.ready;title.textContent='Ready to play';detail.textContent='';screen.classList.remove('preparing');bar.style.width='100%';screen.classList.add('leaving');document.body.classList.add('lobby-ready');setTimeout(()=>{screen.hidden=true;},450);}
 };
}
