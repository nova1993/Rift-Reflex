// Explicit opt-in visual inspection. Never enabled on a normal training URL.
export function mountVfxReview(send){
 const enabled=new URLSearchParams(location.search).has('vfx-review');
 if(!enabled)return null;
 let spell=6,layer=0,speed=1,freeze=true;
 const panel=document.createElement('aside');panel.id='vfxReview';
 panel.innerHTML='<b>VISUAL REVIEW · NO PROGRESS</b><select aria-label="Review enemy spell">'+['Jinx W','Caitlyn Q','Jayce Q','Jinx R','Lux Q','Morgana Q','Ashe R'].map((name,i)=>`<option value="${i}" ${i===spell?'selected':''}>${name}</option>`).join('')+'</select><select aria-label="Review effect layers"><option value="0">Complete effect</option><option value="1">Mesh only</option><option value="2">Sprites only</option><option value="3">Trails only</option><option value="4">Animated mesh only</option><option value="5">Static mesh only</option><option value="6">Complete without bloom</option></select><select aria-label="Playback speed"><option value="1">Real time</option><option value="0.25">Quarter speed</option></select><button type="button">Replay effect</button><label><input type="checkbox" checked>Freeze in flight</label><output></output>';
 panel.style.cssText='position:fixed;z-index:150;top:72px;left:12px;max-width:260px;display:grid;gap:10px;padding:14px;background:#061724f5;border:1px solid #c8aa6e;color:#eee;font:13px Spiegel,sans-serif;pointer-events:auto';
 document.body.append(panel);
 panel.querySelector('select').onchange=e=>{spell=+e.target.value;freeze=panel.querySelector('input').checked;send('start');};
 panel.querySelectorAll('select')[1].onchange=e=>{layer=+e.target.value;freeze=panel.querySelector('input').checked;send('start');};
 panel.querySelectorAll('select')[2].onchange=e=>{speed=+e.target.value;freeze=panel.querySelector('input').checked;send('start');};
 panel.querySelector('button').onclick=()=>{freeze=panel.querySelector('input').checked;send('start');};
 return {input:()=>({camera_locked:true,camera_pan:[0,0],review_layer:layer,review_spell:spell,review_speed:speed,run_mode:'practice'}),state(s){
  const shot=s.drill?.threats?.find(t=>t.spell===spell);
  panel.querySelector('output').textContent=shot?`Flight ${shot.age.toFixed(2)}s · ${s.mode}`:`${s.mode} · awaiting cast`;
  if(s.mode==='play'&&shot?.age>(spell===0?0.05:0.22)&&freeze){freeze=false;send('pause');}
 }};
}
