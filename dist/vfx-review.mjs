// Explicit opt-in visual inspection. Never enabled on a normal training URL.
export function mountVfxReview(send,onReward,audioStatus=()=>""){
 const enabled=new URLSearchParams(location.search).has('vfx-review');
 if(!enabled)return null;
 let spell=6,layer=0,speed=1,freeze=true,route=0,fixture=0,mode="menu";
 const panel=document.createElement('aside');panel.id='vfxReview';
 panel.innerHTML='<b>VISUAL REVIEW · NO PROGRESS</b><select aria-label="Review enemy spell">'+['Jinx W','Caitlyn Q','Jayce Q','Jinx R','Lux Q','Morgana Q','Ashe R','Ezreal Q','Yasuo Q3','Briar R','Sion R'].map((name,i)=>`<option value="${i}" ${i===spell?'selected':''}>${name}</option>`).join('')+'</select><select aria-label="Review effect layers"><option value="0">Complete effect</option><option value="1">Mesh only</option><option value="2">Sprites only</option><option value="3">Trails only</option><option value="4">Animated mesh only</option><option value="5">Static mesh only</option><option value="6">Complete without bloom</option></select><select aria-label="Playback speed"><option value="1">Real time</option><option value="0.25">Quarter speed</option></select><button type="button">Replay effect</button><label><input type="checkbox" checked>Freeze in flight</label><output></output>';
 panel.style.cssText='position:fixed;z-index:150;top:72px;left:12px;max-width:260px;display:grid;gap:10px;padding:14px;background:#061724f5;border:1px solid #c8aa6e;color:#eee;font:13px Spiegel,sans-serif;pointer-events:auto';
 document.body.append(panel);
 const qa=document.createElement('div');qa.innerHTML='<button data-route="1">Baron route</button> <button data-route="2">Dragon route</button> <button data-expire>Expire timer</button> <button data-reward>Preview rank reward</button>';panel.append(qa);qa.querySelectorAll('[data-route]').forEach(b=>b.onclick=()=>{route=+b.dataset.route;speed=1;panel.querySelectorAll('select')[2].value='1';freeze=false;panel.querySelector('input').checked=false;send('start');});qa.querySelector('[data-expire]').onclick=()=>send('review_timeout');qa.querySelector('[data-reward]').onclick=()=>{if(mode==='play')send('pause');onReward?.();};
 const fixtures=document.createElement('div');fixtures.innerHTML='<button data-fixture="1">Mid boundary</button> <button data-fixture="2">Wall hop position</button> <button data-fixture="3">Oracle brush</button>';panel.append(fixtures);fixtures.querySelectorAll('button').forEach(b=>b.onclick=()=>{fixture=+b.dataset.fixture;route=0;freeze=false;speed=1;panel.querySelector('input').checked=false;send('start');});
 qa.querySelectorAll('[data-route]').forEach(b=>b.addEventListener('click',()=>{fixture=0;}));
 panel.querySelector('select').onchange=e=>{route=0;fixture=0;spell=+e.target.value;freeze=panel.querySelector('input').checked;send('start');};
 panel.querySelectorAll('select')[1].onchange=e=>{layer=+e.target.value;freeze=panel.querySelector('input').checked;send('start');};
 panel.querySelectorAll('select')[2].onchange=e=>{speed=+e.target.value;freeze=panel.querySelector('input').checked;send('start');};
 panel.querySelector('button').onclick=()=>{freeze=panel.querySelector('input').checked;send('start');};
 return {input:()=>({camera_locked:true,camera_pan:[0,0],review_layer:layer,review_spell:route||fixture?null:spell,review_route:route,review_fixture:fixture,review_speed:speed,run_mode:'practice'}),state(s){
  mode=s.mode;
  const shot=s.drill?.threats?.find(t=>t.spell===spell);
  panel.querySelector('output').textContent=shot?`Flight ${shot.age.toFixed(2)}s · ${s.mode}`:`${s.mode} · awaiting cast`;
  panel.querySelector("output").textContent+=" · Audio: "+audioStatus();
  if(fixture&&s.drill)panel.querySelector('output').textContent+=` · Position ${s.pos.map(x=>x.toFixed(2)).join(', ')} · Combat ${s.drill.remaining.toFixed(2)}s · Outside ${s.drill.outside.toFixed(2)}s`;
  if(s.mode==='play'&&shot?.age>(spell===0?0.05:0.22)&&freeze){freeze=false;send('pause');}
 }};
}
