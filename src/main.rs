mod art;
mod environment;
mod rules;
mod vfx;
include!("combat.rs");
include!("models.rs");
use art::{Art, Model};
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::pbr::{DistanceFog, FogFalloff};
use bevy::prelude::*;
use serde::Deserialize;
use serde_json::json;
use std::f32::consts::PI;
use wasm_bindgen::prelude::*;
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace=window,js_name=arcaneInput)]
    fn input_json() -> String;
    #[wasm_bindgen(js_namespace=window,js_name=arcaneState)]
    fn send_state(s: &str);
}
#[derive(Default, Deserialize)]
#[serde(default)]
struct Input {
    cmd: String,
    arg: i32,
    champ: usize,
    zone: usize,
    build: usize,
    duration: f32,
    mx: f32,
    mz: f32,
    yaw: f32,
    pitch: f32,
    aim: Option<[f32; 2]>,
    zoom: f32,
    auto: bool,
    target: Option<[f32; 2]>,
    aspect: f32,
    quality: u32,
}
struct Enemy {
    model: Model,
    pos: Vec3,
    hp: f32,
    max: f32,
    kind: usize,
    boss: bool,
    cd: f32,
    slow: f32,
    stun: f32,
    hits: u32,
    shred: f32,
}
struct Shot {
    entity: Entity,
    pos: Vec3,
    vel: Vec3,
    life: f32,
    age: f32,
    raw: f32,
    magic: bool,
    radius: f32,
    pierce: bool,
    enemy: bool,
    returning: bool,
    hits: Vec<Entity>,
    stun: f32,
    color: usize,
}
struct Field {
    entity: Entity,
    pos: Vec3,
    r: f32,
    life: f32,
    delay: f32,
    tick: f32,
    damage: f32,
    magic: bool,
    kind: u8,
    stun: f32,
}
struct Gem {
    entity: Entity,
    pos: Vec3,
    xp: u32,
}
struct Fx {
    entity: Entity,
    pos: Vec3,
    life: f32,
    max: f32,
}
struct Number {
    pos: Vec3,
    life: f32,
    text: String,
    magic: bool,
}
#[derive(Resource)]
struct Game {
    mode: u8,
    champ: usize,
    zone: usize,
    build: usize,
    stage: Option<Entity>,
    hero: Option<Model>,
    camera: Option<Entity>,
    pos: Vec3,
    dir: Vec3,
    target: Option<Vec3>,
    obstacles: Vec<(Vec2, f32)>,
    enemies: Vec<Enemy>,
    shots: Vec<Shot>,
    fields: Vec<Field>,
    gems: Vec<Gem>,
    fx: Vec<Fx>,
    numbers: Vec<Number>,
    time: f32,
    clock: f32,
    spawn: f32,
    ui: f32,
    duration: f32,
    hp: f32,
    mana: f32,
    shield: f32,
    level: u32,
    xp: u32,
    kills: u32,
    gold: u32,
    rank: [u32; 4],
    cd: [f32; 6],
    attack: f32,
    attack_count: u32,
    bonuses: [u32; 7],
    inventory: Vec<u32>,
    stats: rules::Stats,
    choices: Vec<usize>,
    boss_spawned: bool,
    excited: f32,
    buff: f32,
    invul: f32,
    hurt: f32,
    rocket: bool,
    hammer: bool,
    empowered: bool,
    history: Vec<(f32, Vec3, f32)>,
    seed: u32,
    events: Vec<String>,
    message: String,
    model_ready: bool,
    visual_champ: usize,
    moving: bool,
    attacking: bool,
    cast_timer: f32,
    cast_clip: usize,
    cast_dir: Vec3,
    anim_serial: u32,
    aim: Option<Vec3>,
}
impl Default for Game {
    fn default() -> Self {
        Self {
            mode: 0,
            champ: 0,
            zone: 1,
            build: 1,
            stage: None,
            hero: None,
            camera: None,
            pos: Vec3::ZERO,
            dir: Vec3::NEG_Z,
            target: None,
            obstacles: vec![],
            enemies: vec![],
            shots: vec![],
            fields: vec![],
            gems: vec![],
            fx: vec![],
            numbers: vec![],
            time: 0.,
            clock: 0.,
            spawn: 0.,
            ui: 0.,
            duration: 180.,
            hp: 650.,
            mana: 400.,
            shield: 0.,
            level: 1,
            xp: 0,
            kills: 0,
            gold: 100,
            rank: [1, 1, 1, 0],
            cd: [0.; 6],
            attack: 0.,
            attack_count: 0,
            bonuses: [0; 7],
            inventory: vec![],
            stats: rules::Stats::default(),
            choices: vec![],
            boss_spawned: false,
            excited: 0.,
            buff: 0.,
            invul: 0.,
            hurt: 0.,
            rocket: false,
            hammer: false,
            empowered: false,
            history: vec![],
            seed: 65712,
            events: vec![],
            message: String::new(),
            model_ready: false,
            visual_champ: usize::MAX,
            moving: false,
            attacking: false,
            cast_timer: 0.,
            cast_clip: 0,
            cast_dir: Vec3::NEG_Z,
            anim_serial: 0,
            aim: None,
        }
    }
}
impl Game {
    fn rand(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        self.seed as f32 / u32::MAX as f32
    }
    fn need(&self) -> u32 {
        5 + self.level * 4
    }
    fn recompute(&mut self) {
        let old = self.stats.hp;
        self.stats = rules::stats(
            self.champ,
            self.build,
            self.level,
            &self.inventory,
            &self.bonuses,
        );
        self.hp = (self.hp + (self.stats.hp - old).max(0.)).min(self.stats.hp);
    }
    fn nearest(&self) -> Option<usize> {
        self.enemies
            .iter()
            .enumerate()
            .filter(|(_, e)| e.hp > 0.)
            .min_by(|(_, a), (_, b)| {
                a.pos
                    .distance_squared(self.pos)
                    .total_cmp(&b.pos.distance_squared(self.pos))
            })
            .map(|(i, _)| i)
    }
}
fn main() {
    App::new()
        .insert_resource(ClearColor(Color::srgb(0.025, 0.055, 0.07)))
        .insert_resource(GlobalAmbientLight {
            color: Color::srgb(0.55, 0.72, 0.85),
            brightness: 320.,
            ..default()
        })
        .add_plugins(DefaultPlugins.set(AssetPlugin { meta_check: bevy::asset::AssetMetaCheck::Never, ..default() }).set(WindowPlugin {
            primary_window: Some(Window {
                title: "Arcane Survivors".into(),
                canvas: Some("#game".into()),
                fit_canvas_to_parent: true,
                prevent_default_event_handling: true,
                ..default()
            }),
            ..default()
        }))
        .init_resource::<Game>()
        .add_systems(Startup, setup)
        .add_systems(Update, (tick, update_models, vfx::update).chain())
        .run();
}
fn setup(w: &mut World) {
    art::setup(w);
    vfx::setup(w);
    let cam = w
        .spawn((
            Camera3d::default(),
            Tonemapping::TonyMcMapface,
            Transform::from_xyz(7., 7., 11.).looking_at(Vec3::Y, Vec3::Y),
            DistanceFog {
                color: Color::srgb(0.035, 0.09, 0.1),
                falloff: FogFalloff::Linear {
                    start: 24.,
                    end: 80.,
                },
                ..default()
            },
            Msaa::Sample4,
        ))
        .id();
    w.resource_mut::<Game>().camera = Some(cam);
    w.spawn((
        DirectionalLight {
            illuminance: 5500.,
            color: Color::srgb(0.78, 0.88, 1.),
            shadows_enabled: true,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -1.1, -0.6, 0.)),
    ));
    let mut g = w.remove_resource::<Game>().unwrap();
    reset(w, &mut g, 0, 1, 1, false, 180.);
    w.insert_resource(g);
}
fn despawn(w: &mut World, e: Entity) {
    if let Ok(en) = w.get_entity_mut(e) {
        en.despawn();
    }
}
fn clear(w: &mut World, g: &mut Game) {
    vfx::clear(w);
    if let Some(e) = g.stage.take() {
        despawn(w, e);
    }
    if let Some(h) = g.hero.take() {
        despawn(w, h.root);
    }
    for e in g.enemies.drain(..) {
        despawn(w, e.model.root);
    }
    for s in g.shots.drain(..) {
        despawn(w, s.entity);
    }
    for f in g.fields.drain(..) {
        despawn(w, f.entity);
    }
    for x in g.gems.drain(..) {
        despawn(w, x.entity);
    }
    for x in g.fx.drain(..) {
        despawn(w, x.entity);
    }
    let lights: Vec<Entity> = w
        .query_filtered::<Entity, With<art::DistrictLight>>()
        .iter(w)
        .collect();
    for e in lights {
        despawn(w, e);
    }
    g.numbers.clear();
}
fn reset(
    w: &mut World,
    g: &mut Game,
    champ: usize,
    zone: usize,
    build: usize,
    play: bool,
    duration: f32,
) {
    clear(w, g);
    let (cam, clock) = (g.camera, g.clock);
    *g = Game::default();
    g.camera = cam;
    g.clock = clock;
    g.champ = champ.min(5);
    g.zone = zone.min(4);
    g.build = build.min(3);
    g.duration = if duration < 100. { 60. } else { 180. };
    g.mode = if play { 1 } else { 0 };
    if g.champ == 4 {
        g.rank[3] = 1;
        g.hammer = true;
    }
    g.recompute();
    g.hp = g.stats.hp;
    let a = w.resource::<Art>().clone();
    let (stage, obs) = art::arena(w, &a, g.zone);
    g.stage = Some(stage);
    g.obstacles = obs;
    g.hero = Some(art::person(w, &a, g.champ, false, 0));
    if let Some(c) = cam {
        if let Some(mut f) = w.get_mut::<DistanceFog>(c) {
            f.color = match g.zone {
                0 => Color::srgb(0.15, 0.24, 0.3),
                2 => Color::srgb(0.08, 0.025, 0.13),
                3 => Color::srgb(0.04, 0.13, 0.09),
                4 => Color::srgb(0.04, 0.11, 0.18),
                _ => Color::srgb(0.025, 0.09, 0.075),
            };
        }
    }
    if play {
        g.message = "Survive until the district boss arrives.".into();
        g.events.push("start".into());
    }
}
fn tick(w: &mut World) {
    let dt = w.resource::<Time>().delta_secs().min(0.05);
    let a = w.resource::<Art>().clone();
    let mut g = w.remove_resource::<Game>().unwrap();
    g.clock += dt;
    let inp: Input = serde_json::from_str(&input_json()).unwrap_or_default();
    match inp.cmd.as_str() {
        "select" => {
            if g.mode == 0 {
                reset(
                    w,
                    &mut g,
                    inp.champ,
                    inp.zone,
                    inp.build,
                    false,
                    inp.duration,
                );
            }
        }
        "start" => reset(
            w,
            &mut g,
            inp.champ,
            inp.zone,
            inp.build,
            true,
            inp.duration,
        ),
        "menu" => {
            let (c, z, b, d) = (g.champ, g.zone, g.build, g.duration);
            reset(w, &mut g, c, z, b, false, d);
        }
        "pause" => {
            if g.mode == 1 {
                g.mode = 3;
            } else if g.mode == 3 {
                g.mode = 1;
            }
        }
        "pick" => {
            if g.mode == 2 && inp.arg >= 0 && (inp.arg as usize) < g.choices.len() {
                let pick = g.choices[inp.arg as usize];
                if pick < 4 {
                    g.rank[pick] += 1;
                } else {
                    g.bonuses[pick - 4] += 1;
                }
                g.recompute();
                g.hp = (g.hp + g.stats.hp * 0.12).min(g.stats.hp);
                g.mana = (g.mana + 70.).min(400.);
                g.mode = 1;
                g.choices.clear();
                g.events.push("upgrade".into());
            }
        }
        "buy" => {
            let id = inp.arg as u32;
            if (g.mode == 3 || g.mode == 2) && rules::can_buy(&g.inventory, g.gold, id) {
                g.gold -= rules::price(id);
                g.inventory.push(id);
                g.recompute();
                g.events.push("buy".into());
            }
        }
        "sell" => {
            if g.mode == 3 && inp.arg >= 0 && (inp.arg as usize) < g.inventory.len() {
                let id = g.inventory.remove(inp.arg as usize);
                g.gold += rules::price(id) * 3 / 5;
                g.recompute();
            }
        }
        _ => {}
    }
    if g.mode == 1 {
        g.time += dt;
        g.spawn -= dt;
        g.attack -= dt;
        g.cast_timer = (g.cast_timer - dt).max(0.);
        g.attacking = g.attack > 0.15;
        g.excited = (g.excited - dt).max(0.);
        g.buff = (g.buff - dt).max(0.);
        g.invul = (g.invul - dt).max(0.);
        g.hurt = (g.hurt - dt).max(0.);
        g.shield = (g.shield - dt * 5.).max(0.);
        g.mana = (g.mana + dt * 8.).min(400.);
        if g.inventory.contains(&3083) && g.hurt <= 0. {
            g.hp = (g.hp + g.stats.hp * dt * 0.018).min(g.stats.hp);
        }
        for c in &mut g.cd {
            *c = (*c - dt).max(0.);
        }
        if let Some(t) = inp.target {
            if let Some(cam) = g.camera.and_then(|c| w.get::<Transform>(c)) {
                let d = cam.rotation
                    * Vec3::new(t[0] * inp.aspect.max(0.4) * 0.4142, t[1] * 0.4142, -1.);
                if d.y < -0.05 {
                    g.target = Some(cam.translation + d * (-cam.translation.y / d.y));
                }
            }
        }
        if let (Some(t), Some(cam)) = (inp.aim, g.camera.and_then(|c| w.get::<Transform>(c))) {
            let d =
                cam.rotation * Vec3::new(t[0] * inp.aspect.max(0.4) * 0.4142, t[1] * 0.4142, -1.);
            if d.y < -0.05 {
                g.aim = Some(cam.translation + d * (-cam.translation.y / d.y));
            }
        }
        let mut mv = Vec3::new(inp.mx, 0., inp.mz);
        if mv.length_squared() > 0.01 {
            g.target = None;
            mv = Quat::from_rotation_y(inp.yaw) * mv.normalize_or_zero();
        } else if let Some(t) = g.target {
            let d = t - g.pos;
            if d.length() < 0.35 {
                g.target = None;
            } else {
                mv = d.normalize_or_zero();
            }
        }
        g.moving = mv.length_squared() > 0.01;
        if g.moving {
            g.dir = mv;
            let speed = g.stats.speed * if g.excited > 0. { 1.4 } else { 1. };
            g.pos += mv * speed * dt;
            let obs = g.obstacles.clone();
            resolve(&mut g.pos, &obs);
        }
        g.history.push((g.time, g.pos, g.hp));
        while g.history.first().is_some_and(|p| g.time - p.0 > 4.2) {
            g.history.remove(0);
        }
        if inp.cmd == "cast" {
            cast(w, &a, &mut g, inp.arg.clamp(0, 5) as usize, true);
        }
        if inp.auto && g.nearest().is_some() {
            for k in 0..4 {
                if (g.champ == 0 && k == 0) || (g.champ == 1 && k == 1) || (g.champ == 4 && k == 3)
                {
                    continue;
                }
                if g.cd[k] <= 0. && g.rank[k] > 0 {
                    cast(w, &a, &mut g, k, false);
                }
            }
        }
        if g.spawn <= 0. && g.enemies.len() < 85 {
            let wave = 1 + (g.time / 35.) as usize;
            for _ in 0..wave.min(4) {
                spawn_enemy(w, &a, &mut g, false);
            }
            g.spawn = (1.3 - g.time * 0.003).max(0.4);
        }
        if g.time >= g.duration && !g.boss_spawned {
            g.boss_spawned = true;
            spawn_enemy(w, &a, &mut g, true);
            g.message = "DISTRICT BOSS — defeat it to escape".into();
            g.events.push("boss".into());
        }
        if g.attack <= 0. {
            if let Some(i) = g.nearest() {
                let pos = g.enemies[i].pos;
                let range = if g.champ == 1 || g.champ == 2 || (g.champ == 4 && g.hammer) {
                    3.1
                } else {
                    17.
                };
                if pos.distance(g.pos) < range {
                    if g.cast_timer <= 0. {
                        g.cast_timer = 0.38;
                        g.cast_clip = if g.champ == 4 && !g.hammer { 5 } else { 0 };
                        g.cast_dir = (pos - g.pos).normalize_or_zero();
                        g.anim_serial += 1;
                    }
                    let mut dmg = g.stats.ad;
                    g.attack_count += 1;
                    let critical = g.rand() < g.stats.crit;
                    if critical {
                        dmg *= if g.inventory.contains(&3031) {
                            2.1
                        } else {
                            1.75
                        };
                    }
                    if g.champ == 3 && (g.attack_count % 6 == 0 || g.enemies[i].stun > 0.) {
                        dmg *= 1.9;
                    }
                    if g.empowered {
                        dmg += if g.champ == 2 || g.champ == 5 {
                            50. + g.stats.ap * 0.6
                        } else {
                            g.stats.ad * 0.6
                        };
                        g.empowered = false;
                    }
                    if g.champ == 0 && g.rocket && g.mana > 3. {
                        g.mana -= 3.;
                        dmg *= 1.15;
                    }
                    let atk = g.pos + Vec3::Y * 1.2;
                    if range < 4. {
                        hit(&mut g, i, dmg, false, 0.);
                        pulse(w, &a, &mut g, pos, 1.3, if critical { 5 } else { 2 }, 0.22);
                    } else {
                        let dir = (pos + Vec3::Y - atk).normalize_or_zero();
                        let r = if g.champ == 0 && g.rocket { 2.2 } else { 0. };
                        let magic = g.champ == 5;
                        shot(
                            w,
                            &a,
                            &mut g,
                            atk,
                            dir * 24.,
                            dmg,
                            magic,
                            if magic { 2 } else { 5 },
                            r,
                            false,
                            false,
                            false,
                            0.,
                        );
                    }
                    g.attack = 0.72
                        / (g.stats.attack_speed
                            * if g.excited > 0. { 1.6 } else { 1. }
                            * if g.champ == 4 && g.buff > 0. { 2.4 } else { 1. }
                            * if g.champ == 0 && !g.rocket { 1.35 } else { 1. });
                    g.attacking = true;
                }
            }
        }
        update_combat(w, &a, &mut g, dt);
        if g.inventory.contains(&3068) && ((g.time * 2.) as u32 != ((g.time - dt) * 2.) as u32) {
            let (pos, dmg) = (g.pos, 12. + g.stats.hp * 0.012);
            aoe(&mut g, pos, 3.2, dmg, true, 0.);
        }
        if g.mode == 1 && g.xp >= g.need() {
            g.xp -= g.need();
            g.level += 1;
            if g.level == 6 {
                g.rank[3] = 1;
            }
            g.recompute();
            g.mode = 2;
            let mut pool: Vec<usize> = (0..4)
                .filter(|i| g.rank[*i] < 5 && (*i < 3 || g.level >= 6))
                .collect();
            pool.extend(4..11);
            let mut choices = vec![];
            for _ in 0..3 {
                let i = (g.rand() * pool.len() as f32) as usize;
                choices.push(pool.remove(i.min(pool.len() - 1)));
            }
            g.choices = choices;
            g.events.push("level".into());
        }
        if g.hp <= 0. {
            g.hp = 0.;
            g.mode = 4;
            g.events.push("death".into());
        }
    }
    if let Some(h) = &g.hero {
        if let Some(mut tr) = w.get_mut::<Transform>(h.root) {
            tr.translation = g.pos;
            tr.rotation = Quat::from_rotation_y(if g.mode == 0 {
                PI + 0.3 + (g.clock * 0.22).sin() * 0.18
            } else {
                {
                    let d = if g.cast_timer > 0. { g.cast_dir } else { g.dir };
                    (-d.x).atan2(-d.z)
                }
            });
        }
        art::animate(
            w,
            h,
            g.clock,
            g.moving && g.mode == 1,
            g.attacking && g.mode == 1,
        );
    }
    update_camera(w, &mut g, &inp, dt);
    g.ui -= dt;
    if g.ui <= 0. {
        g.ui = 0.1;
        publish(w, &mut g);
    }
    w.insert_resource(g);
}
fn resolve(pos: &mut Vec3, obs: &[(Vec2, f32)]) {
    pos.x = pos.x.clamp(-32., 32.);
    pos.z = pos.z.clamp(-32., 32.);
    for (o, r) in obs {
        let d = Vec2::new(pos.x, pos.z) - *o;
        let l = d.length();
        if l < r + 0.55 && l > 0.001 {
            let p = *o + d / l * (r + 0.55);
            pos.x = p.x;
            pos.z = p.y;
        }
    }
    let radius = Vec2::new(pos.x, pos.z).length();
    if radius > 29. {
        pos.x *= 29. / radius;
        pos.z *= 29. / radius;
    }
    pos.y = 0.;
}
fn shot(
    w: &mut World,
    a: &Art,
    g: &mut Game,
    pos: Vec3,
    vel: Vec3,
    raw: f32,
    magic: bool,
    color: usize,
    radius: f32,
    pierce: bool,
    enemy: bool,
    returning: bool,
    stun: f32,
) {
    let e = art::root(w, pos);
    let direction = vel.normalize_or_zero();
    if radius > 0. && g.champ == 0 && !enemy {
        art::mesh(
            w,
            a,
            e,
            2,
            11,
            Vec3::ZERO,
            Vec3::new(0.24, 1.1, 0.24),
            Quat::from_rotation_arc(Vec3::Y, direction),
        );
        art::mesh(
            w,
            a,
            e,
            3,
            12,
            direction * 0.5,
            Vec3::new(0.3, 0.45, 0.3),
            Quat::from_rotation_arc(Vec3::Y, direction),
        );
    } else if returning {
        art::mesh(w, a, e, 4, 4, Vec3::ZERO, Vec3::splat(0.8), Quat::IDENTITY);
    } else {
        art::mesh(
            w,
            a,
            e,
            1,
            color,
            Vec3::ZERO,
            Vec3::new(
                if enemy { 0.13 } else { 0.08 },
                0.08,
                if pierce { 1.8 } else { 0.8 },
            ),
            Quat::from_rotation_arc(Vec3::Z, direction),
        );
    }
    if !enemy {
        vfx::particle(
            w,
            pos,
            Vec3::ZERO,
            9,
            color,
            Vec2::splat(0.8),
            Vec2::splat(0.05),
            0.12,
            false,
        );
    }
    g.shots.push(Shot {
        entity: e,
        pos,
        vel,
        raw,
        magic,
        color,
        radius,
        pierce,
        enemy,
        returning,
        stun,
        life: if enemy { 4. } else { 2. },
        age: 0.,
        hits: vec![],
    });
}
fn pulse(w: &mut World, _a: &Art, _g: &mut Game, pos: Vec3, r: f32, color: usize, _life: f32) {
    vfx::burst(w, pos, r, color);
}
fn field(
    w: &mut World,
    a: &Art,
    g: &mut Game,
    pos: Vec3,
    r: f32,
    life: f32,
    delay: f32,
    damage: f32,
    magic: bool,
    kind: u8,
    stun: f32,
    color: usize,
) {
    let e = art::root(w, pos + Vec3::Y * 0.08);
    vfx::decal(w, e, r, color, kind);
    if kind == 1 {
        for x in [-0.25, 0.25] {
            art::mesh(
                w,
                a,
                e,
                3,
                1,
                Vec3::new(x, 0.2, 0.),
                Vec3::new(0.3, 0.4, 0.6),
                Quat::from_rotation_z(x * 2.),
            );
        }
    }
    g.fields.push(Field {
        entity: e,
        pos,
        r,
        life,
        delay,
        tick: 0.,
        damage,
        magic,
        kind,
        stun,
    });
}
fn aoe(g: &mut Game, pos: Vec3, r: f32, raw: f32, magic: bool, stun: f32) {
    let ids: Vec<usize> = g
        .enemies
        .iter()
        .enumerate()
        .filter(|(_, e)| e.pos.distance(pos) < r + 0.65)
        .map(|(i, _)| i)
        .collect();
    for i in ids {
        hit(g, i, raw, magic, stun);
    }
}
fn hit(g: &mut Game, i: usize, raw: f32, magic: bool, stun: f32) {
    if i >= g.enemies.len() {
        return;
    }
    let e = &mut g.enemies[i];
    if e.hp <= 0. {
        return;
    }
    let armor = (if e.boss {
        65.
    } else if e.kind == 2 {
        45.
    } else {
        18.
    }) * (if e.shred > 0. { 0.7 } else { 1. });
    let mut d = rules::damage(
        raw,
        magic,
        armor,
        if e.kind == 3 { 45. } else { 22. },
        &g.stats,
        g.inventory.contains(&3036) || g.inventory.contains(&6694),
    );
    if magic && g.inventory.contains(&4645) && e.hp / e.max < 0.4 {
        d *= 1.2;
    }
    e.hits += 1;
    if g.champ == 1 && e.hits % 3 == 0 {
        d += e.max * 0.04;
        e.shred = 4.;
        g.shield = g.shield.max(g.stats.hp * 0.06);
    }
    if g.champ == 2 && e.hits % 3 == 0 {
        d += 25. + g.stats.ap * 0.65;
        g.excited = 1.2;
    }
    e.hp -= d;
    e.stun = e.stun.max(stun);
    e.slow = e
        .slow
        .max(if g.inventory.contains(&6694) { 1.5 } else { 0. });
    g.numbers.push(Number {
        pos: e.pos + Vec3::Y * 2.5,
        life: 0.9,
        text: format!("{}", d as u32),
        magic,
    });
    if g.numbers.len() > 35 {
        g.numbers.remove(0);
    }
    if !magic {
        g.hp = (g.hp + d * g.stats.lifesteal).min(g.stats.hp);
    }
}
fn hurt(g: &mut Game, raw: f32, magic: bool) {
    if g.invul > 0. {
        return;
    }
    let resist = if magic { g.stats.mr } else { g.stats.armor };
    let mut d = raw * 100. / (100. + resist);
    let absorbed = d.min(g.shield);
    g.shield -= absorbed;
    d -= absorbed;
    g.hp -= d;
    g.hurt = 4.;
    g.events.push("hurt".into());
}
