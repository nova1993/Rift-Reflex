use super::*;
pub struct Motion { start:Vec3,end:Vec3,time:f32,duration:f32,arc:f32,terrain_hop:bool,impact:Option<(usize,usize,&'static str)> }
// References to encounter-owned champions; training never spawns or owns targets.
pub struct ChampionTarget { pub entity:Entity,pub pos:Vec3,pub lock:f32,pub airborne:f32,pub visible:bool,pub damage:f32 }
pub struct Wall { entity:Entity,pub pos:Vec3,pub dir:Vec3,pub width:f32,life:f32 }
pub struct Tornado {entity:Entity,pos:Vec3,dir:Vec3,life:f32,hits:Vec<usize>}
pub struct Net {entity:Entity,pos:Vec3,dir:Vec3,life:f32}
pub struct Rewind {history:Vec<(f32,Vec3,f32)>,start:f32,age:f32}
struct ControlEffect {entity:Entity,remaining:f32}
#[derive(Default)]
pub struct Mobility {
    pub achievement_usage:achievement_rules::Usage,
    pub control:control_rules::Control,control_effects:Vec<ControlEffect>,
    pub fear_origin:Vec3,
    pub motion:Option<Motion>,hook:Option<Motion>,pub lift:f32,pub ghost:f32,pub cougar:bool,
    pub remaining:u32,pub window:f32,pub recast:f32,pub sylas_recast:bool,
    pub q_stacks:u32,pub q_window:f32,pub targets:Vec<ChampionTarget>,pub walls:Vec<Wall>,
    tornadoes:Vec<Tornado>,pub blocked:u32,pub uses:u32,pub start_level:u32,pub progression:bool,
    pub target_hits:u32,pub echo:Option<Entity>,
    pub rewind:Option<Rewind>,
    pub vi_charging:bool,pub vi_charge:f32,nets:Vec<Net>,cait_pending:Option<(f32,Vec3)>,ezreal_pending:Option<(f32,Vec3)>,
}
pub fn visual(g:&Game)->usize {match g.player {6=>11,7=>12,8=>if g.mobility.cougar{13}else{15},9=>14,10=>16,11=>20,_=>g.champ}}
pub fn effects_player(g:&Game)->usize{match g.player{6=>7,7=>8,8=>9,9=>10,10=>6,11=>15,_=>g.champ}}
pub fn effects_ready(w:&World,g:&Game)->bool{league_vfx::ready(w,effects_player(g)) && league_vfx::ready(w,11)}
pub fn base_speed(p:usize)->f32 {[3.25,3.4,3.4,3.25,3.35,3.35,3.4,3.3,3.35,3.4,3.45,3.25][p.min(11)]}
pub fn speed(g:&Game)->f32 {let mut s=base_speed(g.player)*100.;if g.mobility.ghost>0.{s*=1.24+0.24*(g.level.clamp(1,18)-1) as f32/17.;}if g.mobility.vi_charging{s*=0.85;}if s>490.{s=490.+(s-490.)*0.5;}if s>415.{s=415.+(s.min(490.)-415.)*0.8+(s-490.).max(0.);}s*(1.-g.mobility.control.slow_amount)/100.}
pub fn hook_pull(w:&mut World,g:&mut Game,caster:Vec3){
    if g.mobility.vi_charging{release_charge(w,g,true);}
    stop_motion(g);g.mobility.rewind=None;g.mobility.cait_pending=None;g.mobility.ezreal_pending=None;
    let end=caster+(g.pos-caster).with_y(0.).normalize_or_zero()*1.2;
    let end=g.nav.as_ref().map_or(end,|nav|nav.slide(g.pos,end));
    let duration=((end-g.pos).length()/18.).clamp(0.15,0.65);
    g.mobility.control.stun=duration+0.1;g.target=None;g.path.clear();g.velocity=Vec3::ZERO;
    g.mobility.hook=Some(Motion{start:g.pos,end,time:0.,duration,arc:0.,terrain_hop:false,impact:None});
}
pub fn preview(g:&mut Game){g.mobility.cougar=g.player==8;}
pub fn start(w:&mut World,g:&mut Game,inp:&Input){
    g.level=inp.champion_level.clamp(1,18);g.rank=training_rules::ranks(g.player,g.level);
    g.mobility.start_level=g.level;g.mobility.progression=inp.progression;g.mobility.cougar=g.player==8;
    g.stats.speed=base_speed(g.player);
    if g.player==2 {g.mobility.echo=spawn_temporal_echo(w,g.pos);}
}
pub fn clear(w:&mut World,g:&mut Game){for e in g.mobility.control_effects.drain(..){league_vfx::stop_bound(w,e.entity);despawn(w,e.entity);}g.mobility.control=default();for t in g.mobility.nets.drain(..){despawn(w,t.entity);}g.mobility.targets.clear();for t in g.mobility.walls.drain(..){despawn(w,t.entity);}for t in g.mobility.tornadoes.drain(..){despawn(w,t.entity);}if let Some(e)=g.mobility.echo.take(){despawn(w,e);}}
pub fn apply_control(w:&mut World,g:&mut Game,spell:usize,distance:f32){
    let seconds=g.mobility.control.apply(spell,1,distance);if seconds<=0.{return;}
    if g.mobility.vi_charging{release_charge(w,g,true);}
    stop_motion(g);g.mobility.cait_pending=None;g.mobility.ezreal_pending=None;g.mobility.lift=0.;g.velocity=Vec3::ZERO;g.moving=false;g.cast_timer=0.;
    let anchor=art::root(w,g.pos);let (champ,slot,phase)=match spell{4=>(12,0,"impact"),5=>(13,0,"field"),8=>(6,0,"tornadoImpact"),9=>(16,3,"targetMark"),10=>(17,3,"impact"),_=>(14,3,"impact")};
    league_vfx::emit(w,champ,slot,phase,g.pos,g.dir,Some(anchor),seconds);
    g.mobility.control_effects.push(ControlEffect{entity:anchor,remaining:seconds});
}
pub fn tick_control(w:&mut World,g:&mut Game,dt:f32){
    g.mobility.control.tick(dt);
    for effect in &mut g.mobility.control_effects {effect.remaining-=dt;if let Some(mut t)=w.get_mut::<Transform>(effect.entity){t.translation=g.pos;}}
    let mut i=0;while i<g.mobility.control_effects.len(){if g.mobility.control_effects[i].remaining<=0.{let e=g.mobility.control_effects.swap_remove(i);league_vfx::stop_bound(w,e.entity);despawn(w,e.entity);}else{i+=1;}}
}
fn direction(g:&Game)->Vec3 {(g.aim.unwrap_or(g.pos+g.dir)-g.pos).with_y(0.).normalize_or_zero()}
fn target(g:&Game,range:f32,locked:bool)->Option<usize>{let aim=g.aim?;g.mobility.targets.iter().enumerate().filter(|(_,d)|d.visible&&(!locked||d.lock<=0.)&&(d.pos-g.pos).with_y(0.).length()<=range&&(d.pos-aim).with_y(0.).length()<1.7).min_by(|(_,a),(_,b)|(a.pos-aim).length_squared().total_cmp(&(b.pos-aim).length_squared())).map(|(i,_)|i)}
fn animate(g:&mut Game,clip:usize,duration:f32,dir:Vec3){g.cast_clip=clip;g.cast_timer=duration;g.cast_basic=false;g.cast_dir=dir;g.dir=dir;g.anim_serial+=1;}
fn dash(g:&mut Game,end:Vec3,duration:f32,arc:f32,clip:usize){let end=dodge::constrain(g,end);let dir=(end-g.pos).with_y(0.).normalize_or_zero();g.mobility.motion=Some(Motion{start:g.pos,end,time:0.,duration:duration.max(0.08),arc,terrain_hop:false,impact:None});g.target=None;g.path.clear();animate(g,clip,duration,dir);g.mobility.uses+=1;}
fn stop_motion(g:&mut Game){
    if let Some(m)=g.mobility.motion.take(){
        if m.terrain_hop&&g.nav.as_ref().is_some_and(|n|!n.line_clear(g.pos,g.pos)){
            g.pos=if g.pos.distance_squared(m.start)<=g.pos.distance_squared(m.end){m.start}else{m.end};
        }
    }
    g.mobility.lift=0.;
}
fn cd(g:&Game,slot:usize,values:&[f32])->f32{values[(g.rank[slot].saturating_sub(1) as usize).min(values.len()-1)]}
fn note(g:&mut Game,s:&str){g.message=s.into();}
pub fn release_charge(w:&mut World,g:&mut Game,cancel:bool){
    if !g.mobility.vi_charging{return;}g.mobility.vi_charging=false;
    if let Some(h)=g.hero.as_ref().map(|h|h.root){league_vfx::stop_phase(w,1,0,"charge",h);}
    g.cast_timer=0.;
    if cancel{g.cd[0]=3.;note(g,"Vault Breaker cancelled");return;}
    let dir=direction(g);let distance=training_rules::vi_dash_range(g.mobility.vi_charge);
    g.cd[0]=cd(g,0,&[12.,10.5,9.,7.5,6.]);dash(g,g.pos+dir*distance,distance/15.,0.,3);
    if let Some(h)=g.hero.as_ref().map(|h|h.root){league_vfx::emit(w,1,0,"missile",g.pos,dir,Some(h),distance/15.);}
    g.events.push("mobility".into());note(g,"Vault Breaker released");
}
pub fn cast(w:&mut World,a:&Art,g:&mut Game,k:usize){
    if g.mobility.control.blocks(g.player,k){note(g,if g.mobility.control.stun>0.{"Stunned — wait for the timer"}else if g.mobility.control.fear>0.{"Feared — wait for the timer"}else{"Rooted — movement abilities are locked"});return;}
    if g.player==1&&k==0&&g.mobility.vi_charging{release_charge(w,g,false);return;}
    if g.mobility.vi_charging&&k==5&&g.cd[5]<=0.{release_charge(w,g,true);}
    if g.mobility.rewind.is_some(){return;}
    if k==5 {if g.cd[5]<=0.{stop_motion(g);g.mobility.lift=0.;}dodge::flash(w,a,g);return;}
    if k==4 {if g.cd[4]<=0.{g.mobility.achievement_usage.cast(4);g.cd[4]=240.;g.mobility.ghost=10.;if let Some(h)=g.hero.as_ref().map(|h|h.root){league_vfx::emit(w,11,1,"field",g.pos,g.dir,Some(h),10.);league_vfx::emit(w,11,1,"trail",g.pos+Vec3::Y*0.65,g.dir,Some(h),10.);}g.events.push("cast4".into());note(g,"Ghost · 10 seconds");}return;}
    if k>3||g.rank[k]==0 {note(g,"Ability is not learned at this champion level");return;}
    let recast=(g.player==6&&k==0||g.player==7&&k==3)&&g.mobility.remaining>0&&g.mobility.window>0.;
    let sylas=g.player==9&&k==2&&g.mobility.sylas_recast&&g.mobility.window>0.;
    let ekko=g.player==2&&k==2&&g.mobility.remaining>0&&g.mobility.window>0.;
    if g.cd[k]>0.&&!recast&&!sylas&&!ekko{return;}if g.mobility.recast>0.&&(recast||sylas||ekko){return;}
    let dir=if g.player==10&&k==1{windwall_rules::normal(g.pos,g.aim,g.dir)}else{direction(g)};if dir.length_squared()<0.1{return;}
    if g.mobility.motion.is_some()&&!(g.player==10&&k==0){return;}
    let empowered_q=g.player==10&&k==0&&g.mobility.q_stacks==2;
    match (g.player,k){
        (1,0)=>{g.mobility.achievement_usage.cast(0);g.mobility.vi_charging=true;g.mobility.vi_charge=0.;animate(g,7,0.25,dir);if let Some(h)=g.hero.as_ref().map(|h|h.root){league_vfx::emit(w,1,0,"charge",g.pos,dir,Some(h),6.);}note(g,"Hold Q to charge · release Q to dash");return;},
        (3,2)=>{g.cd[2]=cd(g,2,&[16.,14.,12.,10.,8.]);g.mobility.cait_pending=Some((0.15,dir));g.target=None;g.path.clear();animate(g,5,0.41,dir);},
        (6,0)=>{if !recast{g.cd[0]=13.;g.mobility.remaining=3;}let n=3-g.mobility.remaining;g.mobility.remaining-=1;g.mobility.window=4.;g.mobility.recast=0.35;let end=g.pos+dir*2.25;let hop=if n==2{g.nav.as_ref().and_then(|nav|nav.small_obstacle_hop(g.pos,end))}else{None};dash(g,hop.unwrap_or(end),0.25,if n==2{0.8}else{0.},2+n as usize);if hop.is_some(){if let Some(m)=g.mobility.motion.as_mut(){m.terrain_hop=true;}}},
        (6,2)=>{g.cd[2]=cd(g,2,&[10.,9.,8.,7.,6.]);dash(g,g.pos+dir*2.5,0.25,0.,5);},
        (7,3)=>{if !recast{g.cd[3]=cd(g,3,&[140.,120.,100.]);g.mobility.remaining=3;g.mobility.window=15.;}g.mobility.remaining-=1;g.mobility.recast=1.;dash(g,g.pos+dir*5.,5./12.,0.,2);},
        (8,1)=>{if !g.mobility.cougar{note(g,"Press R to enter cougar form before Pounce");return;}g.cd[1]=6.;dash(g,g.pos+dir*3.5,0.4,0.55,3);},
        (8,3)=>{g.cd[3]=3.;g.mobility.cougar=!g.mobility.cougar;g.model_ready=false;g.cast_timer=0.;},
        (9,1)=>{let Some(i)=target(g,4.,false)else{note(g,"Kingslayer needs an enemy champion within range");return;};g.cd[1]=cd(g,1,&[12.,10.5,9.,7.5,6.]);dash(g,g.mobility.targets[i].pos,0.25,0.,2);},
        (9,2)=>{if sylas{let hit=g.mobility.targets.iter().enumerate().filter(|(_,t)|{let d=(t.pos-g.pos).with_y(0.);t.visible&&d.dot(dir)>0.&&d.dot(dir)<8.5&&(d-dir*d.dot(dir)).length()<0.65}).min_by(|(_,a),(_,b)|(a.pos-g.pos).length_squared().total_cmp(&(b.pos-g.pos).length_squared())).map(|(i,_)|i);g.mobility.sylas_recast=false;if let Some(i)=hit{dash(g,g.mobility.targets[i].pos,0.4,0.,5);}else{animate(g,4,0.3,dir);note(g,"Abduct missed — aim the chain at an enemy champion");}}else{g.cd[2]=cd(g,2,&[13.,12.,11.,10.,9.]);g.mobility.sylas_recast=true;g.mobility.window=3.5;g.mobility.recast=0.4;dash(g,g.pos+dir*4.,0.3,0.,7);}},
        (2,2)=>{if ekko{let Some(i)=target(g,4.25,false)else{note(g,"Phase Dive blink needs an enemy champion");return;};let old=g.pos;g.pos=dodge::constrain(g,g.mobility.targets[i].pos);if let Some(d)=&mut g.drill{d.previous=g.pos;}g.mobility.remaining=0;league_vfx::emit(w,2,2,"missile",old,dir,None,0.2);animate(g,5,0.25,dir);}else{g.cd[2]=cd(g,2,&[9.,8.5,8.,7.5,7.]);g.mobility.remaining=1;g.mobility.window=3.;g.mobility.recast=0.35;dash(g,g.pos+dir*3.5,0.3,0.,5);}},
        (2,3)=>{if g.time<4.{note(g,"Chronobreak needs four seconds of position history");return;}g.cd[3]=cd(g,3,&[110.,80.,50.]);g.invul=0.65;g.target=None;g.path.clear();stop_motion(g);g.mobility.rewind=Some(Rewind{history:g.history.clone(),start:g.time,age:0.});animate(g,6,0.65,dir);if let Some(h)=g.hero.as_ref().map(|h|h.root){league_vfx::emit(w,2,3,"rewind",g.pos+Vec3::Y*0.8,dir,Some(h),0.5);}},
        (11,2)=>{g.cd[2]=cd(g,2,&[26.,23.,20.,17.,14.]);let distance=(g.aim.unwrap_or(g.pos+dir*4.75)-g.pos).with_y(0.).length().min(4.75);g.mobility.ezreal_pending=Some((0.25,dodge::constrain(g,g.pos+dir*distance)));g.target=None;g.path.clear();animate(g,5,0.45,dir);league_vfx::emit(w,15,2,"cast",g.pos,dir,None,0.3);},
        (10,2)=>{let Some(i)=target(g,4.75,true)else{note(g,"E needs a fresh enemy champion in range");return;};let d=(g.mobility.targets[i].pos-g.pos).with_y(0.).normalize_or_zero();g.cd[2]=cd(g,2,&[0.5,0.4,0.3,0.2,0.1]);g.mobility.targets[i].lock=cd(g,2,&[10.,9.,8.,7.,6.]);dash(g,g.pos+d*4.75,4.75/7.5,0.,10);},
        (10,1)=>{g.cd[1]=cd(g,1,&[25.,23.,21.,19.,17.]);let width=cd(g,1,&[3.2,3.9,4.6,5.3,6.]);let p=g.pos+dir*1.4;let e=art::root(w,p);w.entity_mut(e).insert(Transform::from_translation(p).with_rotation(Quat::from_rotation_arc(Vec3::Y,dir)));let phase=match g.rank[1]{2=>"rank2",3=>"rank3",4=>"rank4",5=>"rank5",_=>"field"};league_vfx::emit(w,6,1,phase,p,dir,Some(e),4.);g.mobility.walls.push(Wall{entity:e,pos:p,dir,width,life:4.});animate(g,8,0.25,dir);},
        (10,0)=>{g.cd[0]=4.;let empowered=g.mobility.q_stacks==2;let spinning=g.mobility.motion.is_some();let mut hit=false;for t in &mut g.mobility.targets {let d=(t.pos-g.pos).with_y(0.);if t.visible && if spinning{d.length()<2.4}else{d.dot(dir)>0.&&d.dot(dir)<4.5&&(d-dir*d.dot(dir)).length()<0.6}{hit=true;t.damage+=1.5;g.mobility.target_hits+=1;if empowered{t.airborne=1.;}}}if empowered{g.mobility.q_stacks=0;g.mobility.q_window=0.;if !spinning{let e=art::root(w,g.pos);w.entity_mut(e).insert(Transform::from_translation(g.pos).with_rotation(Quat::from_rotation_arc(Vec3::Y,dir)));league_vfx::emit(w,6,0,"missile",g.pos,dir,Some(e),11./12.);g.mobility.tornadoes.push(Tornado{entity:e,pos:g.pos,dir,life:11./12.,hits:vec![]});}}else if hit{g.mobility.q_stacks+=1;g.mobility.q_window=6.;}animate(g,if spinning{6}else if empowered{7}else{3+(g.mobility.q_stacks%2)as usize},0.25,dir);g.mobility.uses+=1;},
        _=>{note(g,"This slot is not a dodge ability in this drill");return;}
    }
    g.mobility.achievement_usage.cast(k);
    if let Some(h)=g.hero.as_ref().map(|h|h.root){
        let fx=effects_player(g);let p=g.pos;let dir=direction(g);
        let phases:Vec<(&str,bool,f32)>=match(g.player,k){
            (3,2)=>vec![("cast",false,0.4)],
            (6,0)=>vec![(match g.mobility.remaining{2=>"cast",1=>"cast2",_=>"cast3"},true,0.65)],
            (6,2)=>vec![("cast",true,0.35),("field",true,1.5)],
            (7,3)=>vec![("cast",false,0.45),("dash",true,0.45)],
            (8,1)=>vec![("cast",false,0.4),("dash",true,0.4)],
            (9,2)=>if sylas{vec![("recast",true,0.4),("missile",true,0.4),("pull",true,0.4)]}else{vec![("cast",true,0.4)]},
            (9,1)=>vec![("dash",true,0.3)],
            (2,2)=>if ekko{vec![("impact",true,0.4)]}else{vec![("cast",true,0.35),("missile",true,0.35)]},
            (10,0)=>if empowered_q{vec![]}else{vec![(if g.mobility.q_stacks==2{"second"}else{"cast"},true,0.35)]},
        (10,2)=>vec![("cast",true,0.65)],_=>vec![]
        };
        for(phase,follow,duration)in phases{league_vfx::emit(w,fx,k,phase,p,dir,if follow{Some(h)}else{None},duration);}
        if let Some(m)=g.mobility.motion.as_mut(){m.impact=match(g.player,k){
            (6,0)=>Some((7,0,match g.mobility.remaining{2=>"impact",1=>"impact2",_=>"impact3"})),
            (8,1)=>Some((9,1,"impact")),(9,1)=>Some((10,1,"impact")),(9,2)if sylas=>Some((10,2,"impact")),_=>None};}
    }
    g.events.push("mobility".into());
}
pub fn tick(w:&mut World,g:&mut Game,dt:f32){
    if let Some((left,end))=g.mobility.ezreal_pending.take(){if left>dt{g.mobility.ezreal_pending=Some((left-dt,end));}else{
        g.pos=end;g.velocity=Vec3::ZERO;g.mobility.uses+=1;if let Some(d)=g.drill.as_mut(){d.previous=end;}
        league_vfx::emit(w,15,2,"arrival",end,g.dir,None,0.45);dodge::arena::ezreal_shift(w,g);
    }}
    let damage:Vec<_>=g.mobility.targets.iter_mut().filter_map(|t|{let d=t.damage;t.damage=0.;if d>0.{Some((t.entity,d))}else{None}}).collect();for (e,d) in damage{dodge::arena::hit(g,e,d);}
    if let Some(mut rewind)=g.mobility.rewind.take(){
        rewind.age=(rewind.age+dt).min(0.5);
        let before=g.pos;
        g.pos=rewind_rules::sample(&rewind.history,rewind.start-4.*rewind.age/0.5).unwrap_or(g.pos);
        g.velocity=(g.pos-before).with_y(0.)/dt.max(0.0001);g.invul=g.invul.max(0.1);g.target=None;g.path.clear();
        if let Some(d)=&mut g.drill{d.previous=g.pos;}
        if rewind.age<0.5 {g.mobility.rewind=Some(rewind);}else{league_vfx::emit(w,2,3,"field",g.pos,g.dir,None,0.7);league_vfx::emit(w,2,3,"impact",g.pos,g.dir,None,0.5);g.velocity=Vec3::ZERO;}
    }
    if g.mobility.control.immobile(){stop_motion(g);g.mobility.cait_pending=None;g.mobility.ezreal_pending=None;}
    if let Some((left,dir))=g.mobility.cait_pending.take(){if left>dt{g.mobility.cait_pending=Some((left-dt,dir));}else{let pos=g.pos+Vec3::Y;let e=art::root(w,pos);w.entity_mut(e).insert(Transform::from_translation(pos).with_rotation(Quat::from_rotation_arc(Vec3::Y,dir)));league_vfx::emit(w,3,2,"missile",pos,dir,Some(e),0.5);g.mobility.nets.push(Net{entity:e,pos,dir,life:8./16.});let serial=g.anim_serial;dash(g,g.pos-dir*3.9,0.26,0.,5);g.anim_serial=serial;g.cast_dir=dir;}}
    if g.mobility.vi_charging{g.mobility.vi_charge+=dt;g.cast_timer=0.17;g.cast_dir=direction(g);let clip=if g.mobility.vi_charge<0.25{7}else if g.moving{9}else{8};if g.cast_clip!=clip{g.cast_clip=clip;g.anim_serial+=1;}if g.mobility.vi_charge>=6.{release_charge(w,g,true);}}
    for n in &mut g.mobility.nets{n.life-=dt;n.pos+=n.dir*16.*dt;if let Some(mut t)=w.get_mut::<Transform>(n.entity){t.translation=n.pos;}}
    let mut i=0;while i<g.mobility.nets.len(){if g.mobility.nets[i].life<=0.{let n=g.mobility.nets.swap_remove(i);league_vfx::stop_bound(w,n.entity);despawn(w,n.entity);}else{i+=1;}}
    g.mobility.ghost=(g.mobility.ghost-dt).max(0.);g.mobility.window=(g.mobility.window-dt).max(0.);g.mobility.recast=(g.mobility.recast-dt).max(0.);g.mobility.q_window=(g.mobility.q_window-dt).max(0.);
    if g.mobility.window<=0.{g.mobility.remaining=0;g.mobility.sylas_recast=false;}if g.mobility.q_window<=0.{g.mobility.q_stacks=0;}
    if g.mobility.progression{g.level=(g.mobility.start_level+training_rules::stage(g.time)-1).min(18);g.rank=training_rules::ranks(g.player,g.level);}
    g.stats.speed=speed(g);g.mobility.lift=0.;
    if let Some(mut m)=g.mobility.hook.take(){m.time+=dt;let t=(m.time/m.duration).min(1.);g.pos=m.start.lerp(m.end,t);if t<1.{g.mobility.hook=Some(m);}}
    if let Some(mut m)=g.mobility.motion.take(){m.time+=dt;let t=(m.time/m.duration).min(1.);let next=m.start.lerp(m.end,t);let before=g.pos;g.pos=if m.terrain_hop{next}else if let Some(n)=&g.nav{n.slide(g.pos,next)}else{next};g.mobility.lift=(PI*t).sin()*m.arc;g.velocity=(g.pos-before).with_y(0.)/dt.max(0.0001);g.moving=true;if t<1.{g.mobility.motion=Some(m);}else if let Some((c,k,phase))=m.impact{league_vfx::emit(w,c,k,phase,g.pos,g.dir,None,0.6);}}
    for d in &mut g.mobility.targets{d.lock=(d.lock-dt).max(0.);d.airborne=(d.airborne-dt).max(0.);}
    for t in &mut g.mobility.walls {t.life-=dt;}let mut i=0;while i<g.mobility.walls.len(){if g.mobility.walls[i].life<=0.{let t=g.mobility.walls.swap_remove(i);despawn(w,t.entity);}else{i+=1;}}
    for t in &mut g.mobility.tornadoes{t.life-=dt;let old=t.pos;t.pos+=t.dir*12.*dt;if let Some(mut tr)=w.get_mut::<Transform>(t.entity){tr.translation=t.pos;}for (i,d) in g.mobility.targets.iter_mut().enumerate(){if d.visible&&!t.hits.contains(&i)&&dodge_rules::swept_hit([d.pos.x,d.pos.z],[d.pos.x,d.pos.z],[old.x,old.z],[t.pos.x,t.pos.z],0.8){d.damage+=1.5;d.airborne=1.;league_vfx::emit(w,6,0,"tornadoImpact",d.pos, t.dir,None,0.4);t.hits.push(i);g.mobility.target_hits+=1;}}}let mut i=0;while i<g.mobility.tornadoes.len(){if g.mobility.tornadoes[i].life<=0.{let t=g.mobility.tornadoes.swap_remove(i);despawn(w,t.entity);}else{i+=1;}}
    if let Some(e)=g.mobility.echo{
        let p=rewind_rules::sample(&g.history,g.time-4.).unwrap_or(g.pos);
        let visible=g.time>=4.&&g.cd[3]<=0.&&g.mobility.rewind.is_none()&&(p-g.pos).with_y(0.).length()>0.65;let mut moving=false;
        if let Some(mut tr)=w.get_mut::<Transform>(e){let d=(p-tr.translation).with_y(0.);moving=d.length_squared()>0.0001;if moving{tr.rotation=Quat::from_rotation_y((-d.x).atan2(-d.z));}tr.translation=p;}
        if let Some(mut echo)=w.get_mut::<TemporalEcho>(e){echo.moving=moving;}
        w.entity_mut(e).insert(if visible{Visibility::Inherited}else{Visibility::Hidden});
    }
}
pub fn blocked(g:&mut Game,from:Vec3,to:Vec3,radius:f32)->bool {if g.mobility.walls.iter().any(|b|training_rules::wall_hit([from.x,from.z],[to.x,to.z],[b.pos.x,b.pos.z],[b.dir.x,b.dir.z],b.width/2.,radius+0.5)){g.mobility.blocked+=1;true}else{false}}
pub fn state(g:&Game)->serde_json::Value{json!({"control":{"blockedSlots":(0..6).map(|k|g.mobility.control.blocks(g.player,k)).collect::<Vec<_>>(),"label":g.mobility.control.label(),"remaining":g.mobility.control.remaining(),"stunned":g.mobility.control.stun>0.,"feared":g.mobility.control.fear>0.},"viCharging":g.mobility.vi_charging,"viCharge":g.mobility.vi_charge,"viChargeFraction":training_rules::vi_charge_fraction(g.mobility.vi_charge),"player":g.player,"stage":training_rules::stage(g.time),"remaining":g.mobility.remaining,"window":g.mobility.window,"recast":g.mobility.recast,"sylasRecast":g.mobility.sylas_recast,"cougar":g.mobility.cougar,"ghost":g.mobility.ghost,"qStacks":g.mobility.q_stacks,"qWindow":g.mobility.q_window,"blocked":g.mobility.blocked,"uses":g.mobility.uses,"targetHits":g.mobility.target_hits,"targetLocks":g.mobility.targets.iter().map(|d|d.lock).collect::<Vec<_>>()})}
