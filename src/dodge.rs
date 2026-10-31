use super::*;
pub const CENTER: Vec3 = Vec3::new(0.239, 0.533, 0.078);
pub const RADIUS: f32 = 7.8;
pub fn center(g:&Game)->Vec3{if g.arena==0{CENTER}else{Vec3::new(-19.715886,if g.arena==1{-1.84242}else{-1.84715},-19.56009)}}
pub fn radius(g:&Game)->f32{if g.arena==0{RADIUS}else{6.8}}
pub const CAMERA_YAW: f32 = -std::f32::consts::FRAC_PI_2;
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
}
const SPELLS: [Spell; 4] = [
    Spell {
        champ: 0,
        slot: 1,
        clip: 3,
        name: "Jinx · Zap!",
        speed: 33.,
        width: 0.30,
        windup: 0.6,
    },
    Spell {
        champ: 3,
        slot: 0,
        clip: 3,
        name: "Caitlyn · Piltover Peacemaker",
        speed: 22.,
        width: 0.45,
        windup: 0.625,
    },
    Spell {
        champ: 4,
        slot: 0,
        clip: 8,
        name: "Jayce · Shock Blast",
        speed: 14.5,
        width: 0.40,
        windup: 0.35,
    },
    Spell {
        champ: 0,
        slot: 3,
        clip: 5,
        name: "Jinx · Super Mega Death Rocket!",
        speed: 17.,
        width: 0.65,
        windup: 0.6,
    },
];
struct Threat {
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
}
pub struct Drill {
    pub difficulty: usize,
    pub pattern: usize,
    pub dodged: u32,
    pub hits: u32,
    pub streak: u32,
    pub best: u32,
    pub score: u32,
    pub casts: u32,
    pub last: String,
    pub next: f32,
    pub flash_uses: u32,
    threats: Vec<Threat>,
    ring: Entity,
    marker: Entity,
    marker_time: f32,
    center: Vec3,
    pub previous: Vec3,
}
pub fn ready(w: &World) -> bool {
    [0, 3, 4].into_iter().all(|c| {
        league_vfx::ready(w, c)
            && w.get_resource::<ModelBank>()
                .is_some_and(|b| b.loaded[c].is_some())
    })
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
    g.duration = inp.duration.clamp(30., 180.);
    g.stats.speed = 3.5;
    g.stats.hp = 5.;
    g.hp = 5.;
    g.gold = 0;
    training::start(w,g,inp);
    g.pos = center(g);
    if let Some(nav) = &g.nav {
        nav.snap(&mut g.pos);
    }
    let boundary = ring(w, g.pos, radius(g), Color::srgba(0.3, 0.84, 0.84, 0.32));
    let marker = ring(w, g.pos, 0.28, Color::srgba(0.28, 1., 0.52, 0.9));
    w.entity_mut(marker).insert(Visibility::Hidden);
    g.drill = Some(Drill {
        difficulty: inp.difficulty.min(3),
        pattern: inp.pattern.min(2),
        dodged: 0,
        hits: 0,
        streak: 0,
        best: 0,
        score: 0,
        casts: 0,
        last: "Get ready".into(),
        next: 2.,
        flash_uses: 0,
        threats: vec![],
        ring: boundary,
        marker,
        marker_time: 0.,
        center: g.pos,
        previous: g.pos,
    });
    g.message = "Right-click to dodge. Hold right mouse to steer. F: Flash · S: stop.".into();
}
pub fn clear(w: &mut World, g: &mut Game) {
    training::clear(w,g);
    if let Some(d) = g.drill.take() {
        for t in d.threats {
            despawn(w, t.entity);
            despawn(w, t.caster);
            despawn(w, t.warning);
        }
        despawn(w, d.ring);
        despawn(w, d.marker);
    }
}
pub fn constrain(g: &Game, p: Vec3) -> Vec3 {
    let d = (p - center(g)).with_y(0.);
    if d.length() > radius(g) {
        center(g) + d.normalize_or_zero() * radius(g)
    } else {
        p
    }
}
pub fn click(w: &mut World, g: &mut Game, target: Vec3) {
    if let Some(d) = &mut g.drill {
        d.marker_time = 0.4;
        if let Some(mut tr) = w.get_mut::<Transform>(d.marker) {
            tr.translation = target + Vec3::Y * 0.07;
        }
        w.entity_mut(d.marker).insert(Visibility::Visible);
    }
}
pub fn flash(w: &mut World, _a: &Art, g: &mut Game) {
    if g.cd[5] > 0. {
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
fn spawn(w: &mut World, g: &mut Game, d: &mut Drill, offset: f32) {
    let index = if d.pattern == 0 {
        0
    } else {
        (d.casts as usize) % 4
    };
    let spell = SPELLS[index];
    let angle = g.rand() * PI * 2. + offset;
    let mut origin = d.center + Vec3::new(angle.cos(), 0., angle.sin()) * 11.;
    if let Some(nav) = &g.nav {
        nav.snap(&mut origin);
    }
    let prediction = if d.difficulty >= 2 {
        g.velocity * 0.12
    } else {
        Vec3::ZERO
    };
    let dir = (g.pos + prediction - origin).with_y(0.).normalize_or_zero();
    let caster = art::root(w, origin);
    if let Some(mut tr) = w.get_mut::<Transform>(caster) {
        tr.rotation = Quat::from_rotation_y((-dir.x).atan2(-dir.z));
    }
    let model = w
        .get_resource::<ModelBank>()
        .and_then(|b| b.loaded[spell.champ].clone());
    if let Some(model) = model {
        attach_model(
            w,
            caster,
            model,
            [0.0102, 0.0105, 0.011, 0.0102, 0.01, 0.009][spell.champ],
        );
    }
    w.entity_mut(caster).insert(Caster {
        clip: spell.clip,
        idle: if spell.champ == 4 { 6 } else { 1 },
        casting: true,
    });
    let pos = origin + Vec3::Y;
    let entity = art::root(w, pos);
    w.entity_mut(entity).insert(
        Transform::from_translation(pos).with_rotation(Quat::from_rotation_arc(Vec3::Y, dir)),
    );
    let length = 26.;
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
    let middle = origin + dir * length * 0.5;
    let warning = w
        .spawn((
            Mesh3d(mesh),
            MeshMaterial3d(mat),
            Transform::from_translation(Vec3::new(middle.x, d.center.y + 0.08, middle.z))
                .with_rotation(
                    Quat::from_rotation_y((-dir.x).atan2(-dir.z)) * Quat::from_rotation_x(-PI / 2.),
                ),
            if training_rules::guides(d.difficulty){Visibility::Visible}else{Visibility::Hidden},
        ))
        .id();
    let windup = spell.windup;
    let fake = training_rules::fake_cast(d.difficulty,g.rand());
    g.events.push(format!("spell{index}"));
    league_vfx::emit(
        w,
        spell.champ,
        spell.slot,
        "cast",
        pos,
        dir,
        Some(caster),
        windup,
    );
    d.threats.push(Threat {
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
        fake, cancelled:false, blocked:false,
    });
    d.casts += 1;
    d.last = spell.name.into();
}
pub fn tick(w: &mut World, a: &Art, g: &mut Game, dt: f32) {
    let Some(mut d) = g.drill.take() else { return };
    d.next -= dt;
    d.marker_time -= dt;
    if d.marker_time <= 0. {
        w.entity_mut(d.marker).insert(Visibility::Hidden);
    }
    if d.next <= 0. && g.time < g.duration - 2.5 {
        spawn(w, g, &mut d, 0.);
        if d.pattern == 2 || (d.difficulty>=2 && training_rules::stage(g.time)>=8 && d.casts%3==0) {
            spawn(w, g, &mut d, PI);
        }
        d.next = training_rules::interval(d.difficulty,training_rules::stage(g.time));
    }
    for t in &mut d.threats {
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
            despawn(w, t.warning);
            if let Some(mut caster) = w.get_mut::<Caster>(t.caster) {
                caster.casting = false;
            }
            league_vfx::emit(
                w,
                t.spell.champ,
                t.spell.slot,
                "missile",
                t.pos,
                t.dir,
                Some(t.entity),
                3.,
            );
        }
        t.age += dt;
        let old = t.pos;
        let speed = t.spell.speed;
        t.pos += t.dir * speed * dt;
        if let Some(nav) = &g.nav {
            t.pos.y = nav.height(t.pos) + 1.;
        }
        if let Some(mut tr) = w.get_mut::<Transform>(t.entity) {
            tr.translation = t.pos;
        }
        if !t.hit && training::blocked(g,old,t.pos,t.spell.width) {t.blocked=true;t.hit=true;}
        if !t.hit && g.invul<=0.
            && d.hits < 5
            && dodge_rules::swept_hit(
                [d.previous.x, d.previous.z],
                [g.pos.x, g.pos.z],
                [old.x, old.z],
                [t.pos.x, t.pos.z],
                0.45 + t.spell.width,
            )
        {
            t.hit = true;
            d.hits += 1;
            d.streak = 0;
            g.hp = (5. - d.hits as f32).max(0.);
            g.hurt = 0.2;
            g.events.push("hurt".into());
            d.last = format!("Hit by {}", t.spell.name);
            league_vfx::emit(
                w,
                t.spell.champ,
                t.spell.slot,
                "impact",
                g.pos + Vec3::Y,
                t.dir,
                None,
                0.,
            );
            pulse(w, a, g, g.pos, 0.7, 8, 0.2);
        }
    }
    let mut i = 0;
    while i < d.threats.len() {
        if d.threats[i].cancelled || d.threats[i].hit || d.threats[i].pos.distance(d.threats[i].origin) > 27. {
            let t = d.threats.swap_remove(i);
            if !t.hit && !t.cancelled {
                d.dodged += 1;
                d.streak += 1;
                d.best = d.best.max(d.streak);
                d.score += 100 + 10 * d.streak.min(20);
                g.events.push("dodge".into());
            }
            league_vfx::stop_bound(w, t.entity);
            despawn(w, t.entity);
            despawn(w, t.caster);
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
    if d.hits >= 5 {
        g.mode = 4;
        g.moving = false;
        g.events.push("death".into());
    } else if g.time >= g.duration {
        g.mode = 5;
        g.moving = false;
        g.events.push("win".into());
    }
    d.previous = g.pos;
    g.drill = Some(d);
}
pub fn state(g: &Game) -> serde_json::Value {
    g.drill.as_ref().map(|d|json!({"difficulty":d.difficulty,"pattern":d.pattern,"dodged":d.dodged,"hits":d.hits,"streak":d.streak,"best":d.best,"score":d.score,"casts":d.casts,"last":d.last,"flashUses":d.flash_uses,"next":d.next,"stage":training_rules::stage(g.time),"guides":training_rules::guides(d.difficulty)})).unwrap_or(serde_json::Value::Null)
}
