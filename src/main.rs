mod art;
mod render_quality;
mod dodge;
mod arena_rules;
mod achievement_rules;
mod xp_rules;
mod dodge_rules;
mod challenge_rules;
mod training;
mod training_rules;
mod infinite_rules;
mod rewind_rules;
mod environment;
mod league_vfx;
mod vfx_material;
mod rift;
mod streaming_rules;
mod navigation;
mod view_rules;
mod projectile_visuals;
mod windwall_rules;
mod encounter_rules;
mod control_rules;
mod boundary_rules;
mod oracle;
mod oracle_rules;
mod vfx_curves;
mod briar_rules;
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
    preview_center: [f32;2],
    auto: bool,
    audio_ready:Option<bool>,
    target: Option<[f32; 2]>,
    aspect: f32,
    quality: u32,
    progress: Option<Progress>,
    world_target: Option<[f32; 2]>,
    training: bool,
    difficulty: usize,
    pattern: usize,
    champion_level: u32,
    progression: bool,
    arena: usize,
    review_speed: Option<f32>,
    review_spell: Option<usize>,
    review_layer: u8,
    review_route: usize,
    review_fixture:u8,
    camera_locked: bool,
    camera_hold: bool,
    champion_highlight: bool,
    camera_pan: [f32;2],
    camera_point: Option<[f32;2]>,
    run_mode: String,
    arena_hp:u32,
    tier: usize,
    challenge_stage: usize,
    earned_rank: usize,
    seed: u32,
}
#[derive(Default, Deserialize)]
#[serde(default)]
struct Progress {
    level: u32,
    xp: u32,
    gold: u32,
    kills: u32,
    items: Vec<u32>,
    ranks: [u32; 4],
    bonuses: [u32; 7],
    explored: u32,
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
    champ: usize,
    spell: usize,
    target: Option<Entity>,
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
    player: usize,
    arena: usize,
    mobility: training::Mobility,
    drill: Option<dodge::Drill>,
    mode: u8,
    champ: usize,
    zone: usize,
    build: usize,
    stage: Option<Entity>,
    hero: Option<Model>,
    camera: Option<Entity>,
    camera_focus: Vec3,
    resume_remaining: f32,
    pos: Vec3,
    dir: Vec3,
    target: Option<Vec3>,
    obstacles: Vec<(Vec2, f32)>,
    nav: Option<std::sync::Arc<rift::Navigation>>,
    path: std::collections::VecDeque<Vec3>,
    flow: Vec<u32>,
    flow_tick: f32,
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
    cast_basic: bool,
    velocity: Vec3,
    attack_windup: Option<(f32, Entity)>,
    dash: Option<Dash>,
    spell_slot: usize,
    cast_clip: usize,
    cast_dir: Vec3,
    anim_serial: u32,
    aim: Option<Vec3>,
    expedition: bool,
    explored: u32,
    effect_events: Vec<(usize, usize, Vec3)>,
}
impl Default for Game {
    fn default() -> Self {
        Self {
            drill: None,
            player: 0,
            arena: 0,
            mobility: training::Mobility::default(),
            mode: 0,
            champ: 0,
            zone: 1,
            build: 1,
            stage: None,
            hero: None,
            camera: None,
            camera_focus: Vec3::ZERO,
            resume_remaining: 0.,
            pos: Vec3::ZERO,
            dir: Vec3::NEG_Z,
            target: None,
            obstacles: vec![],
            nav: None,
            path: std::collections::VecDeque::new(),
            flow: vec![],
            flow_tick: 0.,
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
            cast_basic: false,
            velocity: Vec3::ZERO,
            attack_windup: None,
            dash: None,
            spell_slot: 4,
            cast_clip: 0,
            cast_dir: Vec3::NEG_Z,
            anim_serial: 0,
            aim: None,
            expedition: false,
            explored: 0,
            effect_events: vec![],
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
            color: Color::srgb(0.74, 0.81, 0.89),
            brightness: 340.,
            ..default()
        })
        .add_plugins(
            DefaultPlugins
                .set(AssetPlugin {
                    meta_check: bevy::asset::AssetMetaCheck::Never,
                    ..default()
                })
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Reflex Diff".into(),
                        canvas: Some("#game".into()),
                        fit_canvas_to_parent: true,
                        prevent_default_event_handling: true,
                        ..default()
                    }),
                    ..default()
                }),
        )
        .add_plugins(MaterialPlugin::<vfx_material::VfxMaterial>::default())
        .insert_resource(Time::<Fixed>::from_hz(60.))
        .insert_resource(Time::<Virtual>::from_max_delta(std::time::Duration::from_millis(100)))
        .init_resource::<Game>()
        .add_systems(Startup, setup)
        .add_systems(FixedUpdate, tick)
        .add_systems(
            Update,
            (
                update_models,
                render_quality::update_contacts,
                oracle::update_materials,
                oracle::animate_device,
                vfx::update,
                league_vfx::update,
                rift::animate,
            )
                .chain(),
        )
        .run();
}
fn setup(w: &mut World) {
    art::setup(w);
    render_quality::setup(w);
    vfx::setup(w);
    league_vfx::setup(w);
    rift::setup(w);
    oracle::setup(w);
    let cam = w
        .spawn((
            Camera3d::default(),
            Tonemapping::TonyMcMapface,
            bevy::render::view::ColorGrading {
                global: bevy::render::view::ColorGradingGlobal { exposure: 0.18, ..default() },
                ..default()
            },
            bevy::post_process::bloom::Bloom {
                intensity: 0.09,
                ..bevy::post_process::bloom::Bloom::NATURAL
            },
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
            color: Color::srgb(1., 0.94, 0.84),
            shadows_enabled: true,
            ..default()
        },
        bevy::light::CascadeShadowConfigBuilder {
            num_cascades: 2,
            first_cascade_far_bound: 24.,
            maximum_distance: 75.,
            overlap_proportion: 0.15,
            ..default()
        }.build(),
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -1.1, -0.6, 0.)),
    ));
    let mut g = w.remove_resource::<Game>().unwrap();
    let initial:Input=serde_json::from_str(&input_json()).unwrap_or_default();
    reset(w, &mut g, initial.champ, 5, 1, false, 180., initial.arena);
    w.insert_resource(g);
}
fn despawn(w: &mut World, e: Entity) {
    if let Ok(en) = w.get_entity_mut(e) {
        en.despawn();
    }
}
fn clear(w: &mut World, g: &mut Game) {
    vfx::clear(w);
    league_vfx::clear(w);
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
    arena: usize,
) {
    // The Rift is static across champion switches/retries. Keeping its loaded
    // scene avoids rebuilding thousands of entities at the start of every run.
    // Changing arenas still disposes the previous world through clear().
    let reusable_stage = if g.zone == 5 && zone.min(5) == 5 && g.arena == arena.min(1) {
        g.stage.take()
    } else { None };
    dodge::clear(w, g);
    clear(w, g);
    let (cam, clock) = (g.camera, g.clock);
    *g = Game::default();
    g.camera = cam;
    g.clock = clock;
    g.champ = champ.min(5);
    g.player = champ.min(11);
    g.arena=arena.min(1);
    rift::select(w,g.arena);
    training::preview(g);
    g.zone = zone.min(5);
    g.build = build.min(3);
    g.duration = if duration < 100. { 60. } else { 180. };
    g.expedition = duration == 0. && g.zone == 5;
    if g.expedition {
        g.duration = 180.;
        g.explored = 1;
    }
    g.mode = if play { 1 } else { 0 };
    if g.champ == 4 {
        g.rank[3] = 1;
        g.hammer = true;
    }
    g.recompute();
    g.hp = g.stats.hp;
    let a = w.resource::<Art>().clone();
    let (stage, obs) = if g.zone == 5 {
        g.nav = Some(w.resource::<rift::Rift>().nav.clone());
        g.pos = if play && g.expedition {
            Vec3::new(-62.76, 0.93, -62.92)
        } else if !play && g.arena == 0 {
            // Lobby only: paved blue-side approach, original towers behind the champion.
            Vec3::new(-31., 0., -33.)
        } else {
            dodge::center(g)
        };
        g.nav.as_ref().unwrap().snap(&mut g.pos);
        (reusable_stage.unwrap_or_else(|| rift::spawn(w)), vec![])
    } else {
        art::arena(w, &a, g.zone)
    };
    g.camera_focus=g.pos;
    g.stage = Some(stage);
    g.obstacles = obs;
    g.hero = Some(art::person(w, &a, g.champ, false, 0));
    // Never render the legacy block placeholder while the original GLB loads.
    w.entity_mut(g.hero.as_ref().unwrap().root).insert(Visibility::Hidden);
    w.resource_mut::<ClearColor>().0 = if !play && g.zone == 5 {
        Color::srgb(0.035, 0.075, 0.135)
    } else if g.zone == 5 {
        Color::srgb(0.14, 0.23, 0.28)
    } else {
        Color::srgb(0.025, 0.055, 0.07)
    };
    if let Some(c) = cam {
        if let Some(mut f) = w.get_mut::<DistanceFog>(c) {
            f.color = match g.zone {
                0 => Color::srgb(0.15, 0.24, 0.3),
                2 => Color::srgb(0.08, 0.025, 0.13),
                3 => Color::srgb(0.04, 0.13, 0.09),
                4 => Color::srgb(0.04, 0.11, 0.18),
                5 => Color::srgb(0.14, 0.23, 0.28),
                _ => Color::srgb(0.025, 0.09, 0.075),
            };
            f.falloff = if g.zone == 5 {
                FogFalloff::Linear {
                    start: 45.,
                    end: 170.,
                }
            } else {
                FogFalloff::Linear {
                    start: 24.,
                    end: 80.,
                }
            };
            if !play && g.zone == 5 {
                f.color = Color::srgb(0.045, 0.095, 0.17);
                f.falloff = FogFalloff::Linear { start: 20., end: 105. };
            }
        }
    }
    if play {
        g.message = "Survive until the district boss arrives.".into();
        g.events.push("start".into());
    }
}
fn tick(w: &mut World) {
    let dt = w.resource::<Time<Fixed>>().delta_secs();
    let a = w.resource::<Art>().clone();
    let mut g = w.remove_resource::<Game>().unwrap();
    g.clock += dt;
    let inp: Input = serde_json::from_str(&input_json()).unwrap_or_default();
    w.insert_resource(dodge::AssetDemand{tier:inp.tier.min(10),arena:inp.run_mode=="arena",review:if inp.run_mode=="practice"{inp.review_spell}else{None},fixture:if inp.run_mode=="practice"{inp.review_fixture}else{0}});
    if let Some(speed)=inp.review_speed.filter(|v|v.is_finite()) {
        w.resource_mut::<Time<Virtual>>().set_relative_speed(speed.clamp(0.1,1.));
    }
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
                    inp.arena,
                );
            }
        }
        "review_timeout" => {if let Some(d)=g.drill.as_mut(){if d.review&&d.phase==0{d.phase_remaining=0.;}}}
        "start" => {
            reset(
                w,
                &mut g,
                inp.champ,
                inp.zone,
                inp.build,
                true,
                inp.duration,
                if inp.run_mode=="arena"{1}else{inp.arena},
            );
            if inp.training {
                dodge::start(w, &mut g, &inp);
                if inp.run_mode=="practice"&&(1..=2).contains(&inp.review_route){dodge::review_route(w,&mut g,inp.review_route);}
                if inp.run_mode=="practice"&&inp.review_fixture>0{dodge::review_fixture(w,&mut g,inp.review_fixture);}
            }
            if g.expedition {
                if let Some(p) = inp.progress.as_ref() {
                    g.level = p.level.clamp(1, 50);
                    g.xp = p.xp.min(1000);
                    g.gold = p.gold.min(1000000);
                    g.kills = p.kills.min(100000);
                    g.inventory = p
                        .items
                        .iter()
                        .copied()
                        .filter(|i| rules::ITEM_IDS.contains(i))
                        .take(6)
                        .collect();
                    g.rank = p.ranks.map(|x| x.min(5));
                    for k in 0..3 {
                        g.rank[k] = g.rank[k].max(1);
                    }
                    if g.level >= 6 || g.champ == 4 {
                        g.rank[3] = g.rank[3].max(1);
                    }
                    g.bonuses = p.bonuses.map(|x| x.min(100));
                    g.explored = p.explored & 15;
                    g.recompute();
                    g.hp = g.stats.hp;
                }
            }
        }
        "recall" | "respawn" => {
            if g.expedition && (g.mode == 1 || g.mode == 3 || g.mode == 4) {
                for e in g.enemies.drain(..) {
                    despawn(w, e.model.root);
                }
                for s in g.shots.drain(..) {
                    despawn(w, s.entity);
                }
                for f in g.fields.drain(..) {
                    despawn(w, f.entity);
                }
                league_vfx::clear(w);
                g.mode = 1;
                g.hp = g.stats.hp;
                g.mana = 400.;
                g.pos = Vec3::new(-62.76, 0.93, -62.92);
                if let Some(nav) = &g.nav {
                    nav.snap(&mut g.pos);
                }
                g.target = None;
                g.path.clear();
                g.velocity = Vec3::ZERO;
                g.dash = None;
                g.attack_windup = None;
                dodge::arena::stop(&mut g);
                g.cast_timer = 0.;
                g.invul = 5.;
                g.message = "Returned to Blue Sanctuary".into();
            }
        }
        "menu" => {
            let (c, z, b, d, m) = (g.player, g.zone, g.build, g.duration, g.arena);
            reset(w, &mut g, c, z, b, false, d,m);
        }
        "pause" => {
            if g.mobility.vi_charging {training::release_charge(w,&mut g,true);}
            if g.mode == 1 {
                g.mode = 3;
                g.target=None;g.path.clear();g.velocity=Vec3::ZERO;g.moving=false;
            }
        }
        "resume" => {if g.mode==3{g.mode=1;g.resume_remaining=3.;}}
        "stop" => {
            dodge::arena::stop(&mut g);
            g.target = None;
            g.path.clear();
            g.velocity = Vec3::ZERO;
            g.moving = false;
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
    // Refresh the required terrain region even while gameplay waits for assets.
    // Otherwise a newly selected camera/arena can deadlock its own readiness.
    update_camera(w, &mut g, &inp, dt);
    if g.zone==5 {rift::stream(w,&g);}
    if g.mode == 1 {
        if (g.zone == 5 && !rift::ready(w))
            || inp.audio_ready==Some(false)
            || !g.model_ready
            || !training::effects_ready(w,&g)
            || (g.drill.is_some() && !dodge::ready(w,&g))
        {
            publish(w,&mut g);
            w.insert_resource(g);
            return;
        }
        if g.resume_remaining>0. {g.resume_remaining=(g.resume_remaining-dt).max(0.);publish(w,&mut g);w.insert_resource(g);return;}
        g.time += dt;
        g.spawn -= dt;
        g.attack -= dt;
        g.cast_timer = (g.cast_timer - dt).max(0.);
        g.attacking = g.attack > 0.15;
        g.excited = (g.excited - dt).max(0.);
        g.buff = (g.buff - dt).max(0.);
        g.invul = (g.invul - dt).max(0.);
        g.hurt = (g.hurt - dt).max(0.);
        training::tick_control(w,&mut g,dt);
        g.shield = (g.shield - dt * 5.).max(0.);
        g.mana = (g.mana + dt * 8.).min(400.);
        if g.inventory.contains(&3083) && g.hurt <= 0. {
            g.hp = (g.hp + g.stats.hp * dt * 0.018).min(g.stats.hp);
        }
        for c in &mut g.cd {
            *c = (*c - dt).max(0.);
        }
        if let (Some(nav), Some(t)) = (&g.nav, inp.world_target) {
            let target = if g.drill.is_some() {
                dodge::constrain(&g, Vec3::new(t[0], 0., t[1]))
            } else {
                Vec3::new(t[0], 0., t[1])
            };
            g.target = Some(target);
            g.path = nav.path(g.pos, target);
            g.target = g.path.back().copied();
        }
        if let Some(t) = inp.target {
            if let Some(cam) = g.camera.and_then(|c| w.get::<Transform>(c)) {
                let d = view_rules::ray(cam.rotation, cam.scale, t, inp.aspect);
                if d.y < -0.05 {
                    g.target = if let Some(nav) = &g.nav {
                        nav.ray(cam.translation, d)
                    } else {
                        Some(cam.translation + d * (-cam.translation.y / d.y))
                    };
                    if g.drill.is_some() {
                        g.target = g.target.map(|p| dodge::constrain(&g, p));
                    }
                    if let (Some(nav), Some(target)) = (&g.nav, g.target) {
                        g.path = nav.path(g.pos, target);
                        g.target = g.path.back().copied();
                    }
                    if let Some(target) = g.target {
                        dodge::arena::click(&mut g,target);
                        dodge::click(w, &mut g, target);
                    }
                }
            }
        }
        if let (Some(t), Some(cam)) = (inp.aim, g.camera.and_then(|c| w.get::<Transform>(c))) {
            let d = view_rules::ray(cam.rotation, cam.scale, t, inp.aspect);
            if d.y < -0.05 {
                g.aim = if let Some(nav) = &g.nav {
                    nav.ray(cam.translation, d)
                } else {
                    Some(cam.translation + d * (-cam.translation.y / d.y))
                };
            }
        }
        let previous_pos = g.pos;
        let mut mv = Vec3::new(inp.mx, 0., inp.mz);
        let mut waypoint = None;
        if mv.length_squared() > 0.01 {
            g.target = None;
            g.path.clear();
            mv = if g.drill.is_some() {Vec3::new(inp.mx,0.,-inp.mz).normalize_or_zero()}
                else {Quat::from_rotation_y(inp.yaw) * mv.normalize_or_zero()};
        } else {
            while g
                .path
                .front()
                .is_some_and(|p| (*p - g.pos).with_y(0.).length() < 0.04)
            {
                g.path.pop_front();
            }
            if let Some(t) = g.path.front().copied().or(g.target) {
                let d = (t - g.pos).with_y(0.);
                if d.length() < 0.025 {
                    g.target = None;
                    g.path.clear();
                } else {
                    mv = d.normalize_or_zero();
                    waypoint = Some(t);
                }
            }
        }
        let locked = g.mobility.rewind.is_some() || g.mobility.control.immobile() || g.mobility.motion.is_some() || g.attack_windup.is_some() || (g.cast_timer > 0.18 && !g.cast_basic && !g.mobility.vi_charging);
        if locked {
            mv = Vec3::ZERO;
        }
        if g.mobility.control.fear>0.&&g.mobility.control.root<=0.&&g.mobility.control.stun<=0.{
            mv=(g.pos-g.mobility.fear_origin).with_y(0.).normalize_or_zero()*0.65;
            waypoint=None;g.target=None;g.path.clear();
        }
        let speed = g.stats.speed * if g.excited > 0. { 1.4 } else { 1. };
        g.velocity = mv * speed;
        if mv.length_squared() > 0.001 {
            let mut next = g.pos + g.velocity * dt;
            if let Some(t) = waypoint {
                let p = dodge_rules::step_toward([g.pos.x, g.pos.z], [t.x, t.z], speed * dt);
                next.x = p[0];
                next.z = p[1];
            }
            if g.drill.is_some() {
                next = dodge::constrain(&g, next);
            }
            if let Some(nav) = &g.nav {
                g.pos = nav.slide(g.pos, next);
            } else {
                g.pos = next;
                let obs = g.obstacles.clone();
                resolve(&mut g.pos, &obs, None);
            }
        }
        g.velocity = (g.pos - previous_pos).with_y(0.) / dt.max(0.0001);
        g.moving = g.velocity.length_squared() > 0.01;
        if g.moving {
            g.dir = g.velocity.normalize_or_zero();
        }
        g.history.push((g.time, g.pos, g.hp));
        while g.history.first().is_some_and(|p| g.time - p.0 > 4.2) {
            g.history.remove(0);
        }
        if g.drill.is_some() {
            let mobility_review=g.drill.as_ref().filter(|d|d.review).map_or(0,|d|d.mobility_review);
            if mobility_review==5&&g.player==2&&g.time>=4.5&&g.cd[3]<=0.{g.aim=Some(g.pos+Vec3::X*10.);training::cast(w,&a,&mut g,3);}
            if mobility_review==7&&g.player==10&&g.time>=0.1&&g.mobility.uses==0{training::cast(w,&a,&mut g,2);}
            if mobility_review==6&&g.cd[4]<=0.{training::cast(w,&a,&mut g,4);}
            if inp.cmd=="release_charge" {training::release_charge(w,&mut g,false);}
            if inp.cmd=="cancel_charge" {training::release_charge(w,&mut g,true);}
            if inp.cmd == "cast" {
                let slot=inp.arg.clamp(0,5) as usize;
                if !dodge::arena::cast(w,&mut g,slot){training::cast(w, &a, &mut g, slot);}
            }
            training::tick(w, &mut g, dt);
            dodge::tick(w, &a, &mut g, dt);
        } else {
            if inp.cmd == "cast" {
                cast(w, &a, &mut g, inp.arg.clamp(0, 5) as usize, true);
            }
            if inp.auto && g.nearest().is_some() {
                for k in 0..4 {
                    if (g.champ == 0 && k == 0)
                        || (g.champ == 1 && k == 1)
                        || (g.champ == 4 && k == 3)
                    {
                        continue;
                    }
                    if g.cd[k] <= 0. && g.rank[k] > 0 {
                        cast(w, &a, &mut g, k, false);
                    }
                }
            }
            let sanctuary =
                g.expedition && Vec2::new(g.pos.x + 62.76, g.pos.z + 62.92).length() < 7.;
            if sanctuary {
                g.hp = (g.hp + g.stats.hp * dt * 0.1).min(g.stats.hp);
                g.mana = (g.mana + 60. * dt).min(400.);
            }
            if g.expedition {
                for (n, point) in [
                    Vec3::new(-62.76, 0., -62.92),
                    Vec3::ZERO,
                    Vec3::new(-18., 0., 19.),
                    Vec3::new(61., 0., 61.),
                ]
                .into_iter()
                .enumerate()
                {
                    if g.explored & (1 << n) == 0 && (g.pos - point).with_y(0.).length() < 9. {
                        g.explored |= 1 << n;
                        g.gold += 75;
                        g.xp += 15;
                        g.message = format!(
                            "Discovered {} · +75 gold",
                            [
                                "Blue Sanctuary",
                                "Mid Lane",
                                "River Crossing",
                                "Red Citadel"
                            ][n]
                        );
                        g.events.push("discovery".into());
                    }
                }
            }
            if g.spawn <= 0. && g.enemies.len() < if g.expedition { 30 } else { 85 } && !sanctuary {
                let wave = 1 + (g.time / 35.) as usize;
                for _ in 0..wave.min(4) {
                    spawn_enemy(w, &a, &mut g, false);
                }
                g.spawn = if g.expedition {
                    3.
                } else {
                    (1.3 - g.time * 0.003).max(0.4)
                };
            }
            if g.time >= g.duration && !g.boss_spawned {
                g.boss_spawned = true;
                spawn_enemy(w, &a, &mut g, true);
                g.message = "DISTRICT BOSS — defeat it to escape".into();
                g.events.push("boss".into());
            }
            update_dash(w, &a, &mut g, dt);
            if g.attack <= 0. && g.cast_timer <= 0. && g.attack_windup.is_none() {
                if let Some(i) = g.nearest() {
                    let pos = g.enemies[i].pos;
                    let range = if g.champ == 1 || g.champ == 2 || (g.champ == 4 && g.hammer) {
                        3.1
                    } else {
                        6.5
                    };
                    if pos.distance(g.pos) < range {
                        {
                            g.cast_timer = 0.6 / g.stats.attack_speed.max(0.6);
                            g.cast_basic = true;
                            g.cast_clip = if g.champ == 4 && !g.hammer {
                                5
                            } else if g.champ == 0 && g.rocket {
                                6
                            } else {
                                0
                            };
                            g.cast_dir = (pos - g.pos).normalize_or_zero();
                            g.anim_serial += 1;
                            g.attack_windup = Some((
                                0.22 / g.stats.attack_speed.max(0.6),
                                g.enemies[i].model.root,
                            ));
                            g.attack = 0.9 / g.stats.attack_speed.max(0.6);
                        }
                    }
                }
            }
            if let Some((mut wait, target)) = g.attack_windup.take() {
                wait -= dt;
                if wait > 0. {
                    g.attack_windup = Some((wait, target));
                } else if let Some(i) = g
                    .enemies
                    .iter()
                    .position(|e| e.model.root == target && e.hp > 0.)
                {
                    let pos = g.enemies[i].pos;
                    let range = if g.champ == 1 || g.champ == 2 || (g.champ == 4 && g.hammer) {
                        3.1
                    } else {
                        6.5
                    };
                    g.spell_slot = if g.champ == 0 && g.rocket { 0 } else { 4 };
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
                        league_vfx::emit(
                            w,
                            g.champ,
                            4,
                            if g.champ == 4 { "melee" } else { "cast" },
                            g.pos + Vec3::Y,
                            g.cast_dir,
                            None,
                            0.,
                        );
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
            update_combat(w, &a, &mut g, dt);
            for (champ, slot, pos) in g.effect_events.drain(..) {
                league_vfx::emit(
                    w,
                    champ,
                    slot,
                    "impact",
                    pos + Vec3::Y * 0.2,
                    Vec3::Y,
                    None,
                    0.,
                );
            }
            if g.inventory.contains(&3068) && ((g.time * 2.) as u32 != ((g.time - dt) * 2.) as u32)
            {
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
    }
    if let Some(h) = &g.hero {
        if let Some(mut tr) = w.get_mut::<Transform>(h.root) {
            tr.translation = g.pos + Vec3::Y * g.mobility.lift;
            let rotation = Quat::from_rotation_y(if g.mode == 0 {
                PI + 0.3 + (g.clock * 0.22).sin() * 0.18
            } else {
                {
                    let d = if g.cast_timer > 0. { g.cast_dir } else { g.dir };
                    (-d.x).atan2(-d.z)
                }
            });
            tr.rotation = tr.rotation.slerp(rotation, 1. - (-dt * 35.).exp());
        }
        art::animate(
            w,
            h,
            g.clock,
            g.moving && g.mode == 1,
            g.attacking && g.mode == 1,
        );
    }
    g.ui -= dt;
    if g.ui <= 0. {
        g.ui = 0.1;
        publish(w, &mut g);
    }
    w.insert_resource(g);
}
fn resolve(pos: &mut Vec3, obs: &[(Vec2, f32)], nav: Option<&rift::Navigation>) {
    if let Some(nav) = nav {
        nav.snap(pos);
        return;
    }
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
    _a: &Art,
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
    let delay = if enemy || g.cast_basic {
        0.
    } else if g.champ == 3 && g.spell_slot == 3 {
        0.8
    } else {
        0.16
    };
    w.entity_mut(e).insert(
        Transform::from_translation(pos).with_rotation(Quat::from_rotation_arc(Vec3::Y, direction)),
    );
    if !enemy {
        if delay == 0. {
            league_vfx::emit(
                w,
                g.champ,
                g.spell_slot,
                "missile",
                pos,
                direction,
                Some(e),
                2.,
            );
        }
        if g.spell_slot == 4 {
            league_vfx::emit(w, g.champ, 4, "cast", pos, direction, None, 0.15);
        }
    } else {
        vfx::trail(w, pos, vel, color, false, false);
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
        life: delay
            + if enemy {
                4.
            } else {
                match (g.champ, g.spell_slot) {
                    (0, 1) => 0.55,
                    (0, 3) => 8.,
                    (3, 0) => 0.45,
                    (3, 2) => 0.7,
                    (4, 0) => 0.7,
                    (5, 2) => 0.42,
                    _ => 2.,
                }
            },
        age: -delay,
        champ: g.champ,
        spell: g.spell_slot,
        target: if !enemy && (g.cast_basic || matches!((g.champ, g.spell_slot), (3, 3) | (5, 0))) {
            g.nearest().map(|i| g.enemies[i].model.root)
        } else {
            None
        },
        hits: vec![],
    });
}
fn pulse(w: &mut World, _a: &Art, g: &mut Game, pos: Vec3, r: f32, color: usize, _life: f32) {
    if g.spell_slot < 5 {
        league_vfx::emit(
            w,
            g.champ,
            g.spell_slot,
            if g.champ == 4 && g.hammer && g.spell_slot == 0 {
                "melee"
            } else {
                "impact"
            },
            pos + Vec3::Y * 0.4,
            g.cast_dir,
            None,
            0.,
        );
    } else {
        vfx::burst(w, pos, r, color);
    }
}
fn field(
    w: &mut World,
    _a: &Art,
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
    if kind == 2 {
        vfx::decal(w, e, r, color, kind);
    } else {
        league_vfx::emit(
            w,
            g.champ,
            g.spell_slot,
            "field",
            pos + Vec3::Y * 0.08,
            g.cast_dir,
            Some(e),
            life,
        );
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
        g.effect_events.push((1, 1, e.pos));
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
