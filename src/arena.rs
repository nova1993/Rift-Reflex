//! Combat layer owned by a dodge encounter; original movement, models and VFX remain shared.
use super::*;
pub struct Bolt {entity:Entity,pos:Vec3,dir:Vec3,life:f32,delay:f32,released:bool,speed:f32,width:f32,damage:f32,fx:usize,slot:usize,target:Option<Entity>,hits:Vec<Entity>}
pub struct Arena {
 pub hp:u32,pub max_hp:u32,pub hard:bool,pub kills:u32,pub near:u32,pub combo:u32,
 pub target:Option<Entity>,pub attack_cd:f32,pub windup:Option<(Entity,f32)>,
 pub damage:Vec<(Entity,f32)>,pub bolts:Vec<Bolt>,pub dash_hits:Vec<Entity>,pub dash_active:bool,
 pub survival_points:f32,pub marks:Vec<(Entity,f32)>,
}
impl Arena {pub fn new(hp:u32,hard:bool)->Self {let hp=arena_rules::health(hp);Self{hp,max_hp:hp,hard,kills:0,near:0,combo:0,target:None,attack_cd:0.,windup:None,damage:vec![],bolts:vec![],dash_hits:vec![],dash_active:false,survival_points:0.,marks:vec![]}}}
pub fn active(g:&Game)->bool {g.drill.as_ref().is_some_and(|d|d.arena_combat.is_some())}
pub fn stop(g:&mut Game){if let Some(a)=g.drill.as_mut().and_then(|d|d.arena_combat.as_mut()){a.target=None;a.windup=None;}}
pub fn click(g:&mut Game,point:Vec3) {
 let Some(d)=g.drill.as_mut().filter(|d|d.arena_combat.is_some())else{return;};
 let target=d.actors.iter().filter(|a|a.hp>0.&&(a.pos-point).with_y(0.).length()<1.6&&g.mobility.targets.iter().any(|t|t.entity==a.entity&&t.visible)).min_by(|a,b|(a.pos-point).length_squared().total_cmp(&(b.pos-point).length_squared())).map(|a|a.entity);
 let a=d.arena_combat.as_mut().unwrap();if a.target!=target||target.is_none(){a.windup=None;}a.target=target;
}
pub fn hit(g:&mut Game,target:Entity,damage:f32){if let Some(a)=g.drill.as_mut().and_then(|d|d.arena_combat.as_mut()){a.damage.push((target,damage));}}
pub fn clear(w:&mut World,a:&mut Arena){for b in a.bolts.drain(..){league_vfx::stop_bound(w,b.entity);despawn(w,b.entity);}}
fn bolt(w:&mut World,a:&mut Arena,pos:Vec3,dir:Vec3,fx:usize,slot:usize,speed:f32,range:f32,width:f32,damage:f32,target:Option<Entity>,delay:f32){
 let e=art::root(w,pos);w.entity_mut(e).insert(Transform::from_translation(pos).with_rotation(Quat::from_rotation_arc(Vec3::Y,dir)));
 a.bolts.push(Bolt{entity:e,pos,dir,fx,slot,speed,width,damage,life:range/speed,target,delay,released:false,hits:vec![]});
}
pub fn ezreal_shift(w:&mut World,g:&mut Game){
 let Some(d)=g.drill.as_mut()else{return;};let Some(a)=d.arena_combat.as_mut()else{return;};
 let nearest=d.actors.iter().filter(|t|t.hp>0.&&(t.pos-g.pos).with_y(0.).length()<7.5&&g.mobility.targets.iter().any(|x|x.entity==t.entity&&x.visible)).min_by(|x,y|{
   let priority=|t:&Actor|if a.marks.iter().any(|(id,_)|*id==t.entity){0.}else{(t.pos-g.pos).length_squared()+1.};priority(x).total_cmp(&priority(y))
 });
 if let Some(t)=nearest{bolt(w,a,g.pos+Vec3::Y,(t.pos-g.pos).with_y(0.).normalize_or_zero(),15,2,20.,8.,0.3,1.,Some(t.entity),0.);}
}
/// Additional offensive slots for champions whose original assets are already loaded.
pub fn cast(w:&mut World,g:&mut Game,k:usize)->bool {
 if !active(g){return false;}
 let params=match(g.player,k){
  (0,1)=>Some((0,1,3,33.,14.5,0.3,2.,8.)),(0,3)=>Some((0,3,5,17.,25.,0.65,3.,85.)),
  (3,0)=>Some((3,0,3,22.,13.,0.45,2.,8.)),(4,0)=>Some((4,0,8,14.5,13.,0.4,2.,8.)),
  (2,0)=>Some((2,0,3,16.,10.7,0.6,2.,9.)),
  (11,0)=>Some((15,0,2,20.,12.,0.6,1.5,[5.5,5.25,5.,4.75,4.5][g.rank[0].saturating_sub(1).min(4) as usize])),
  (11,1)=>Some((15,1,4,17.,12.,0.7,0.,8.)),
  (11,3)=>Some((15,3,6,20.,35.,1.6,3.,[120.,105.,90.][g.rank[3].saturating_sub(1).min(2) as usize])),_=>None,
 };
 let Some((fx,slot,clip,speed,range,width,damage,cooldown))=params else{return false;};
 if g.rank[k]==0||g.cd[k]>0.||g.cast_timer>0.||g.mobility.control.stun>0.||g.mobility.control.fear>0.||g.mobility.motion.is_some()||g.mobility.rewind.is_some(){return true;}
 let dir=(g.aim.unwrap_or(g.pos+g.dir)-g.pos).with_y(0.).normalize_or_zero();if dir.length_squared()<0.1{return true;}
 let pos=g.pos+Vec3::Y;
 let a=g.drill.as_mut().unwrap().arena_combat.as_mut().unwrap();a.windup=None;
 let windup=match(g.player,k){(0,_)=>0.6,(3,_)=>0.625,(4,_)=>0.2143,(11,3)=>1.,_=>0.25};
 bolt(w,a,pos,dir,fx,slot,speed,range,width,damage,None,windup);
 g.mobility.achievement_usage.cast(k);
 g.cd[k]=cooldown;g.cast_clip=clip;g.cast_basic=false;g.cast_timer=windup+0.18;g.cast_dir=dir;g.dir=dir;g.anim_serial+=1;
 league_vfx::emit(w,fx,slot,"cast",pos,dir,None,0.4);g.events.push(format!("cast{k}"));g.events.push(format!("arenaCast:{fx}:{slot}"));true
}
pub fn tick(w:&mut World,g:&mut Game,d:&mut Drill,dt:f32){
 let Some(mut a)=d.arena_combat.take()else{return;};
 a.attack_cd=(a.attack_cd-dt).max(0.);
 for (_,left) in &mut a.marks{*left-=dt;}a.marks.retain(|(_,left)|*left>0.);
 a.survival_points+=dt*10.*arena_rules::multiplier(a.combo,a.hard,a.max_hp);if a.survival_points>=1.{d.score+=a.survival_points.floor() as u32;a.survival_points=a.survival_points.fract();}
 let moving_dash=g.mobility.motion.is_some();
 if moving_dash&&!a.dash_active{a.dash_hits.clear();}a.dash_active=moving_dash;
 if moving_dash&&matches!(g.player,1|2|6|7|8|9|10){for actor in &d.actors{if actor.hp>0.&&!a.dash_hits.contains(&actor.entity)&&dodge_rules::swept_hit([actor.pos.x,actor.pos.z],[actor.pos.x,actor.pos.z],[d.previous.x,d.previous.z],[g.pos.x,g.pos.z],1.15){a.damage.push((actor.entity,1.));a.dash_hits.push(actor.entity);}}}
 let range=arena_rules::attack_range(g.player,g.mobility.cougar);
 if g.mobility.control.stun>0.||g.mobility.control.fear>0.||g.mobility.motion.is_some()||g.mobility.rewind.is_some(){a.windup=None;}
 else if let Some(target)=a.target {
  if let Some(actor)=d.actors.iter().find(|x|x.entity==target&&x.hp>0.){
   let delta=(actor.pos-g.pos).with_y(0.);let visible=g.mobility.targets.iter().any(|t|t.entity==target&&t.visible);
   if !visible {a.target=None;a.windup=None;}
   else if delta.length()>range {if g.path.is_empty(){if let Some(nav)=&g.nav{g.path=nav.path(g.pos,actor.pos);g.target=g.path.back().copied();}}}
   else {g.target=None;g.path.clear();
    if a.attack_cd<=0.&&g.cast_timer<=0.&&a.windup.is_none(){
     a.windup=Some((target,0.22));a.attack_cd=0.85;
     g.cast_timer=0.4;g.cast_basic=true;g.cast_clip=match g.player{4=>5,6=>2,7=>2,8=>2,9=>2,11=>3,_=>0};g.cast_dir=delta.normalize_or_zero();g.dir=g.cast_dir;g.anim_serial+=1;
    }
   }
  }else{a.target=None;a.windup=None;}
 }
 if let Some((target,left))=a.windup.take(){if left>dt{a.windup=Some((target,left-dt));}else if let Some(actor)=d.actors.iter().find(|x|x.entity==target&&x.hp>0.){
  let delta=(actor.pos-g.pos).with_y(0.);if delta.length()<=range+0.5 {
   if arena_rules::ranged(g.player,g.mobility.cougar){let fx=training::effects_player(g);bolt(w,&mut a,g.pos+Vec3::Y,delta.normalize_or_zero(),fx,4,24.,range+3.,0.25,1.,Some(target),0.);}
   else{a.damage.push((target,1.));league_vfx::emit(w,training::effects_player(g),4,"impact",actor.pos+Vec3::Y,delta.normalize_or_zero(),None,0.4);}
  }
 }}
 let mut i=0;while i<a.bolts.len(){let b=&mut a.bolts[i];b.delay-=dt;if b.delay>0.{i+=1;continue;}
  if !b.released {league_vfx::emit(w,b.fx,if b.fx==8&&b.slot==4{3}else{b.slot},if b.fx==8&&b.slot==4{"bolt"}else{"missile"},b.pos,b.dir,Some(b.entity),b.life);b.released=true;}
  let old=b.pos;b.life-=dt;
  if let Some(id)=b.target{if let Some(t)=d.actors.iter().find(|x|x.entity==id&&x.hp>0.){b.dir=(t.pos+Vec3::Y-b.pos).normalize_or_zero();}else{b.life=0.;}}
  b.pos+=b.dir*b.speed*dt;
  if let Some(mut tr)=w.get_mut::<Transform>(b.entity){tr.translation=b.pos;tr.rotation=Quat::from_rotation_arc(Vec3::Y,b.dir);}
  if b.life>0.{for t in d.actors.iter().filter(|x|x.hp>0.&&b.target.is_none_or(|id|id==x.entity)){
   if b.hits.contains(&t.entity)||!dodge_rules::swept_hit([t.pos.x,t.pos.z],[t.pos.x,t.pos.z],[old.x,old.z],[b.pos.x,b.pos.z],b.width+0.5){continue;}
   b.hits.push(t.entity);
   if b.fx==15&&b.slot==1{a.marks.retain(|(id,_)|*id!=t.entity);a.marks.push((t.entity,4.));league_vfx::emit(w,15,1,"field",t.pos+Vec3::Y,b.dir,Some(t.entity),4.);}
   else{let mut damage=b.damage;if let Some(i)=a.marks.iter().position(|(id,_)|*id==t.entity){a.marks.swap_remove(i);damage+=1.5;league_vfx::stop_phase(w,15,1,"field",t.entity);league_vfx::emit(w,15,1,"impact",t.pos+Vec3::Y,b.dir,None,0.5);}a.damage.push((t.entity,damage));}
   if b.fx==15&&b.slot==0{for cd in &mut g.cd[..4]{*cd=(*cd-1.5).max(0.);}}
   league_vfx::emit(w,b.fx,b.slot,"impact",t.pos+Vec3::Y,b.dir,None,0.5);
   if !(b.fx==15&&b.slot==3){b.life=0.;break;}
  }}
  if b.life<=0.{let b=a.bolts.swap_remove(i);league_vfx::stop_bound(w,b.entity);despawn(w,b.entity);}else{i+=1;}
 }
 for (entity,damage) in a.damage.drain(..){if let Some(actor)=d.actors.iter_mut().find(|x|x.entity==entity&&x.hp>0.){
  actor.hp=(actor.hp-damage).max(0.);actor.reveal=1.;
  if actor.hp<=0.{actor.respawn=4.;actor.path.clear();w.entity_mut(entity).insert(Visibility::Hidden);league_vfx::stop_bound(w,entity);
   if let Some(t)=g.mobility.targets.iter_mut().find(|t|t.entity==entity){t.visible=false;t.airborne=0.;}
   for threat in &mut d.threats{if threat.caster==entity&&!threat.released{threat.cancelled=true;}}
   a.kills+=1;a.hp=arena_rules::heal(a.hp,a.max_hp);d.score+=(250.*arena_rules::multiplier(a.combo,a.hard,a.max_hp)) as u32;d.last="Caster defeated · +1 health".into();g.events.push("kill".into());
   if a.target==Some(entity){a.target=None;a.windup=None;}
  }
 }}
 g.hp=a.hp as f32;g.stats.hp=a.max_hp as f32;
 d.arena_combat=Some(a);
}
pub fn state(w:&World,g:&Game,d:&Drill)->serde_json::Value {
 let Some(a)=&d.arena_combat else{return serde_json::Value::Null;};
 let camera=g.camera.and_then(|e|w.get::<Transform>(e));
 let targets=d.actors.iter().filter(|x|x.hp>0.&&g.mobility.targets.iter().any(|t|t.entity==x.entity&&t.visible)).map(|x|{
  let screen=camera.map(|c|{let p=view_rules::view_point(c.rotation,c.scale,x.pos+Vec3::Y*2.7-c.translation);if p.z>=-0.1{[-5.,-5.]}else{[p.x/(-p.z*0.4142),p.y/(-p.z*0.4142)]}}).unwrap_or([0.,0.]);
  json!({"screen":screen,"hp":x.hp,"maxHp":3.,"selected":a.target==Some(x.entity),"name":SPELLS[x.spell].name.split('·').next().unwrap_or("Caster").trim()})
 }).collect::<Vec<_>>();
 json!({"hp":a.hp,"maxHp":a.max_hp,"hard":a.hard,"kills":a.kills,"nearMisses":a.near,"combo":a.combo,"multiplier":arena_rules::multiplier(a.combo,a.hard,a.max_hp),"wave":arena_rules::wave(d.encounter_time),"targets":targets})
}
