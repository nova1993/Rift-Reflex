import * as THREE from 'three';
import {GLTFLoader} from 'three/addons/loaders/GLTFLoader.js';
const canvas=document.querySelector('#render'),status=document.querySelector('#status');
const renderer=new THREE.WebGLRenderer({canvas,antialias:true,preserveDrawingBuffer:true,alpha:false});
renderer.setSize(768,432,false);renderer.setPixelRatio(1);renderer.outputColorSpace=THREE.SRGBColorSpace;
const scene=new THREE.Scene();scene.background=new THREE.Color('#091c26');
scene.add(new THREE.HemisphereLight(0xcceaff,0x304354,2));
const light=new THREE.DirectionalLight(0xffe3bd,3);light.position.set(-3,6,4);scene.add(light);
const rim=new THREE.DirectionalLight(0x65d7e6,3);rim.position.set(3,3,-3);scene.add(rim);
const camera=new THREE.PerspectiveCamera(38,768/432,.01,100);camera.position.set(2.9,3.1,7);camera.lookAt(0,1.4,0);
const floor=new THREE.Mesh(new THREE.CylinderGeometry(1.9,1.97,.10,80),new THREE.MeshStandardMaterial({color:0x122e3c,roughness:.72,metalness:.3}));floor.position.y=-.13;scene.add(floor);
for(const [r,color] of [[1.9,0x94764b],[1.78,0x305364],[1.45,0x234758]]){const ring=new THREE.Mesh(new THREE.TorusGeometry(r,.009,8,120),new THREE.MeshBasicMaterial({color}));ring.rotation.x=Math.PI/2;ring.position.y=-.035;scene.add(ring);}
const grid=new THREE.GridHelper(2.6,8,0x31505a,0x1e3b4b);grid.position.y=-.04;scene.add(grid);
const shadowCanvas=document.createElement('canvas');shadowCanvas.width=shadowCanvas.height=128;const ctx=shadowCanvas.getContext('2d');const gradient=ctx.createRadialGradient(64,64,1,64,64,63);gradient.addColorStop(0,'rgba(0,0,0,.8)');gradient.addColorStop(1,'rgba(0,0,0,0)');ctx.fillStyle=gradient;ctx.fillRect(0,0,128,128);
const shadow=new THREE.Mesh(new THREE.PlaneGeometry(1.7,1.25),new THREE.MeshBasicMaterial({map:new THREE.CanvasTexture(shadowCanvas),transparent:true,depthWrite:false}));shadow.rotation.x=-Math.PI/2;shadow.position.y=.006;scene.add(shadow);
const glow=new THREE.Mesh(new THREE.TorusGeometry(.49,.012,6,60),new THREE.MeshBasicMaterial({color:0x80e8c4,transparent:true,opacity:.4}));glow.rotation.x=Math.PI/2;glow.position.y=.012;scene.add(glow);
const response=await fetch('./Riven.glb.gz');const data=await new Response(response.body.pipeThrough(new DecompressionStream('gzip'))).arrayBuffer();
const gltf=await new GLTFLoader().parseAsync(data,'');const model=gltf.scene;
const box=new THREE.Box3().setFromObject(model),height=box.max.y-box.min.y;model.scale.setScalar(2.35/height);
model.position.y=-box.min.y*model.scale.y;
const actor=new THREE.Group();actor.add(model);scene.add(actor);actor.rotation.y=.18;
model.traverse(n=>{if(n.isMesh){n.frustumCulled=false;n.material.side=THREE.DoubleSide;}});
const mixer=new THREE.AnimationMixer(model),clips=Object.fromEntries(gltf.animations.map(a=>[a.name,a]));
status.textContent='Original Riven: '+gltf.animations.map(a=>a.name+' '+a.duration.toFixed(2)+'s').join(' · ');
const projectiles=[];
for(let i=0;i<3;i++){
 const group=new THREE.Group(),color=i===2?0xff9b70:0x78d6ff;
 const head=new THREE.Mesh(new THREE.ConeGeometry(.075,.4,6),new THREE.MeshBasicMaterial({color:0xf3ffff}));head.rotation.x=Math.PI/2;group.add(head);
 const tail=new THREE.Mesh(new THREE.CylinderGeometry(.026,.004,1.1,8),new THREE.MeshBasicMaterial({color,transparent:true,opacity:.75}));tail.rotation.x=Math.PI/2;tail.position.z=-.55;group.add(tail);
 const aura=new THREE.Mesh(new THREE.CylinderGeometry(.09,.005,.95,8),new THREE.MeshBasicMaterial({color,transparent:true,opacity:.16,depthWrite:false,blending:THREE.AdditiveBlending}));aura.rotation.x=Math.PI/2;aura.position.z=-.5;group.add(aura);
 scene.add(group);projectiles.push(group);
}
const wisps=[];for(let i=0;i<9;i++){const p=new THREE.Mesh(new THREE.SphereGeometry(.025,7,5),new THREE.MeshBasicMaterial({color:0x85ffe2,transparent:true,depthWrite:false}));scene.add(p);wisps.push(p);}
const ease=x=>{x=THREE.MathUtils.clamp(x,0,1);return x*x*(3-2*x);};
let current='';
function frame(time){
 const t=time%6;let name='riven_idle1',local=t<.75?t:0,x=0,rotation=.18;
 if(t>=.75&&t<1.5){name='riven_spell3';local=(t-.75)/.75;x=-1.05*ease((t-.75)/.4);rotation=-.5;}
 else if(t>=1.5&&t<2.15){x=-1.05;local=t-1.5;}
 else if(t>=2.15&&t<2.9){name='riven_spell3';local=(t-2.15)/.75;x=-1.05+2.1*ease((t-2.15)/.42);rotation=.8;}
 else if(t>=2.9&&t<3.45){x=1.05;local=t-2.9;}
 else if(t>=3.45&&t<4.45){name='riven_spell1c';local=t-3.45;x=1.05-.25*ease(local);rotation=.2;}
 else if(t>=4.45&&t<5.35){name='riven_run';local=t-4.45;x=.8*(1-ease(local/.9));rotation=-.45;}
 const clip=clips[name];mixer.stopAllAction();const action=mixer.clipAction(clip);action.reset().setLoop(THREE.LoopOnce,1).play();action.clampWhenFinished=true;
 const seconds=name==='riven_idle1'||name==='riven_run'?local%clip.duration:Math.min(local,.999)*clip.duration;mixer.setTime(seconds);
 actor.position.set(x,0,0);actor.rotation.y=rotation;shadow.position.x=glow.position.x=x;
 const dashing=name==='riven_spell3';glow.material.opacity=dashing?.7:.25;glow.scale.setScalar(dashing?1.15:1);
 wisps.forEach((p,i)=>{p.visible=dashing;if(!dashing)return;const k=i/8;const direction=t<2?-1:1;p.position.set(x-direction*k*.7,.15+Math.sin(k*5+t*15)*.06,.15+Math.cos(i*2)*.12);p.material.opacity=(1-k)*.65;});
 projectiles.forEach((p,i)=>{const start=[.75,2.15,3.45][i],a=(t-start)/.95;p.visible=a>=0&&a<=1;const target=[0,-1.05,.8][i];p.position.set(target,i===2?.35:.8,-3.6+a*7.5);});
 const lift=ease((t-3.15)/.45)*(1-ease((t-4.15)/.6));camera.fov=32+6*lift;camera.position.set(2.9,2.55+.55*lift,6.2+.8*lift);camera.lookAt(0,.85+.55*lift,0);camera.updateProjectionMatrix();
 renderer.render(scene,camera);current=name;
}
let playing=true,exporting=false,start=performance.now();
function tick(now){if(playing&&!exporting){const t=(now-start)/1000;frame(t);document.querySelector('#frame').value=Math.floor((t%6)*30);}requestAnimationFrame(tick);}requestAnimationFrame(tick);
document.querySelector('#play').disabled=false;document.querySelector('#export').disabled=false;
document.querySelector('#play').onclick=e=>{playing=!playing;start=performance.now()-Number(document.querySelector('#frame').value)/30*1000;e.target.textContent=playing?'Pause':'Play';};
document.querySelector('#frame').oninput=e=>{playing=false;document.querySelector('#play').textContent='Play';frame(+e.target.value/30);status.textContent='Frame '+e.target.value+' · '+current;};
document.querySelector('#export').onclick=async()=>{playing=false;exporting=true;document.querySelector('#export').disabled=true;try{for(let i=0;i<180;i++){frame(i/30);const blob=await new Promise(r=>canvas.toBlob(r,'image/jpeg',.96));const res=await fetch('./frames/'+String(i).padStart(3,'0')+'.jpg',{method:'POST',body:blob});if(!res.ok)throw Error('Could not save frame '+i);status.textContent='Exporting '+(i+1)+' / 180';if(i%10===0)await new Promise(r=>requestAnimationFrame(r));}status.textContent='Export complete · 180 original 3D frames';}catch(e){status.textContent=e.message;}finally{exporting=false;document.querySelector('#export').disabled=false;}};
