use super::*;
pub struct Motion { start:Vec3,end:Vec3,time:f32,duration:f32,arc:f32 }
pub struct Dummy { pub entity:Entity,pub pos:Vec3,pub lock:f32,pub airborne:f32 }
pub struct Wall { entity:Entity,pub pos:Vec3,pub dir:Vec3,pub width:f32,life:f32 }
pub struct Tornado {entity:Entity,pos:Vec3,dir:Vec3,life:f32,hits:Vec<usize>}
#[derive(Default)]
pub struct Mobility {
    pub motion:Option<Motion>,pub lift:f32,pub ghost:f32,pub cougar:bool,
    pub remaining:u32,pub window:f32,pub recast:f32,pub sylas_recast:bool,
    pub q_stacks:u32,pub q_window:f32,pub dummies:Vec<Dummy>,pub walls:Vec<Wall>,
    tornadoes:Vec<Tornado>,pub blocked:u32,pub uses:u32,pub start_level:u32,pub progression:bool,
    pub dummy_hits:u32,pub echo:Option<Entity>,
}
pub fn visual(g:&Game)->usize {match g.player {6=>11,7=>12,8=>if g.mobility.cougar{13}else{15},9=>14,10=>16,_=>g.champ}}
pub fn base_speed(p:usize)->f32 {[3.25,3.4,3.4,3.25,3.35,3.35,3.4,3.3,3.35,3.4,3.45][p.min(10)]}
pub fn speed(g:&Game)->f32 {let mut s=base_speed(g.player)*100.;if g.mobility.ghost>0.{s*=1.24+0.24*(g.level.clamp(1,18)-1) as f32/17.;}if s>490.{s=490.+(s-490.)*0.5;}if s>415.{s=415.+(s.min(490.)-415.)*0.8+(s-490.).max(0.);}s/100.}
pub fn preview(g:&mut Game){g.mobility.cougar=g.player==8;}
pub fn start(w:&mut World,g:&mut Game,inp:&Input){
    g.level=inp.champion_level.clamp(1,18);g.rank=training_rules::ranks(g.player,g.level);
    g.mobility.start_level=g.level;g.mobility.progression=inp.progression;g.mobility.cougar=g.player==8;
    g.stats.speed=base_speed(g.player);
    if [2,9,10].contains(&g.player) {
        for i in 0..8 {let angle=i as f32*PI/4.;let r=if i%2==0{3.2}else{6.};let mut p=dodge::center(g)+Vec3::new(angle.cos(),0.,angle.sin())*r;
            if let Some(n)=&g.nav{n.snap(&mut p);} let e=art::root(w,p);
            if let Some(m)=w.get_resource::<ModelBank>().and_then(|b|b.loaded[9].clone()){attach_model(w,e,m,0.012);}
            w.entity_mut(e).insert(dodge::Caster{clip:1,idle:1,casting:false});
            g.mobility.dummies.push(Dummy{entity:e,pos:p,lock:0.,airborne:0.});
        }
    }
    if g.player==2 {let e=ring(w,g.pos,0.5,Color::srgba(0.2,1.,0.9,0.45));g.mobility.echo=Some(e);}
}
pub fn clear(w:&mut World,g:&mut Game){for t in g.mobility.dummies.drain(..){despawn(w,t.entity);}for t in g.mobility.walls.drain(..){despawn(w,t.entity);}for t in g.mobility.tornadoes.drain(..){despawn(w,t.entity);}if let Some(e)=g.mobility.echo.take(){despawn(w,e);}}
fn ring(w:&mut World,p:Vec3,r:f32,c:Color)->Entity {let mesh=w.resource_mut::<Assets<Mesh>>().add(Annulus::new((r-0.06).max(0.01),r));let mat=w.resource_mut::<Assets<StandardMaterial>>().add(StandardMaterial{base_color:c,unlit:true,alpha_mode:AlphaMode::Blend,cull_mode:None,..default()});w.spawn((Mesh3d(mesh),MeshMaterial3d(mat),Transform::from_translation(p+Vec3::Y*0.1).with_rotation(Quat::from_rotation_x(-PI/2.)),Visibility::default())).id()}
fn direction(g:&Game)->Vec3 {(g.aim.unwrap_or(g.pos+g.dir)-g.pos).with_y(0.).normalize_or_zero()}
fn target(g:&Game,range:f32,locked:bool)->Option<usize>{let aim=g.aim?;g.mobility.dummies.iter().enumerate().filter(|(_,d)|(!locked||d.lock<=0.)&&(d.pos-g.pos).with_y(0.).length()<=range&&(d.pos-aim).with_y(0.).length()<1.7).min_by(|(_,a),(_,b)|(a.pos-aim).length_squared().total_cmp(&(b.pos-aim).length_squared())).map(|(i,_)|i)}
fn animate(g:&mut Game,clip:usize,duration:f32,dir:Vec3){g.cast_clip=clip;g.cast_timer=duration;g.cast_basic=false;g.cast_dir=dir;g.dir=dir;g.anim_serial+=1;}
fn dash(g:&mut Game,end:Vec3,duration:f32,arc:f32,clip:usize){let end=dodge::constrain(g,end);let dir=(end-g.pos).with_y(0.).normalize_or_zero();g.mobility.motion=Some(Motion{start:g.pos,end,time:0.,duration:duration.max(0.08),arc});g.target=None;g.path.clear();animate(g,clip,duration,dir);g.mobility.uses+=1;}
fn cd(g:&Game,slot:usize,values:&[f32])->f32{values[(g.rank[slot].saturating_sub(1) as usize).min(values.len()-1)]}
fn note(g:&mut Game,s:&str){g.message=s.into();}
pub fn cast(w:&mut World,a:&Art,g:&mut Game,k:usize){
    if k==5 {if g.cd[5]<=0.{g.mobility.motion=None;g.mobility.lift=0.;}dodge::flash(w,a,g);return;}
    if k==4 {if g.cd[4]<=0.{g.cd[4]=240.;g.mobility.ghost=10.;g.events.push("cast4".into());note(g,"Ghost · 10 seconds");}return;}
    if k>3||g.rank[k]==0 {note(g,"Ability is not learned at this champion level");return;}
    let recast=(g.player==6&&k==0||g.player==7&&k==3)&&g.mobility.remaining>0&&g.mobility.window>0.;
    let sylas=g.player==9&&k==2&&g.mobility.sylas_recast&&g.mobility.window>0.;
    let ekko=g.player==2&&k==2&&g.mobility.remaining>0&&g.mobility.window>0.;
    if g.cd[k]>0.&&!recast&&!sylas&&!ekko{return;}if g.mobility.recast>0.&&(recast||sylas||ekko){return;}
    let dir=direction(g);if dir.length_squared()<0.1{return;}
    if g.mobility.motion.is_some()&&!(g.player==10&&k==0){return;}
    match (g.player,k){
        (6,0)=>{if !recast{g.cd[0]=13.;g.mobility.remaining=3;}let n=3-g.mobility.remaining;g.mobility.remaining-=1;g.mobility.window=4.;g.mobility.recast=0.35;dash(g,g.pos+dir*2.25,0.25,if n==2{0.35}else{0.},2+n as usize);},
        (6,2)=>{g.cd[2]=cd(g,2,&[10.,9.,8.,7.,6.]);dash(g,g.pos+dir*2.5,0.25,0.,5);},
        (7,3)=>{if !recast{g.cd[3]=cd(g,3,&[140.,120.,100.]);g.mobility.remaining=3;g.mobility.window=15.;}g.mobility.remaining-=1;g.mobility.recast=1.;dash(g,g.pos+dir*5.,5./12.,0.,2);},
        (8,1)=>{if !g.mobility.cougar{note(g,"Press R to enter cougar form before Pounce");return;}g.cd[1]=6.;dash(g,g.pos+dir*3.5,0.4,0.55,3);},
        (8,3)=>{g.cd[3]=3.;g.mobility.cougar=!g.mobility.cougar;g.model_ready=false;g.cast_timer=0.;},
        (9,1)=>{let Some(i)=target(g,4.,false)else{note(g,"Kingslayer needs a target minion within range");return;};g.cd[1]=cd(g,1,&[12.,10.5,9.,7.5,6.]);dash(g,g.mobility.dummies[i].pos,0.25,0.,2);},
        (9,2)=>{if sylas{let hit=g.mobility.dummies.iter().enumerate().filter(|(_,t)|{let d=(t.pos-g.pos).with_y(0.);d.dot(dir)>0.&&d.dot(dir)<8.5&&(d-dir*d.dot(dir)).length()<0.65}).min_by(|(_,a),(_,b)|(a.pos-g.pos).length_squared().total_cmp(&(b.pos-g.pos).length_squared())).map(|(i,_)|i);g.mobility.sylas_recast=false;if let Some(i)=hit{dash(g,g.mobility.dummies[i].pos,0.4,0.,5);}else{animate(g,4,0.3,dir);note(g,"Abduct missed — aim the chain at a minion");}}else{g.cd[2]=cd(g,2,&[13.,12.,11.,10.,9.]);g.mobility.sylas_recast=true;g.mobility.window=3.5;g.mobility.recast=0.4;dash(g,g.pos+dir*4.,0.3,0.,7);}},
        (2,2)=>{if ekko{let Some(i)=target(g,4.25,false)else{note(g,"Phase Dive blink needs a target minion");return;};let old=g.pos;g.pos=dodge::constrain(g,g.mobility.dummies[i].pos);if let Some(d)=&mut g.drill{d.previous=g.pos;}g.mobility.remaining=0;pulse(w,a,g,old,0.6,2,0.2);animate(g,5,0.25,dir);}else{g.cd[2]=cd(g,2,&[9.,8.5,8.,7.5,7.]);g.mobility.remaining=1;g.mobility.window=3.;g.mobility.recast=0.35;dash(g,g.pos+dir*3.5,0.3,0.,5);}},
        (2,3)=>{if g.time<4.{note(g,"Chronobreak needs four seconds of position history");return;}let p=g.history.iter().rev().find(|h|h.0<=g.time-4.).map(|h|h.1).unwrap_or(g.pos);g.cd[3]=cd(g,3,&[110.,80.,50.]);g.pos=p;g.invul=0.5;g.target=None;g.path.clear();if let Some(d)=&mut g.drill{d.previous=p;}animate(g,6,0.5,dir);pulse(w,a,g,p,1.,2,0.4);},
        (10,2)=>{let Some(i)=target(g,4.75,true)else{note(g,"E needs a fresh target minion in range");return;};let d=(g.mobility.dummies[i].pos-g.pos).with_y(0.).normalize_or_zero();g.cd[2]=cd(g,2,&[0.5,0.4,0.3,0.2,0.1]);g.mobility.dummies[i].lock=cd(g,2,&[10.,9.,8.,7.,6.]);dash(g,g.pos+d*4.75,4.75/7.5,0.,10);},
        (10,1)=>{g.cd[1]=cd(g,1,&[25.,23.,21.,19.,17.]);let width=cd(g,1,&[3.2,3.9,4.6,5.3,6.]);let p=g.pos+dir*1.4;let e=art::root(w,p);w.entity_mut(e).insert(Transform::from_translation(p).with_rotation(Quat::from_rotation_arc(Vec3::Y,dir)));let phase=match g.rank[1]{2=>"rank2",3=>"rank3",4=>"rank4",5=>"rank5",_=>"field"};league_vfx::emit(w,6,1,phase,p,dir,Some(e),4.);g.mobility.walls.push(Wall{entity:e,pos:p,dir,width,life:4.});animate(g,8,0.25,dir);},
        (10,0)=>{g.cd[0]=4.;let empowered=g.mobility.q_stacks==2;let spinning=g.mobility.motion.is_some();let mut hit=false;for t in &mut g.mobility.dummies {let d=(t.pos-g.pos).with_y(0.);if if spinning{d.length()<2.4}else{d.dot(dir)>0.&&d.dot(dir)<4.5&&(d-dir*d.dot(dir)).length()<0.6}{hit=true;g.mobility.dummy_hits+=1;if empowered{t.airborne=1.;}}}if empowered{g.mobility.q_stacks=0;g.mobility.q_window=0.;if !spinning{let e=art::root(w,g.pos);w.entity_mut(e).insert(Transform::from_translation(g.pos).with_rotation(Quat::from_rotation_arc(Vec3::Y,dir)));league_vfx::emit(w,6,0,"missile",g.pos,dir,Some(e),11./12.);g.mobility.tornadoes.push(Tornado{entity:e,pos:g.pos,dir,life:11./12.,hits:vec![]});}}else if hit{g.mobility.q_stacks+=1;g.mobility.q_window=6.;}animate(g,if spinning{6}else if empowered{7}else{3+(g.mobility.q_stacks%2)as usize},0.25,dir);g.mobility.uses+=1;},
        _=>{note(g,"This slot is not a dodge ability in this drill");return;}
    }
    if let Some(h)=g.hero.as_ref().map(|h|h.root){if g.player==10 && [0,2].contains(&k){league_vfx::emit(w,6,k,"cast",g.pos,direction(g),Some(h),0.4);}else if g.player==2{league_vfx::emit(w,2,k,"cast",g.pos,direction(g),Some(h),0.4);}}
    g.events.push("mobility".into());
}
pub fn tick(w:&mut World,g:&mut Game,dt:f32){
    g.mobility.ghost=(g.mobility.ghost-dt).max(0.);g.mobility.window=(g.mobility.window-dt).max(0.);g.mobility.recast=(g.mobility.recast-dt).max(0.);g.mobility.q_window=(g.mobility.q_window-dt).max(0.);
    if g.mobility.window<=0.{g.mobility.remaining=0;g.mobility.sylas_recast=false;}if g.mobility.q_window<=0.{g.mobility.q_stacks=0;}
    if g.mobility.progression{g.level=(g.mobility.start_level+training_rules::stage(g.time)-1).min(18);g.rank=training_rules::ranks(g.player,g.level);}
    g.stats.speed=speed(g);g.mobility.lift=0.;
    if let Some(mut m)=g.mobility.motion.take(){m.time+=dt;let t=(m.time/m.duration).min(1.);let next=m.start.lerp(m.end,t);let before=g.pos;g.pos=if let Some(n)=&g.nav{n.slide(g.pos,next)}else{next};g.mobility.lift=(PI*t).sin()*m.arc;g.velocity=(g.pos-before).with_y(0.)/dt.max(0.0001);g.moving=true;if t<1.{g.mobility.motion=Some(m);}}
    for d in &mut g.mobility.dummies{d.lock=(d.lock-dt).max(0.);d.airborne=(d.airborne-dt).max(0.);if let Some(mut t)=w.get_mut::<Transform>(d.entity){t.translation=d.pos+Vec3::Y*(d.airborne*PI).sin().max(0.)*1.5;}}
    for t in &mut g.mobility.walls {t.life-=dt;}let mut i=0;while i<g.mobility.walls.len(){if g.mobility.walls[i].life<=0.{let t=g.mobility.walls.swap_remove(i);despawn(w,t.entity);}else{i+=1;}}
    for t in &mut g.mobility.tornadoes{t.life-=dt;let old=t.pos;t.pos+=t.dir*12.*dt;if let Some(mut tr)=w.get_mut::<Transform>(t.entity){tr.translation=t.pos;}for (i,d) in g.mobility.dummies.iter_mut().enumerate(){if !t.hits.contains(&i)&&dodge_rules::swept_hit([d.pos.x,d.pos.z],[d.pos.x,d.pos.z],[old.x,old.z],[t.pos.x,t.pos.z],0.8){d.airborne=1.;league_vfx::emit(w,6,0,"tornadoImpact",d.pos, t.dir,None,0.4);t.hits.push(i);g.mobility.dummy_hits+=1;}}}let mut i=0;while i<g.mobility.tornadoes.len(){if g.mobility.tornadoes[i].life<=0.{let t=g.mobility.tornadoes.swap_remove(i);despawn(w,t.entity);}else{i+=1;}}
    if let Some(e)=g.mobility.echo{if let Some(mut tr)=w.get_mut::<Transform>(e){tr.translation=g.history.iter().rev().find(|p|p.0<=g.time-4.).map(|p|p.1).unwrap_or(g.pos)+Vec3::Y*0.1;}}
}
pub fn blocked(g:&mut Game,from:Vec3,to:Vec3,radius:f32)->bool {if g.mobility.walls.iter().any(|b|training_rules::wall_hit([from.x,from.z],[to.x,to.z],[b.pos.x,b.pos.z],[b.dir.x,b.dir.z],b.width/2.,radius+0.5)){g.mobility.blocked+=1;true}else{false}}
pub fn state(g:&Game)->serde_json::Value{json!({"player":g.player,"stage":training_rules::stage(g.time),"remaining":g.mobility.remaining,"window":g.mobility.window,"recast":g.mobility.recast,"sylasRecast":g.mobility.sylas_recast,"cougar":g.mobility.cougar,"ghost":g.mobility.ghost,"qStacks":g.mobility.q_stacks,"qWindow":g.mobility.q_window,"blocked":g.mobility.blocked,"uses":g.mobility.uses,"dummyHits":g.mobility.dummy_hits,"targetLocks":g.mobility.dummies.iter().map(|d|d.lock).collect::<Vec<_>>()})}
