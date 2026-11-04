use super::*;
#[path="arena.rs"]
pub mod arena;
pub const CENTER: Vec3 = Vec3::new(0.239, 0.533, 0.078);
pub fn center(g:&Game)->Vec3{if g.arena==0{CENTER}else{Vec3::new(-19.715886,if g.arena==1{-1.84242}else{-1.84715},-19.56009)}}
pub const CAMERA_YAW: f32 = view_rules::YAW;
#[derive(Component)]
pub struct Caster {
    pub clip: usize,
    pub idle: usize,
    pub casting: bool,
}
#[derive(Clone, Copy)]
struct Spell {
    champ: usize,
    slot: usize,
    clip: usize,
    name: &'static str,
    speed: f32,
    width: f32,
    windup: f32,
    range:f32, cooldown:f32, model:usize, scale:f32, idle:usize, run:usize, practice_only:bool,
}
const SPELLS: [Spell; 18] = [
    Spell {
        champ: 0,
        slot: 1,
        clip: 3,
        name: "Jinx · Zap!",range:15.,cooldown:8.,model:0,scale:0.0102,idle:1,run:2,practice_only:false,
        speed: 33.,
        width: 0.30,
        windup: 0.6,
    },
    Spell {
        champ: 3,
        slot: 0,
        clip: 3,
        name: "Caitlyn · Piltover Peacemaker",range:13.,cooldown:8.,model:3,scale:0.0102,idle:1,run:2,practice_only:false,
        speed: 22.,
        width: 0.45,
        windup: 0.625,
    },
    Spell {
        champ: 4,
        slot: 0,
        clip: 8,
        name: "Jayce · Shock Blast",range:13.,cooldown:8.,model:4,scale:0.01,idle:6,run:7,practice_only:false,
        speed: 14.5,
        width: 0.40,
        windup: 0.2143,
    },
    Spell {
        champ: 0,
        slot: 3,
        clip: 5,
        name: "Jinx · Super Mega Death Rocket!",range:250.,cooldown:85.,model:0,scale:0.0102,idle:1,run:2,practice_only:false,
        speed: 17.,
        width: 0.65,
        windup: 0.6,
    },
    Spell{champ:12,slot:0,clip:2,name:"Lux · Light Binding",speed:12.,width:0.7,windup:0.25,range:13.,cooldown:10.,model:17,scale:0.015,idle:0,run:1,practice_only:false},
    Spell{champ:13,slot:0,clip:2,name:"Morgana · Dark Binding",speed:12.,width:0.7,windup:0.25,range:13.,cooldown:10.,model:18,scale:0.0132,idle:0,run:1,practice_only:false},
    Spell{champ:14,slot:3,clip:0,name:"Ashe · Enchanted Crystal Arrow",speed:15.,width:1.3,windup:0.25,range:250.,cooldown:100.,model:19,scale:0.011,idle:1,run:2,practice_only:false},
    Spell{champ:15,slot:0,clip:2,name:"Ezreal · Mystic Shot",speed:20.,width:0.6,windup:0.25,range:12.,cooldown:5.,model:20,scale:0.011,idle:0,run:1,practice_only:false},
    Spell{champ:6,slot:0,clip:7,name:"Yasuo · Steel Tempest tornado",speed:12.,width:0.35,windup:0.35,range:11.,cooldown:12.,model:16,scale:0.0093,idle:1,run:2,practice_only:false},
    Spell{champ:16,slot:3,clip:2,name:"Briar · Certain Death",speed:20.,width:1.6,windup:1.,range:120.,cooldown:120.,model:21,scale:0.01,idle:0,run:1,practice_only:false},
    Spell{champ:17,slot:3,clip:4,name:"Sion · Unstoppable Onslaught",speed:9.5,width:0.8,windup:0.125,range:75.,cooldown:140.,model:22,scale:0.01,idle:0,run:1,practice_only:false},
    Spell{champ:9,slot:0,clip:2,name:"Nidalee · Javelin Toss",speed:13.,width:0.4,windup:0.25,range:15.,cooldown:6.,model:15,scale:0.011,idle:0,run:1,practice_only:false},
    Spell{champ:14,slot:1,clip:3,name:"Ashe · Volley",speed:20.,width:0.2,windup:0.25,range:12.,cooldown:18.,model:19,scale:0.011,idle:1,run:2,practice_only:false},
    Spell{champ:18,slot:0,clip:2,name:"Blitzcrank · Rocket Grab",speed:18.,width:0.7,windup:0.25,range:10.79,cooldown:20.,model:23,scale:0.01,idle:0,run:1,practice_only:false},
    Spell{champ:19,slot:1,clip:2,name:"Xerath · Eye of Destruction",speed:0.,width:2.5,windup:0.75,range:10.,cooldown:14.,model:24,scale:0.0145,idle:0,run:1,practice_only:false},
    Spell{champ:19,slot:3,clip:3,name:"Xerath · Rite of the Arcane",speed:0.,width:2.,windup:0.6,range:50.,cooldown:12.,model:24,scale:0.0145,idle:0,run:1,practice_only:false},
    Spell{champ:20,slot:1,clip:2,name:"Veigar · Dark Matter",speed:0.,width:2.25,windup:1.2,range:9.5,cooldown:8.,model:25,scale:0.012,idle:0,run:1,practice_only:false},
    Spell{champ:12,slot:3,clip:3,name:"Lux · Final Spark",speed:0.,width:1.,windup:1.,range:34.,cooldown:18.,model:17,scale:0.015,idle:0,run:1,practice_only:false},
];
struct Threat {
    resolved:bool,
    rays:Vec<(Entity,Vec3,bool)>,
    closest:f32,near_counted:bool,
    id:u32,spell_index:usize,
    entity: Entity,
    caster: Entity,
    warning: Entity,
    spell: Spell,
    origin: Vec3,
    pos: Vec3,
    dir: Vec3,
    delay: f32,
    age: f32,
    hit: bool,
    released: bool,
    fake: bool,
    cancelled: bool,
    blocked: bool,
    eligible: bool,
    milestone_counted: bool,
}
struct Actor {hp:f32,respawn:f32,entity:Entity,pos:Vec3,path:std::collections::VecDeque<Vec3>,spell:usize,next:f32,recovery:f32,known:Vec3,repath:f32,hold_position:bool,reveal:f32}
struct BriarPursuit {caster:Entity,marker:Entity,age:f32,launched:bool,flight:f32,duration:f32}
pub struct Drill {
    pub arena_combat:Option<arena::Arena>,
    pub achievements:achievement_rules::Ledger,
    pub review:bool,
    pub mobility_review:u8,
    route:Vec<Vec3>,
    pub enraged:bool,
    review_spell: Option<usize>,
    pub milestones:dodge_rules::DodgeMilestones,
    pub run_mode:String,pub tier:usize,pub challenge_stage:usize,pub hit_limit:u32,
    pub objective:Vec3,pub phase:u8,pub phase_remaining:f32,pub encounter_time:f32,
    pub reached:bool,pub passed:bool,pub reason:String,pub outside:f32,pub completed_legs:usize,
    actors:Vec<Actor>,
    pursuits:Vec<BriarPursuit>,
    pub difficulty: usize,
    pub pattern: usize,
    pub dodged: u32,
    pub hits: u32,
    pub streak: u32,
    pub best: u32,
    pub score: u32,
    pub xp:u32,
    bonus_center:Vec3,
    pub casts: u32,
    pub last: String,
    pub next: f32,
    pub flash_uses: u32,
    threats: Vec<Threat>,
    ring: Entity,
    marker: Entity,
    scanner:Entity,
    sweeper:oracle_rules::Sweeper,
    marker_time: f32,
    center: Vec3,
    pub previous: Vec3,
}
#[derive(Resource,Default)]
pub struct AssetDemand {pub tier:usize,pub arena:bool,pub review:Option<usize>,pub fixture:u8}
pub fn required(w:&World,g:&Game,preload:bool)->Vec<usize>{
    let demand=w.get_resource::<AssetDemand>();
    let mut spells=if let Some(d)=&g.drill {
        if let Some(s)=d.review_spell {vec![s]}
        else if d.arena_combat.is_some(){arena_rules::roster(d.encounter_time+if preload{10.}else{1./60.})}
        else {encounter_rules::roster(if d.enraged || d.phase==0 && d.challenge_stage>0 && d.phase_remaining<if preload{10.}else{0.1}{10}else{d.tier})}
    }else if let Some(a)=demand {
        if let Some(s)=a.review{vec![s]}else if a.arena{arena_rules::roster(0.)}else{encounter_rules::roster(a.tier)}
    }else{encounter_rules::roster(0)};
    if demand.is_some_and(|a|a.fixture>0){spells.push(1);}
    spells.sort_unstable();spells.dedup();spells.retain(|s|*s<SPELLS.len());spells
}
pub fn model_for(spell:usize)->usize{SPELLS[spell].model}
pub fn effects_for(spell:usize)->(usize,usize){(SPELLS[spell].champ,SPELLS[spell].slot)}
pub fn ready(w: &World,g:&Game) -> bool {
    (g.arena!=0||oracle::ready(w))&&required(w,g,false).iter().all(|&i|{let s=SPELLS[i];league_vfx::ready_slot(w,s.champ,s.slot)&&w.get_resource::<ModelBank>().is_some_and(|b|b.loaded[s.model].is_some())})
}
fn ring(w: &mut World, pos: Vec3, radius: f32, color: Color) -> Entity {
    let mesh = w
        .resource_mut::<Assets<Mesh>>()
        .add(Annulus::new(radius - 0.025, radius));
    let mat = w
        .resource_mut::<Assets<StandardMaterial>>()
        .add(StandardMaterial {
            base_color: color,
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            cull_mode: None,
            ..default()
        });
    w.spawn((
        Mesh3d(mesh),
        MeshMaterial3d(mat),
        Transform::from_translation(pos + Vec3::Y * 0.05)
            .with_rotation(Quat::from_rotation_x(-PI / 2.)),
        Visibility::default(),
    ))
    .id()
}
pub fn start(w: &mut World, g: &mut Game, inp: &Input) {
    g.expedition = false;
    g.message.clear();
    let combat=inp.run_mode=="arena";
    let infinite=inp.run_mode=="infinite";
    let ranked=!combat&&!infinite&&inp.run_mode!="practice"&&!inp.run_mode.is_empty();
    let tier=if combat{arena_rules::tier(0.,inp.difficulty>0)}else{challenge_rules::tier(inp.tier)};
    if ranked&&!challenge_rules::allowed("release",tier,inp.earned_rank){g.mode=0;g.message="Complete the previous tier first".into();return;}
    g.seed=if inp.seed==0{65712}else{inp.seed};
    g.duration = if combat{86400.}else if infinite{infinite_rules::WAVE_SECONDS}else if ranked{challenge_rules::TIMES[tier]}else{inp.duration.clamp(30.,180.)};
    g.stats.speed = 3.5;
    g.stats.hp = 5.;
    g.hp = 5.;
    g.gold = 0;
    training::start(w,g,inp);
    g.pos = if combat{let p=challenge_rules::objective(0,g.arena);Vec3::new(p[0],0.,p[1])}else{center(g)};
    if let Some(nav) = &g.nav {
        nav.snap(&mut g.pos);
    }
    if combat||ranked||infinite{g.level=6;g.rank=training_rules::ranks(g.player,6);g.mobility.progression=false;}
    let challenge_stage=0;
    let point=challenge_rules::objective(challenge_stage,g.arena);
    let mut objective=Vec3::new(point[0],0.,point[1]);
    if combat||infinite{objective=g.pos;}
    let mut travel=15.;
    if let Some(nav)=&g.nav{nav.snap(&mut objective);let route=nav.path(g.pos,objective);if route.is_empty()&&(objective-g.pos).with_y(0.).length()>3.{g.mode=0;g.message="Objective route unavailable; choose another arena".into();return;}let mut p=g.pos;let mut length=0.;for q in route{length+=(q-p).with_y(0.).length();p=q;}travel=(length/training::base_speed(g.player)*1.6+8.).max(15.);}
    let boundary = if ranked||combat {ring(w,objective,xp_rules::RADIUS,Color::srgba(0.85,0.7,0.3,0.8))}else{art::root(w,g.pos)};
    let marker = ring(w, g.pos, 0.28, Color::srgba(0.28, 1., 0.52, 0.9));
    w.entity_mut(marker).insert(Visibility::Hidden);
    league_vfx::review_layer(w,if !ranked && inp.review_spell.is_some(){inp.review_layer}else{0});
    g.drill = Some(Drill {
        achievements:achievement_rules::Ledger::default(),
        arena_combat:if combat{Some(arena::Arena::new(inp.arena_hp,inp.difficulty>0))}else{None},
        mobility_review:0,
        scanner:oracle::spawn(w),
        sweeper:oracle_rules::Sweeper::default(),
        pursuits:vec![],
        route:g.nav.as_ref().map_or(vec![g.pos,objective],|n|std::iter::once(g.pos).chain(n.path(g.pos,objective)).collect()),
        review:!ranked&&(inp.review_spell.is_some()||inp.review_route>0),
        enraged:false,
        review_spell: if !ranked && inp.review_spell.is_some() {inp.review_spell.filter(|s|*s<SPELLS.len())}else{None},
        milestones:dodge_rules::DodgeMilestones::default(),run_mode:if combat||ranked||infinite{inp.run_mode.clone()}else{"practice".into()},tier,challenge_stage,
        hit_limit:if combat{u32::MAX}else if infinite{infinite_rules::HIT_ALLOWANCE}else{challenge_rules::HITS[tier]},objective,phase:if ranked{0}else{1},phase_remaining:if ranked{travel}else{g.duration},encounter_time:0.,reached:!ranked,passed:false,reason:String::new(),outside:0.,completed_legs:0,actors:vec![],
        difficulty: if combat{if inp.difficulty==0{0}else{1}}else if ranked{if tier==0{0}else if tier>=8{3}else if tier>=5{2}else{1}}else{inp.difficulty.min(3)},
        pattern: inp.pattern.min(2),
        dodged: 0,
        hits: 0,
        streak: 0,
        best: 0,
        score: 0,
        xp:0,bonus_center:objective,
        casts: 0,
        last: "Get ready".into(),
        next: if inp.review_spell.is_some(){0.25}else{2.},
        flash_uses: 0,
        threats: vec![],
        ring: boundary,
        marker,
        marker_time: 0.,
        center: g.pos,
        previous: g.pos,
    });
    g.camera_focus=g.pos;
    g.message = String::new();
}
pub fn clear(w: &mut World, g: &mut Game) {
    training::clear(w,g);
    if let Some(mut d) = g.drill.take() {
        if let Some(a)=d.arena_combat.as_mut(){arena::clear(w,a);}
        for p in d.pursuits{league_vfx::stop_bound(w,p.marker);despawn(w,p.marker);}
        for actor in d.actors{despawn(w,actor.entity);}
        for t in d.threats {
            for (ray,_,_) in t.rays {league_vfx::stop_bound(w,ray);despawn(w,ray);}
            league_vfx::stop_bound(w,t.entity);
            despawn(w, t.entity);
            despawn(w, t.warning);
        }
        despawn(w, d.ring);
        despawn(w, d.marker);
        despawn(w, d.scanner);
    }
}
pub fn constrain(g: &Game, p: Vec3) -> Vec3 {
    // Terrain navigation is the boundary. Never restrict movement to the encounter circle.
    let mut result=p;
    if let Some(d)=g.drill.as_ref().filter(|d|d.arena_combat.is_some()){let delta=(result-d.center).with_y(0.);if delta.length()>arena_rules::RADIUS{result=d.center+delta.normalize_or_zero()*arena_rules::RADIUS;}}
    if let Some(nav)=&g.nav {nav.snap(&mut result);}
    result
}
pub fn click(w: &mut World, g: &mut Game, target: Vec3) {
    league_vfx::emit(w,11,4,"cast",target+Vec3::Y*0.04,Vec3::Z,None,0.4);
    if let Some(d) = &mut g.drill {
        d.marker_time = 0.4;
        if let Some(mut tr) = w.get_mut::<Transform>(d.marker) {
            tr.translation = target + Vec3::Y * 0.07;
        }
        w.entity_mut(d.marker).insert(Visibility::Hidden);
    }
}
pub fn flash(w: &mut World, _a: &Art, g: &mut Game) {
    if g.cd[5] > 0. || g.mobility.control.immobile() {
        return;
    }
    let old = g.pos;
    let direction = (g.aim.unwrap_or(g.pos + g.dir * 4.) - g.pos)
        .with_y(0.)
        .normalize_or_zero();
    g.pos = constrain(g, g.pos + direction * 4.);
    resolve(&mut g.pos, &g.obstacles, g.nav.as_deref());
    g.target = None;
    g.path.clear();
    g.velocity = Vec3::ZERO;
    g.cd[5] = 300.;
    g.mobility.achievement_usage.cast(5);
    g.mobility.motion=None;
    g.mobility.lift=0.;
    if let Some(d) = &mut g.drill {
        d.flash_uses += 1;
        d.previous = g.pos;
    }
    league_vfx::emit(w,11,0,"cast",old,direction,None,0.4);
    league_vfx::emit(w,11,0,"arrival",g.pos,direction,None,0.5);
    g.events.push("cast5".into());
}
fn cast_target(g:&Game,d:&Drill,origin:Vec3,index:usize)->Vec3 {
    let spell=SPELLS[index];let speed=if arena_rules::stationary(index){10000.}else{spell.speed};
    let prediction=g.velocity*encounter_rules::lead(d.tier,spell.windup,(g.pos-origin).length(),speed)*encounter_rules::aim_mix(d.tier,d.casts);
    let mut target=g.pos+prediction;
    if arena_rules::area(index){let delta=(target-origin).with_y(0.).clamp_length_max(spell.range);target=origin+delta;if let Some(nav)=&g.nav{target.y=nav.height(target);}}
    target
}
fn predicted_hit(previous:Vec3,next:Vec3,o:Vec3,dir:Vec3,index:usize,delay:f32,time:f32)->bool {
    let s=SPELLS[index];if time<delay{return false;}
    if arena_rules::stationary(index){if time-1./30.>delay{return false;}
        return if arena_rules::area(index){arena_rules::circle_hit([next.x,next.z],[o.x,o.z],s.width+0.45)}else{arena_rules::beam_hit([next.x,next.z],[o.x,o.z],[dir.x,dir.z],s.range,s.width+0.45)};
    }
    let hit=|v:Vec3|{let old=o+v*s.speed*((time-1./30.)-delay).max(0.);let shot=o+v*s.speed*(time-delay).max(0.);
        dodge_rules::swept_hit([previous.x,previous.z],[next.x,next.z],[old.x,old.z],[shot.x,shot.z],s.width+0.45)};
    if index==12{arena_rules::volley_angles().any(|a|hit(Quat::from_rotation_y(a)*dir))}else{hit(dir)}
}
fn safe_route(g:&Game,d:&Drill,origin:Vec3,dir:Vec3,index:usize)->bool {
    (0..17).any(|i|{let angle=i as f32*PI/8.;let velocity=if i==16{Vec3::ZERO}else{Vec3::new(angle.cos(),0.,angle.sin())*g.stats.speed};let mut previous=g.pos;
        for step in 1..=45{let time=step as f32/30.;let delta=velocity*(time-g.mobility.control.remaining()).clamp(0.,1./30.);
            // Match actual movement: a safe sidestep may stop/slide at a wall.
            // Rejecting the entire future path at that wall starved all casters.
            let next=g.nav.as_ref().map_or(previous+delta,|n|n.slide(previous,previous+delta));
            if predicted_hit(previous,next,origin,dir,index,SPELLS[index].windup,time){return false;}
            for t in d.threats.iter().filter(|t|!t.hit&&!t.cancelled&&!t.resolved){if predicted_hit(previous,next,t.pos,t.dir,t.spell_index,t.delay.max(0.),time){return false;}}
            previous=next;
        }true
    })
}
fn spawn(w: &mut World, g: &mut Game, d: &mut Drill, _offset: f32) -> bool {
    let mut ready:Vec<_>=d.actors.iter().enumerate().filter(|(_,a)|a.hp>0.&&a.next<=0.&&a.recovery<=0.&&g.mobility.targets.iter().all(|t|t.entity!=a.entity||t.airborne<=0.)&&(a.pos-g.pos).with_y(0.).length()<encounter_rules::cast_range(SPELLS[a.spell].range,d.enraged,d.phase==0,a.spell)&&(a.pos-g.pos).with_y(0.).length()>(if a.hold_position{2.5}else{4.})&&(encounter_rules::siege(d.enraged,d.phase==0,a.spell)||g.nav.as_ref().is_none_or(|n|n.visible(a.pos,g.pos)))).map(|(i,_)|i).collect();
    ready.sort_by(|&a,&b|d.actors[a].next.total_cmp(&d.actors[b].next));
    // One unsafe angle must not starve every other ready caster.
    let Some(actor_index)=ready.into_iter().find(|&i|{
        let a=&d.actors[i];
        // Explicit single-spell inspection must reproduce the authored attack.
        // Wide arena spells can require mobility. Apply the walking-route guard
        // to their overlap with another threat, not as a blanket cast veto.
        let overlapping=d.threats.iter().any(|t|!t.hit&&!t.cancelled&&!t.resolved);
        if d.review_spell.is_some() || (a.spell>=12 && !overlapping){return true;}
        let target=cast_target(g,d,a.pos,a.spell);let aim=(target-a.pos).with_y(0.).normalize_or_zero();
        safe_route(g,d,if arena_rules::area(a.spell){target}else{a.pos},aim,a.spell)
    })else{return false;};
    let index=d.actors[actor_index].spell;let target=cast_target(g,d,d.actors[actor_index].pos,index);
    let actor=&mut d.actors[actor_index];let spell=SPELLS[index];let origin=actor.pos;let caster=actor.entity;
    let dir=(target-origin).with_y(0.).normalize_or_zero();
    actor.next=if d.run_mode=="practice"{3.}else{(encounter_rules::enemy_cooldown(if d.enraged{10}else{d.tier},spell.cooldown)/encounter_rules::pressure(d.enraged)).max(1.2)};actor.reveal=spell.windup+0.6;actor.recovery=if index==10{16.}else{spell.windup+0.5};actor.path.clear();
    if let Some(mut tr)=w.get_mut::<Transform>(caster){tr.rotation=Quat::from_rotation_y((-dir.x).atan2(-dir.z));}
    w.entity_mut(caster).insert(Caster{clip:spell.clip,idle:spell.idle,casting:true});
    let pos = if arena_rules::area(index){target+Vec3::Y*0.08}else{origin+Vec3::Y};
    let entity = art::root(w, pos);
    w.entity_mut(entity).insert(
        Transform::from_translation(pos).with_rotation(Quat::from_rotation_arc(Vec3::Y, dir)),
    );
    let length = spell.range.min(30.);
    let mesh = w
        .resource_mut::<Assets<Mesh>>()
        .add(Rectangle::new(spell.width * 2., length));
    let mat = w
        .resource_mut::<Assets<StandardMaterial>>()
        .add(StandardMaterial {
            base_color: Color::srgba(1., 0.36, 0.22, if d.difficulty == 2 { 0.12 } else { 0.23 }),
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            cull_mode: None,
            ..default()
        });
    let warning=art::root(w,Vec3::ZERO);
    w.entity_mut(warning).insert(if training_rules::guides(d.difficulty)&&!arena_rules::area(index){Visibility::Visible}else{Visibility::Hidden});
    let guide_dirs:Vec<_>=if index==12{arena_rules::volley_angles().map(|angle|Quat::from_rotation_y(angle)*dir).collect()}else{vec![dir]};
    for guide_dir in guide_dirs{
        let middle=origin+guide_dir*length*0.5;
        let line=w.spawn((Mesh3d(mesh.clone()),MeshMaterial3d(mat.clone()),Transform::from_translation(Vec3::new(middle.x,d.center.y+0.08,middle.z)).with_rotation(Quat::from_rotation_y((-guide_dir.x).atan2(-guide_dir.z))*Quat::from_rotation_x(-PI/2.)))).id();
        w.entity_mut(warning).add_child(line);
    }
    if arena_rules::area(index){league_vfx::emit(w,spell.champ,spell.slot,"warning",pos,dir,Some(entity),spell.windup);}
    if index==17{league_vfx::emit(w,spell.champ,spell.slot,"beamWarning",pos,dir,Some(entity),spell.windup);}
    let rays=if index==12{arena_rules::volley_angles().map(|angle|{let ray=Quat::from_rotation_y(angle)*dir;let e=art::root(w,pos);w.entity_mut(e).insert(Transform::from_translation(pos).with_rotation(Quat::from_rotation_arc(Vec3::Y,ray)));(e,ray,false)}).collect()}else{vec![]};
    let windup = spell.windup;
    let fake = false; // Never fake an uncancellable cast under its original name.
    g.events.push(format!("spell{index}"));
    league_vfx::emit(
        w,
        spell.champ,
        spell.slot,
        if index==8 {"tornadoCast"}else{"cast"},
        origin+Vec3::Y,
        dir,
        Some(caster),
        windup,
    );
    d.threats.push(Threat {resolved:false,rays,closest:f32::MAX,near_counted:false,
        id:d.casts,spell_index:index,
        entity,
        caster,
        warning,
        spell,
        origin: pos,
        pos,
        dir,
        delay: windup,
        age: 0.,
        hit: false,
        released: false,
        eligible:arena_rules::area(index)||challenge_rules::qualified([pos.x,pos.z],[dir.x,dir.z],[g.pos.x,g.pos.z],spell.range,spell.width+0.45)||challenge_rules::qualified([pos.x,pos.z],[dir.x,dir.z],[g.pos.x+g.velocity.x*0.25,g.pos.z+g.velocity.z*0.25],spell.range,spell.width+0.45),
        fake, cancelled:false, blocked:false, milestone_counted:false,
    });
    d.casts += 1;
    d.last = spell.name.into();
    true
}
fn old_projectile(t:&Threat,dt:f32)->Vec3 {t.pos-t.dir*t.spell.speed*dt}
pub fn tick(w: &mut World, _a: &Art, g: &mut Game, dt: f32) {
    let Some(mut d) = g.drill.take() else { return };
    if d.mobility_review>0{if g.time>=if d.mobility_review==5{4.8}else if d.mobility_review==7{0.35}else{0.8}{g.mode=3;}d.previous=g.pos;g.drill=Some(d);return;}
    let sweep=d.sweeper.update(dt,g.arena==0&&d.arena_combat.is_none(),g.nav.as_ref().and_then(|n|n.mid_river_brush(g.pos)));
    oracle::tick(w,d.scanner,g.pos,g.time,sweep);
    if d.run_mode!="practice"&&d.arena_combat.is_none(){
        d.outside=boundary_rules::boundary_time(d.outside,boundary_rules::allowed(g.pos,d.objective,d.phase,&d.route),dt);
        if d.outside>=boundary_rules::RETURN_SECONDS{d.reason="Out of bounds — did not return within six seconds".into();d.passed=false;g.mode=4;g.moving=false;g.target=None;g.path.clear();g.velocity=Vec3::ZERO;g.drill=Some(d);return;}
    }
    if d.outside==0.&&(d.phase!=0||d.challenge_stage>0||dodge_rules::travel_is_timed(d.tier)){d.phase_remaining=(d.phase_remaining-dt).max(0.);}
    if d.phase==0 {
        if (g.pos-d.objective).with_y(0.).length()<3. {clear_encounter(w,g,&mut d);d.reached=true;d.phase=1;d.phase_remaining=g.duration/3.;d.center=g.pos;d.next=1.5;g.events.push("objective".into());}
        else if encounter_rules::overtime(d.phase,d.challenge_stage,d.phase_remaining)&&!d.enraged{
            d.enraged=true;spawn_ambushes(w,g,&mut d);d.next=0.;g.message="OVERTIME · +1000% ENEMY PRESSURE — reach the pit".into();
        }else if d.challenge_stage==0&&d.phase_remaining<=0.{d.reason="Did not reach Mid lane before the travel timer ended".into();g.mode=4;}
        if g.mode==4||d.challenge_stage==0&&d.phase==0 {d.previous=g.pos;g.drill=Some(d);return;}
    }
    if d.phase==1&&d.outside==0.{d.encounter_time+=dt;}
    if let Some(a)=&d.arena_combat{d.tier=arena_rules::tier(d.encounter_time,a.hard);}
    if d.phase==1&&!d.review{
        let offset=xp_rules::offset(d.encounter_time,d.tier);
        let mut target=d.objective+Vec3::new(offset[0],0.,offset[1]);
        if let Some(nav)=&g.nav{nav.snap(&mut target);if (target-d.objective).with_y(0.).length()>4.||!nav.line_clear(d.bonus_center,target){target=d.bonus_center;}}
        d.bonus_center=d.bonus_center.lerp(target,(dt*1.2).min(1.));
        if let Some(mut tr)=w.get_mut::<Transform>(d.ring){tr.translation=d.bonus_center+Vec3::Y*0.05;}
    }
    let combat_roster=arena_rules::roster(d.encounter_time);
    if d.phase==1&&(d.actors.is_empty()||d.arena_combat.is_some()&&d.actors.len()<combat_roster.len()){
        let list=if d.arena_combat.is_some(){combat_roster}else if let Some(spell)=d.review_spell{vec![spell]}else if d.pattern==0{vec![0,0]}else{encounter_rules::encounter_roster(if d.enraged{10}else{d.tier},d.challenge_stage)};
        let count=list.len();
        for (i,index)in list.into_iter().enumerate(){if d.arena_combat.is_some()&&d.actors.iter().any(|a|a.spell==index){continue;}let spell=SPELLS[index];let angle=i as f32/count as f32*PI*2.;
            let occupied:Vec<_>=d.actors.iter().map(|a|a.pos).collect();
            let p=if let Some(n)=&g.nav{let Some(p)=n.casting_position(g.pos,angle,&occupied)else{continue;};p}else{g.pos+Vec3::new(angle.cos(),0.,angle.sin())*8.};
            let entity=art::root(w,p);if let Some(model)=w.get_resource::<ModelBank>().and_then(|b|b.loaded[spell.model].clone()){attach_model(w,entity,model,spell.scale);}
            w.entity_mut(entity).insert(Caster{clip:spell.clip,idle:spell.idle,casting:false});
            d.actors.push(Actor{hp:3.,respawn:0.,entity,pos:p,path:Default::default(),spell:index,next:if d.review_spell.is_some(){0.25}else{1.5+i as f32*0.8},recovery:0.,known:g.pos,repath:0.,hold_position:false,reveal:0.});
            g.mobility.targets.push(training::ChampionTarget{entity,pos:p,lock:0.,airborne:0.,visible:true,damage:0.});
        }
        if d.actors.is_empty(){d.reason="Encounter unavailable at this location. Retry from the gold objective ring.".into();g.mode=4;g.drill=Some(d);return;}
    }
    let actor_count=d.actors.len();
    for index in 0..actor_count{
        let peers:Vec<_>=d.actors.iter().enumerate().filter(|(i,_)|*i!=index).map(|(_,a)|a.pos).collect();
        let mut reserved:Vec<_>=d.actors.iter().enumerate().filter(|(i,_)|*i!=index).map(|(_,a)|a.path.back().copied().unwrap_or(a.pos)).collect();
        let actor=&mut d.actors[index];
        if actor.hp<=0. {
            actor.respawn-=dt;
            if actor.respawn>0. {w.entity_mut(actor.entity).insert(Visibility::Hidden);continue;}
            let heading=index as f32/actor_count as f32*PI*2.;
            if let Some(n)=&g.nav{if let Some(p)=n.casting_position(g.pos,heading,&peers){actor.pos=p;}}
            actor.hp=3.;actor.next=2.;actor.recovery=1.;actor.reveal=1.;
            if let Some(t)=g.mobility.targets.iter_mut().find(|t|t.entity==actor.entity){t.visible=true;t.lock=0.;t.airborne=0.;}
        }
        actor.reveal=(actor.reveal-dt).max(0.);
        let visible=actor.reveal>0.||g.nav.as_ref().is_none_or(|n|n.visible(g.pos,actor.pos));
        let detected=sweep&&oracle::detected(g.nav.as_deref(),g.pos,actor.pos);
        w.entity_mut(actor.entity).insert((oracle::Revealed(detected),if visible||detected{Visibility::Visible}else{Visibility::Hidden}));
        if g.nav.as_ref().is_none_or(|n|n.visible(actor.pos,g.pos)){actor.known=g.pos;}
        actor.next-=dt;actor.recovery=(actor.recovery-dt).max(0.);actor.repath=(actor.repath-dt).max(0.);let spell=SPELLS[actor.spell];
        let airborne=g.mobility.targets.iter().find(|t|t.entity==actor.entity).map_or(0.,|t|t.airborne);
        if actor.recovery<=0.&&airborne<=0.&&d.phase!=0&&!actor.hold_position{
            let range=(actor.pos-actor.known).with_y(0.).length();
            let can_cast=range>4.&&range<spell.range.min(12.5)&&visible&&g.nav.as_ref().is_none_or(|n|n.visible(actor.pos,actor.known));
            // Keep moving while waiting for the director. Only the actual cast
            // windup/recovery locks a caster in place. Reserve separate sectors
            // and destinations so everyone cannot collapse onto the same gap.
            if actor.repath<=0.&&(!can_cast||actor.path.is_empty()){
                actor.repath=1.3-d.tier as f32*0.08;
                let heading=index as f32/actor_count as f32*PI*2.+d.encounter_time*encounter_rules::flank_speed(d.tier);
                if let Some(n)=&g.nav{
                    if can_cast{reserved.push(actor.pos);}
                    if let Some(goal)=n.casting_position(actor.known,heading,&reserved){actor.path=n.path(actor.pos,goal);}
                    else if !can_cast{actor.path=n.path(actor.pos,actor.known);}
                }
            }
            if let Some(goal)=actor.path.front().copied(){let delta=(goal-actor.pos).with_y(0.);if delta.length()<0.08{actor.path.pop_front();}else{
                let separation=peers.iter().fold(Vec3::ZERO,|push,p|{let away=(actor.pos-*p).with_y(0.);let distance=away.length();push+away.normalize_or_zero()*(1.7-distance).max(0.)*2.});
                let velocity=(delta.normalize_or_zero()*3.3+separation).clamp_length_max(3.3);
                let next=actor.pos+velocity*dt;actor.pos=if let Some(n)=&g.nav{n.slide(actor.pos,next)}else{next};if let Some(mut tr)=w.get_mut::<Transform>(actor.entity){tr.translation=actor.pos;tr.rotation=Quat::from_rotation_y((-velocity.x).atan2(-velocity.z));}
            }}
            if let Some(mut c)=w.get_mut::<Caster>(actor.entity){c.casting=false;c.idle=if actor.path.is_empty(){spell.idle}else{spell.run};}
        }
        if let Some(target)=g.mobility.targets.iter_mut().find(|t|t.entity==actor.entity){target.pos=actor.pos;target.visible=visible||detected;}
        if let Some(mut tr)=w.get_mut::<Transform>(actor.entity){tr.translation=actor.pos+Vec3::Y*(airborne*PI).sin().max(0.)*1.5;}
    }
    arena::tick(w,g,&mut d,dt);
    tick_briar(w,g,&mut d,dt);
    d.next -= dt;
    d.marker_time -= dt;
    if d.marker_time <= 0. {
        w.entity_mut(d.marker).insert(Visibility::Hidden);
    }
    let player=[g.pos.x,g.pos.z];
    let pressure=|d:&Drill|d.threats.iter().filter(|t|!t.hit&&!t.cancelled&&(!t.released||dodge_rules::approaching(player,[t.pos.x,t.pos.z],[t.dir.x,t.dir.z],t.spell.width+0.45))).count();
    let limit=if d.enraged{8}else{challenge_rules::CONCURRENT[d.tier]};
    if d.next <= 0. && (d.phase==0||d.phase_remaining > 3.) && pressure(&d)<limit {
        let mut cast=false;
        let volley=encounter_rules::volley(d.tier,d.casts,d.encounter_time).max(if d.pattern==2{2}else{1});
        for _ in 0..volley{if pressure(&d)>=limit{break;}if !spawn(w,g,&mut d,0.){break;}cast=true;}
        let endless_pressure=if d.run_mode=="infinite"{infinite_rules::pressure(d.encounter_time)}else{1.};
        d.next = if cast{(encounter_rules::interval(d.tier,d.encounter_time,d.phase==0)/encounter_rules::pressure(d.enraged)/endless_pressure).max(0.08)}else{0.15};
    }
    for t in &mut d.threats {
        if t.cancelled{continue;}if t.resolved{t.age+=dt;continue;}
        t.delay -= dt;
        if t.fake && t.delay <= t.spell.windup*0.3 {
            t.cancelled=true;
            league_vfx::stop_bound(w,t.caster);
            continue;
        }
        if t.delay > 0. {
            continue;
        }
        if !t.released {
            t.released = true;
            g.events.push(if arena_rules::stationary(t.spell_index){format!("burst{}",t.spell_index)}else{format!("travel{}:{}",t.spell_index,t.id)});
            despawn(w, t.warning);
            if let Some(mut caster) = w.get_mut::<Caster>(t.caster) {
                caster.casting = false;
                if t.spell_index==10{caster.idle=3;}
            }
            if arena_rules::area(t.spell_index){
                league_vfx::stop_phase(w,t.spell.champ,t.spell.slot,"warning",t.entity);
                league_vfx::emit(w,t.spell.champ,t.spell.slot,"detonate",t.pos,t.dir,None,1.5);
            }else if t.spell_index==12{
                for (e,dir,_) in &t.rays{league_vfx::emit(w,t.spell.champ,t.spell.slot,"missile",t.pos,*dir,Some(*e),2.);}
            }else if t.spell_index==17{
                league_vfx::emit(w,t.spell.champ,t.spell.slot,"beam",t.pos,t.dir,None,1.5);
            }else{
                league_vfx::emit(w,t.spell.champ,t.spell.slot,"missile",t.pos,t.dir,Some(t.entity),16.);
            }
            if t.spell_index==3 {league_vfx::emit(w,0,3,"rocketChild",t.pos,t.dir,Some(t.entity),16.);}
        }
        t.age += dt;
        let old = t.pos;
        let speed = if t.spell_index==6{(15.+2.*t.age).min(21.)}else if t.spell_index==10{(3.3+t.age*3.1).min(9.5)}else{t.spell.speed};
        if !arena_rules::stationary(t.spell_index){t.pos += t.dir * speed * dt;}
        if t.spell_index==10{
            if g.nav.as_ref().is_some_and(|nav|!nav.line_clear(old,t.pos)){t.pos=old;t.hit=true;}
            if let Some(actor)=d.actors.iter_mut().find(|a|a.entity==t.caster){actor.pos=t.pos.with_y(g.nav.as_ref().map_or(old.y-1.,|nav|nav.height(t.pos)));}
            if let Some(mut tr)=w.get_mut::<Transform>(t.caster){tr.translation=t.pos.with_y(g.nav.as_ref().map_or(old.y-1.,|nav|nav.height(t.pos)));tr.rotation=Quat::from_rotation_y((-t.dir.x).atan2(-t.dir.z));}
        }
        if let Some(nav) = &g.nav {
            t.pos.y = nav.height(t.pos) + if arena_rules::area(t.spell_index){0.08}else{1.};
        }
        if let Some(mut tr) = w.get_mut::<Transform>(t.entity) {
            tr.translation = t.pos;
        }
        let mut collides=false;
        if t.spell_index==12{
            for (entity,dir,blocked) in &mut t.rays{
                if *blocked{continue;}
                let before=t.origin+*dir*speed*(t.age-dt).max(0.);let after=t.origin+*dir*speed*t.age;
                if training::blocked(g,before,after,t.spell.width){*blocked=true;league_vfx::stop_bound(w,*entity);continue;}
                if let Some(mut tr)=w.get_mut::<Transform>(*entity){tr.translation=after;}
                collides|=dodge_rules::swept_hit([d.previous.x,d.previous.z],[g.pos.x,g.pos.z],[before.x,before.z],[after.x,after.z],0.45+t.spell.width);
            }
            if t.rays.iter().all(|(_,_,blocked)|*blocked){t.blocked=true;t.hit=true;}
        }else if arena_rules::area(t.spell_index){
            t.resolved=true;collides=arena_rules::circle_hit([g.pos.x,g.pos.z],[t.pos.x,t.pos.z],t.spell.width+0.45);
        }else if t.spell_index==17{
            t.resolved=true;collides=arena_rules::beam_hit([g.pos.x,g.pos.z],[t.origin.x,t.origin.z],[t.dir.x,t.dir.z],t.spell.range,t.spell.width+0.45);
        }else{
            if !t.hit&&encounter_rules::windwall_blocks(t.spell_index)&&training::blocked(g,old,t.pos,t.spell.width){t.blocked=true;t.hit=true;}
            collides=dodge_rules::swept_hit([d.previous.x,d.previous.z],[g.pos.x,g.pos.z],[old.x,old.z],[t.pos.x,t.pos.z],0.45+t.spell.width);
        }
        if !t.hit && g.invul<=0. && d.hits<=d.hit_limit && collides
        {
            t.hit = true;
            d.hits += 1;

            if let Some(a)=d.arena_combat.as_mut(){a.hp=a.hp.saturating_sub(1);a.combo=0;g.invul=0.65;}
            d.streak = 0;
            g.hp = d.arena_combat.as_ref().map_or((d.hit_limit as f32 - d.hits as f32).max(0.),|a|a.hp as f32);
            g.hurt = 0.2;
            g.events.push("hurt".into());
            g.events.push(format!("impact{}:{}",t.spell_index,t.id));
            d.last = format!("Hit by {}", t.spell.name);
            if t.spell_index==9{
                let marker=art::root(w,g.pos+Vec3::Y*0.08);
                league_vfx::emit(w,16,3,"mark",g.pos+Vec3::Y*0.08,t.dir,Some(marker),3.);
                league_vfx::emit(w,16,3,"targetMark",g.pos+Vec3::Y,t.dir,Some(marker),3.);
                if let Some(actor)=d.actors.iter_mut().find(|a|a.entity==t.caster){actor.recovery=1000.;actor.path.clear();}
                d.pursuits.push(BriarPursuit{caster:t.caster,marker,age:0.,launched:false,flight:0.,duration:0.5});
            }else if t.spell_index==13{training::hook_pull(w,g,t.origin-Vec3::Y);}
            else if t.spell_index==12{g.mobility.control.slow(0.3,2.);}
            else if t.spell_index==14{g.mobility.control.slow(if (g.pos-t.pos).with_y(0.).length()<1.{0.6}else{0.25},2.5);}
            else{training::apply_control(w,g,t.spell_index,(t.pos-t.origin).with_y(0.).length());}
            // Lux/Ashe use a victim-bound impact; Morgana also has a bind field.
            if ![4,6].contains(&t.spell_index){league_vfx::emit(
                w,
                t.spell.champ,
                t.spell.slot,
                if t.spell_index==8 {"tornadoImpact"}else{"impact"},
                g.pos + Vec3::Y,
                t.dir,
                None,
                0.,
            );}

        }
    }
    let mut cleared_dodges=0;
    for t in &mut d.threats {
        if let Some(a)=d.arena_combat.as_mut(){
            if t.released&&!t.hit&&!t.blocked&&!t.cancelled&&!arena_rules::stationary(t.spell_index)&&t.spell_index!=12 {
                let from=d.previous-old_projectile(t,dt);let to=g.pos-t.pos;
                let delta=to-from;let ratio=(-from.dot(delta)/delta.length_squared().max(0.00001)).clamp(0.,1.);
                t.closest=t.closest.min((from+delta*ratio).with_y(0.).length());
            }
            if t.released&&!t.hit&&!t.cancelled&&!t.blocked&&!t.near_counted&&(g.pos-t.pos).dot(t.dir)< -(t.spell.width+0.45)&&arena_rules::near_miss(t.closest,t.spell.width+0.45){
                t.near_counted=true;a.near+=1;a.combo+=1;d.score+=(100.*arena_rules::multiplier(a.combo,a.hard,a.max_hp)) as u32;d.last=format!("Close dodge · ×{:.2}",arena_rules::multiplier(a.combo,a.hard,a.max_hp));
            }
        }
        if t.released && t.eligible && !t.cancelled && !t.hit && !t.blocked && !t.milestone_counted && (t.resolved||(g.pos-t.pos).dot(t.dir)< -(t.spell.width+0.45)) {
            t.milestone_counted=true;d.milestones.record(g.time);t.eligible=false;cleared_dodges+=1;
        }
    }
    for _ in 0..cleared_dodges{credit_dodge(g,&mut d,true);}
    let mut i = 0;
    while i < d.threats.len() {
        if d.threats[i].resolved&&d.threats[i].age>0.4 || d.threats[i].cancelled || d.threats[i].hit&&!d.threats[i].resolved || d.threats[i].pos.distance(d.threats[i].origin) > d.threats[i].spell.range || d.threats[i].age>16. {
            let t = d.threats.swap_remove(i);
            if t.spell_index==10 {if let Some(actor)=d.actors.iter_mut().find(|a|a.entity==t.caster){actor.recovery=0.6;}if let Some(mut caster)=w.get_mut::<Caster>(t.caster){caster.clip=2;caster.idle=0;caster.casting=true;}league_vfx::emit(w,17,3,"impact",t.pos,t.dir,None,0.6);}
            if (!t.hit || t.blocked) && !t.cancelled && t.eligible {
                credit_dodge(g,&mut d,!t.blocked);
            }
            for (e,_,_) in &t.rays{league_vfx::stop_bound(w,*e);despawn(w,*e);}
            league_vfx::stop_bound(w, t.entity);
            despawn(w, t.entity);
            g.events.push(format!("stop:{}",t.id));
            league_vfx::emit(w,t.spell.champ,t.spell.slot,"expire",t.pos,t.dir,None,0.4);
            despawn(w, t.warning);
        } else {
            i += 1;
        }
    }
    for f in &mut g.fx {
        f.life -= dt;
    }
    let mut i = 0;
    while i < g.fx.len() {
        if g.fx[i].life <= 0. {
            let f = g.fx.swap_remove(i);
            despawn(w, f.entity);
        } else {
            i += 1;
        }
    }
    if d.arena_combat.as_ref().is_some_and(|a|a.hp>0)&&g.mode!=4&&d.encounter_time>=(d.achievements.sequence+1) as f32*30. {
        complete_checkpoint(g,&mut d,true,false);
    }
    if d.arena_combat.as_ref().is_some_and(|a|a.hp==0){
        d.reason="No health remaining".into();g.mode=4;g.moving=false;g.target=None;g.path.clear();g.events.push("death".into());
    } else if let Some(reason)=dodge_rules::hit_failure(d.hits,d.hit_limit) {
        d.reason=reason;
        d.passed=false;
        g.mode = 4;
        g.moving = false;
        g.events.push("death".into());
    } else if d.arena_combat.is_none() && g.mode!=4 && d.phase==1 && d.outside==0. && d.phase_remaining<=0. && d.pursuits.is_empty() {
        if d.run_mode=="infinite"{
            // Resolve existing flight before changing rosters; no hits or cooldowns reset.
            if pressure(&d)>0{d.previous=g.pos;g.drill=Some(d);return;}
            clear_encounter(w,g,&mut d);d.completed_legs+=1;d.tier=infinite_rules::tier(d.tier,infinite_rules::WAVE_SECONDS);
            d.difficulty=if d.tier==0{0}else if d.tier>=8{3}else if d.tier>=5{2}else{1};
            d.phase_remaining=infinite_rules::WAVE_SECONDS;d.next=1.2;
            g.message=format!("Wave {} · {} pressure",d.completed_legs+1,challenge_rules::TIERS[d.tier]);
            d.previous=g.pos;g.drill=Some(d);return;
        }
        // Global missiles may still be visible far beyond the player at a
        // checkpoint. Credit those already passed before clearing the scene.
        let mut resolved=0;
        for t in &mut d.threats {
            if t.eligible&&!t.hit&&!t.cancelled&&t.released&&!dodge_rules::approaching([g.pos.x,g.pos.z],[t.pos.x,t.pos.z],[t.dir.x,t.dir.z],t.spell.width+0.45){t.eligible=false;resolved+=1;}
        }
        for _ in 0..resolved{credit_dodge(g,&mut d,true);}
        if d.run_mode!="practice" {
            d.completed_legs+=1;
            d.encounter_time=d.encounter_time.max(g.duration/3.*d.completed_legs as f32);
            if !challenge_rules::final_location(d.completed_legs) {
                complete_checkpoint(g,&mut d,true,false);
                next_location(w,g,&mut d);
                d.previous=g.pos;g.drill=Some(d);return;
            }
        }
        d.passed=challenge_rules::pass(d.tier,d.hits,d.dodged,d.reached,d.run_mode=="practice"||challenge_rules::final_location(d.completed_legs));
        let passed=d.passed;
        complete_checkpoint(g,&mut d,passed,true);
        if !d.passed{d.reason=if d.hits+d.dodged<challenge_rules::minimum_threats(d.tier){"Not enough qualified threats completed".into()}else{"Dodge-rate target not reached".into()};}
        g.mode=if d.passed{5}else{4};
        g.moving = false;
        g.events.push("win".into());
    }
    d.previous = g.pos;
    g.drill = Some(d);
}
fn credit_dodge(g:&mut Game,d:&mut Drill,physical_dodge:bool){
 d.dodged+=1;d.streak+=1;d.best=d.best.max(d.streak);
 let xp=if physical_dodge&&!d.review{xp_rules::reward((g.pos-d.bonus_center).with_y(0.).length(),d.phase==1&&d.outside==0.)}else{0};
 d.xp=d.xp.saturating_add(xp);
 let reward=100+10*d.streak.min(20)+(xp.saturating_sub(10))*5;
 d.score+=d.arena_combat.as_ref().map_or(reward,|a|(reward as f32*arena_rules::multiplier(a.combo,a.hard,a.max_hp)) as u32);
 if xp>0{g.events.push(format!("xp:{}",xp));}g.events.push("dodge".into());
}
fn clear_encounter(w:&mut World,g:&mut Game,d:&mut Drill){
    for p in d.pursuits.drain(..){league_vfx::stop_bound(w,p.marker);despawn(w,p.marker);}
    for t in d.threats.drain(..){for (e,_,_) in t.rays{league_vfx::stop_bound(w,e);despawn(w,e);}league_vfx::stop_bound(w,t.entity);despawn(w,t.entity);despawn(w,t.warning);g.events.push(format!("stop:{}",t.id));}
    for actor in d.actors.drain(..){league_vfx::stop_bound(w,actor.entity);despawn(w,actor.entity);}
    g.mobility.targets.clear();
}
fn tick_briar(w:&mut World,g:&mut Game,d:&mut Drill,dt:f32){
 let mut i=0;
 while i<d.pursuits.len(){
  let p=&mut d.pursuits[i];p.age+=dt;
  if let Some(mut tr)=w.get_mut::<Transform>(p.marker){tr.translation=g.pos+Vec3::Y*0.08;}
  let Some(actor)=d.actors.iter_mut().find(|a|a.entity==p.caster)else{let p=d.pursuits.swap_remove(i);despawn(w,p.marker);continue;};
  actor.recovery=1000.;actor.path.clear();
  if p.age<briar_rules::WINDUP{i+=1;continue;}
  let dir=(g.pos-actor.pos).with_y(0.).normalize_or_zero();
  if !p.launched{p.launched=true;p.duration=((g.pos-actor.pos).with_y(0.).length()/briar_rules::SPEED).max(0.15);
   w.entity_mut(actor.entity).insert(Caster{clip:3,idle:0,casting:true});
   league_vfx::emit(w,16,3,"lunge",actor.pos+Vec3::Y,dir,Some(actor.entity),3.);
  }
  p.flight+=dt;
  let (point,landed)=briar_rules::step([actor.pos.x,actor.pos.z],[g.pos.x,g.pos.z],dt);
  actor.pos.x=point[0];actor.pos.z=point[1];actor.pos.y=g.nav.as_ref().map_or(g.pos.y,|n|n.height(actor.pos));
  let lift=(PI*(p.flight/p.duration).clamp(0.,1.)).sin()*2.5;
  w.entity_mut(actor.entity).insert(Visibility::Visible);
  if let Some(mut tr)=w.get_mut::<Transform>(actor.entity){tr.translation=actor.pos+Vec3::Y*lift;tr.rotation=Quat::from_rotation_y((-dir.x).atan2(-dir.z));}
  if let Some(target)=g.mobility.targets.iter_mut().find(|t|t.entity==actor.entity){target.pos=actor.pos;target.visible=true;}
  if landed{
   if let Some(nav)=&g.nav{nav.snap(&mut actor.pos);}
   if let Some(mut tr)=w.get_mut::<Transform>(actor.entity){tr.translation=actor.pos;}
   actor.recovery=0.65;actor.next=actor.next.max(1.);actor.known=g.pos;
   w.entity_mut(actor.entity).insert(Caster{clip:4,idle:0,casting:true});
   league_vfx::stop_phase(w,16,3,"lunge",actor.entity);
   league_vfx::emit(w,16,3,"landing",g.pos+Vec3::Y*0.08,dir,None,0.);
   if g.invul<=0.{g.mobility.fear_origin=actor.pos-dir*0.1;training::apply_control(w,g,9,0.);}
   let p=d.pursuits.swap_remove(i);league_vfx::stop_bound(w,p.marker);despawn(w,p.marker);
  }else{i+=1;}
 }
}
fn spawn_ambushes(w:&mut World,g:&mut Game,d:&mut Drill){
    let Some(nav)=g.nav.as_ref()else{return;};
    let mut route=vec![g.pos];route.extend(nav.path(g.pos,d.objective));
    let length: f32=route.windows(2).map(|p|(p[1]-p[0]).with_y(0.).length()).sum();
    let roster:Vec<_>=encounter_rules::encounter_roster(if d.enraged{10}else{d.tier},d.challenge_stage).into_iter().filter(|s|![9,10].contains(s)).collect();let count=if d.enraged{(12usize).saturating_sub(d.actors.len())}else{encounter_rules::ambush_count(d.tier)};
    let mut occupied:Vec<_>=d.actors.iter().map(|a|a.pos).collect();
    for i in 0..count{
        let mut remaining=length*(0.2+0.6*(i as f32+0.5)/count as f32);let mut anchor=g.pos;
        for pair in route.windows(2){let distance=(pair[1]-pair[0]).with_y(0.).length();if remaining<=distance{anchor=pair[0].lerp(pair[1],remaining/distance.max(0.001));break;}remaining-=distance;anchor=pair[1];}
        let Some(pos)=(if g.arena==0{nav.brush_ambush_position(&route,anchor,&occupied)}else{nav.casting_position(anchor,if i%2==0{0.5}else{PI+0.5},&occupied)})else{continue;};
        occupied.push(pos);
        let index=if d.enraged{encounter_rules::SIEGE_SPELLS[i%3]}else{roster[(i+d.challenge_stage)%roster.len()]};let spell=SPELLS[index];
        let entity=art::root(w,pos);if let Some(model)=w.get_resource::<ModelBank>().and_then(|b|b.loaded[spell.model].clone()){attach_model(w,entity,model,spell.scale);}
        w.entity_mut(entity).insert(Caster{clip:spell.clip,idle:spell.idle,casting:false});
        d.actors.push(Actor{hp:3.,respawn:0.,entity,pos,path:Default::default(),spell:index,next:1.5+i as f32*0.6,recovery:0.,known:pos,repath:0.,hold_position:true,reveal:0.});
        g.mobility.targets.push(training::ChampionTarget{entity,pos,lock:0.,airborne:0.,visible:false,damage:0.});
    }
}
fn next_location(w:&mut World,g:&mut Game,d:&mut Drill){
    clear_encounter(w,g,d);
    d.challenge_stage=d.completed_legs;d.phase=0;d.enraged=false;d.reached=false;d.outside=0.;d.next=1.5;
    let point=challenge_rules::objective(d.challenge_stage,g.arena);d.objective=Vec3::new(point[0],0.,point[1]);
    let mut length=(d.objective-g.pos).with_y(0.).length();
    if let Some(nav)=&g.nav{nav.snap(&mut d.objective);let route=nav.path(g.pos,d.objective);if route.is_empty()&&length>3.{d.reason="Next objective route unavailable".into();g.mode=4;return;}let mut previous=g.pos;length=0.;for point in route{length+=(point-previous).with_y(0.).length();previous=point;}}
    d.phase_remaining=(length/training::base_speed(g.player)*1.8+12.).max(15.);
    d.route=g.nav.as_ref().map_or(vec![g.pos,d.objective],|n|std::iter::once(g.pos).chain(n.path(g.pos,d.objective)).collect());
    spawn_ambushes(w,g,d);
    d.bonus_center=d.objective;
    if let Some(mut tr)=w.get_mut::<Transform>(d.ring){tr.translation=d.objective+Vec3::Y*0.05;}
    g.target=None;g.path.clear();g.velocity=Vec3::ZERO;g.moving=false;
    g.message=format!("Continue to {} — watch for ambushes along the route",challenge_rules::location(d.challenge_stage,g.arena));
}
pub fn review_route(w:&mut World,g:&mut Game,stage:usize){
    if g.arena!=0{return;}
    let Some(mut d)=g.drill.take()else{return;};
    d.run_mode="review".into();d.review=true;d.review_spell=None;d.completed_legs=stage;
    if stage==2 {let p=challenge_rules::objective(1,g.arena);g.pos=Vec3::new(p[0],0.,p[1]);if let Some(nav)=&g.nav{nav.snap(&mut g.pos);}}
    next_location(w,g,&mut d);g.camera_focus=g.pos;g.drill=Some(d);
}
// Explicit visual QA only; fixtures remain marked non-awarding in every state.
pub fn review_fixture(w:&mut World,g:&mut Game,fixture:u8){
 let Some(mut d)=g.drill.take()else{return;};clear_encounter(w,g,&mut d);d.review=true;d.phase=1;d.review_spell=None;d.next=1000.;d.phase_remaining=60.;
 let p=challenge_rules::objective(0,g.arena);d.objective=Vec3::new(p[0],0.,p[1]);
 if fixture==8{d.run_mode="review".into();d.next=0.;g.pos=d.objective;d.reached=true;d.phase_remaining=challenge_rules::TIMES[d.tier]/3.;}
 else if fixture==7{
  g.pos=d.objective;d.run_mode="practice".into();
  let target=g.nav.as_ref().and_then(|n|{(0..16).find_map(|i|{let a=i as f32*PI/8.;let mut p=g.pos+Vec3::new(a.cos(),0.,a.sin())*4.;p.y=n.height(p);n.line_clear(g.pos,p).then_some(p)})}).unwrap_or(g.pos+Vec3::X*4.);
  let spell=SPELLS[1];let entity=art::root(w,target);if let Some(model)=w.get_resource::<ModelBank>().and_then(|b|b.loaded[spell.model].clone()){attach_model(w,entity,model,spell.scale);}
  w.entity_mut(entity).insert(Caster{clip:spell.clip,idle:spell.idle,casting:false});d.actors.push(Actor{hp:3.,respawn:0.,entity,pos:target,path:Default::default(),spell:1,next:1000.,recovery:1000.,known:g.pos,repath:1000.,hold_position:true,reveal:1000.});g.mobility.targets.push(training::ChampionTarget{entity,pos:target,lock:0.,airborne:0.,visible:true,damage:0.});g.aim=Some(target);
 }else if fixture==2{
  g.pos=Vec3::new(-0.2610498,0.43791,5.0775585);g.aim=Some(g.pos+Vec3::new(-0.9238795,0.,0.3826834)*10.);d.run_mode="practice".into();
 }else if (fixture==3||fixture==4)&&g.arena==0{
  if let Some(nav)=g.nav.as_ref(){
   let seed=navigation::Navigation::MID_BRUSH_SEEDS[(fixture-3)as usize];let mut target=Vec3::new(seed[0],0.,seed[1]);target.y=nav.height(target);d.objective=target;
   for turn in 0..32{let angle=turn as f32/32.*PI*2.;let mut from=target+Vec3::new(angle.cos(),0.,angle.sin())*6.;from.y=nav.height(from);
    if !nav.in_brush(from)&&nav.line_clear(from,target)&&!nav.visible(from,target){g.pos=from;let spell=SPELLS[1];let entity=art::root(w,target);if let Some(model)=w.get_resource::<ModelBank>().and_then(|b|b.loaded[spell.model].clone()){attach_model(w,entity,model,spell.scale);}w.entity_mut(entity).insert(Caster{clip:spell.clip,idle:spell.idle,casting:false});d.actors.push(Actor{hp:3.,respawn:0.,entity,pos:target,path:Default::default(),spell:1,next:1000.,recovery:1000.,known:from,repath:1000.,hold_position:true,reveal:0.});g.mobility.targets.push(training::ChampionTarget{entity,pos:target,lock:0.,airborne:0.,visible:false,damage:0.});break;}
   }
  }
  d.run_mode="practice".into();
 }else{g.pos=d.objective;d.run_mode="review".into();d.reached=true;}
 if let Some(nav)=&g.nav{nav.snap(&mut g.pos);nav.snap(&mut d.objective);}
 if fixture==5||fixture==6||fixture==7{d.mobility_review=fixture;d.run_mode="practice".into();g.level=6;g.rank=training_rules::ranks(g.player,6);}
 if let Some(hero)=g.hero.as_ref(){if let Some(mut transform)=w.get_mut::<Transform>(hero.root){transform.translation=g.pos;}}d.center=g.pos;d.previous=g.pos;d.route=vec![g.pos,d.objective];g.camera_focus=g.pos;g.target=None;g.path.clear();g.velocity=Vec3::ZERO;if (fixture==3||fixture==4)&&g.arena==0{g.target=Some(d.objective);if let Some(nav)=&g.nav{g.path=nav.path(g.pos,d.objective);}}if fixture==5||fixture==6{let target=constrain(g,g.pos+Vec3::new(9.,0.,-9.));g.target=Some(target);g.aim=Some(target);if let Some(nav)=&g.nav{g.path=nav.path(g.pos,target);}}g.drill=Some(d);
}
fn complete_checkpoint(g:&Game,d:&mut Drill,valid:bool,full_run:bool){
    if d.review||!matches!(d.run_mode.as_str(),"release"|"release-preview"|"arena"){return;}
    d.achievements.complete(achievement_rules::Totals{seconds:d.encounter_time,hits:d.hits,dodged:d.dodged,usage:g.mobility.achievement_usage},valid,full_run);
}
pub fn state(w:&World,g: &Game) -> serde_json::Value {
    g.drill.as_ref().map(|d|{
        let mut state=json!({"oracleRemaining":d.sweeper.remaining,"oracleUsed":d.sweeper.used,"casters":d.actors.iter().filter(|a|g.nav.as_ref().is_none_or(|n|n.visible(g.pos,a.pos))).map(|a|[a.pos.x,a.pos.z]).collect::<Vec<_>>(),"enraged":d.enraged,"pressure":encounter_rules::pressure(d.enraged),"visualReview":d.review,"threats":d.threats.iter().filter(|t|t.released).map(|t|json!({"id":t.id,"age":t.age,"spell":t.spell_index,"pos":[t.pos.x,t.pos.z],"radius":t.spell.width,"direction":[t.dir.x,t.dir.z]})).collect::<Vec<_>>(),"runMode":d.run_mode,"tier":d.tier,"tierName":challenge_rules::TIERS[d.tier],"challengeStage":d.challenge_stage,"hitLimit":d.hit_limit,"fatalHit":false,"cleanDodges":d.milestones.clean,"jukeWindows":d.milestones.jukes,"completedLocations":d.completed_legs,"location":challenge_rules::location(d.challenge_stage,g.arena),"arena":g.arena,"rateTarget":challenge_rules::RATES[d.tier],"minimumThreats":challenge_rules::minimum_threats(d.tier),"objective":[d.objective.x,d.objective.z],"phase":d.phase,"remaining":d.phase_remaining,"encounterTime":d.encounter_time,"reached":d.reached,"passed":d.passed,"reason":d.reason,"outside":d.outside,"difficulty":d.difficulty,"pattern":d.pattern,"dodged":d.dodged,"hits":d.hits,"streak":d.streak,"best":d.best,"score":d.score,"casts":d.casts,"last":d.last,"flashUses":d.flash_uses,"next":d.next,"stage":training_rules::stage(g.time),"guides":training_rules::guides(d.difficulty)});
        state["achievementCheckpoints"]=json!(d.achievements.checkpoints.iter().map(|c|json!({"sequence":c.sequence,"seconds":c.seconds,"hits":c.hits,"dodged":c.dodged,"abilities":c.abilities,"summoners":c.summoners,"totalAbilities":c.total_abilities,"totalSummoners":c.total_summoners,"totalHits":c.total_hits,"totalDodged":c.total_dodged,"fullRun":c.full_run,"valid":c.valid})).collect::<Vec<_>>());
        state["xp"]=json!(d.xp);
        state["xpZone"]=json!({"center":[d.bonus_center.x,d.bonus_center.z],"radius":xp_rules::RADIUS,"reward":xp_rules::reward((g.pos-d.bonus_center).with_y(0.).length(),d.phase==1&&d.outside==0.)});
        state["ambushers"]=json!(d.actors.iter().filter(|a|a.hold_position).count());
        state["brushAmbushers"]=json!(d.actors.iter().filter(|a|a.hold_position&&g.nav.as_ref().is_some_and(|n|n.in_brush(a.pos))).count());
        state["combat"]=arena::state(w,g,d);
        state["wave"]=json!(d.completed_legs+1);
        state["mobilityReview"]=json!(d.mobility_review);
        state["briarTime"]=json!(d.pursuits.first().map_or(briar_rules::FEAR_SECONDS-g.mobility.control.fear,|p|if p.launched{p.flight}else{p.age}));
        state["briarPhase"]=json!(if d.pursuits.iter().any(|p|p.launched){"lunging"}else if !d.pursuits.is_empty(){"marked"}else if g.mobility.control.fear>0.{"feared"}else{"idle"});
        state
    }).unwrap_or(serde_json::Value::Null)
}
