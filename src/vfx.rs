use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::math::Affine2;
use bevy::prelude::*;
use std::collections::HashMap;
use std::f32::consts::PI;

#[derive(Resource)]
struct VfxAssets {
    quad: Handle<Mesh>,
    textures: Vec<Handle<Image>>,
    materials: HashMap<(usize, usize, u8, u8), Handle<StandardMaterial>>,
    seed: u32,
}
#[derive(Component)]
struct Particle {
    velocity: Vec3,
    life: f32,
    max: f32,
    start: Vec2,
    end: Vec2,
    tex: usize,
    color: usize,
    ground: bool,
    spin: f32,
    angle: f32,
}
#[derive(Component)]
struct SpellDecal {
    color: usize,
    kind: u8,
    radius: f32,
}

pub fn setup(w: &mut World) {
    let names = [
        "glow-soft.png",
        "sparks-jinx.png",
        "ring-ekko.png",
        "hit-flash-ekko.png",
        "lightning-jinx.png",
        "laser-viktor.png",
        "smoke-atlas-2x2.png",
        "rune-ring-ekko.png",
        "slash-ekko.png",
        "impact-cross-viktor.png",
        "beam-jayce.png",
    ];
    let textures = names
        .iter()
        .map(|n| w.resource::<AssetServer>().load(format!("vfx/{n}")))
        .collect();
    let quad = w.resource_mut::<Assets<Mesh>>().add(Rectangle::new(1., 1.));
    w.insert_resource(VfxAssets {
        quad,
        textures,
        materials: HashMap::new(),
        seed: 42819,
    });
}
fn tint(c: usize) -> Vec3 {
    match c {
        2 => Vec3::new(0.25, 0.8, 1.),
        3 => Vec3::new(0.7, 0.25, 1.),
        4 => Vec3::new(0.25, 1., 0.65),
        5 => Vec3::new(1., 0.57, 0.16),
        8 => Vec3::new(1., 0.15, 0.08),
        12 => Vec3::new(1., 0.2, 0.55),
        _ => Vec3::ONE,
    }
}
fn rand(w: &mut World) -> f32 {
    let mut a = w.resource_mut::<VfxAssets>();
    a.seed ^= a.seed << 13;
    a.seed ^= a.seed >> 17;
    a.seed ^= a.seed << 5;
    a.seed as f32 / u32::MAX as f32
}
fn material(
    w: &mut World,
    tex: usize,
    color: usize,
    fade: u8,
    frame: u8,
) -> Handle<StandardMaterial> {
    let key = (tex, color, fade, frame);
    if let Some(h) = w.resource::<VfxAssets>().materials.get(&key) {
        return h.clone();
    }
    let texture = w.resource::<VfxAssets>().textures[tex].clone();
    let t = if tex == 6 {
        Vec3::splat(0.45)
    } else {
        tint(color) * 2.
    };
    let h = w
        .resource_mut::<Assets<StandardMaterial>>()
        .add(StandardMaterial {
            base_color: Color::linear_rgba(
                t.x,
                t.y,
                t.z,
                fade as f32 / 15. * if tex == 6 { 0.55 } else { 1. },
            ),
            base_color_texture: Some(texture),
            alpha_mode: if tex == 6 {
                AlphaMode::Blend
            } else {
                AlphaMode::Add
            },
            unlit: true,
            cull_mode: None,
            uv_transform: if tex == 6 {
                Affine2::from_scale_angle_translation(
                    Vec2::splat(0.5),
                    0.,
                    Vec2::new((frame % 2) as f32 * 0.5, (frame / 2) as f32 * 0.5),
                )
            } else {
                Affine2::IDENTITY
            },
            ..default()
        });
    w.resource_mut::<VfxAssets>()
        .materials
        .insert(key, h.clone());
    h
}
pub fn particle(
    w: &mut World,
    pos: Vec3,
    velocity: Vec3,
    tex: usize,
    color: usize,
    size: Vec2,
    end: Vec2,
    life: f32,
    ground: bool,
) {
    if w.query_filtered::<Entity, With<Particle>>().iter(w).count() > 650 {
        return;
    }
    let quad = w.resource::<VfxAssets>().quad.clone();
    let mat = material(w, tex, color, 15, 0);
    let angle = rand(w) * PI * 2.;
    let spin = (rand(w) - 0.5) * 3.;
    w.spawn((
        Mesh3d(quad),
        MeshMaterial3d(mat),
        Transform::from_translation(pos).with_scale(size.extend(1.)),
        NotShadowCaster,
        NotShadowReceiver,
        Particle {
            velocity,
            tex,
            color,
            life,
            max: life,
            start: size,
            end,
            ground,
            spin,
            angle,
        },
    ));
}
pub fn burst(w: &mut World, pos: Vec3, r: f32, color: usize) {
    particle(
        w,
        pos + Vec3::Y * 0.8,
        Vec3::ZERO,
        3,
        color,
        Vec2::splat(r * 1.8),
        Vec2::splat(r * 0.15),
        0.24,
        false,
    );
    particle(
        w,
        pos + Vec3::Y * 0.08,
        Vec3::ZERO,
        2,
        color,
        Vec2::splat(r * 0.5),
        Vec2::splat(r * 2.3),
        0.42,
        true,
    );
    for _ in 0..12 {
        let angle = rand(w) * PI * 2.;
        let up = 0.8 + rand(w) * 2.;
        let vel = Vec3::new(angle.cos(), up, angle.sin()) * (r * 0.9);
        let size = 0.12 + rand(w) * 0.22;
        let life = 0.35 + rand(w) * 0.4;
        particle(
            w,
            pos + Vec3::Y * 0.7,
            vel,
            1,
            color,
            Vec2::splat(size),
            Vec2::splat(0.02),
            life,
            false,
        );
    }
    if color == 5 || color == 12 {
        for _ in 0..3 {
            let vel = Vec3::new(rand(w) - 0.5, 1., rand(w) - 0.5);
            particle(
                w,
                pos + Vec3::Y * 0.8,
                vel,
                6,
                color,
                Vec2::splat(r * 0.5),
                Vec2::splat(r * 1.5),
                0.8,
                false,
            );
        }
    }
}
pub fn decal(w: &mut World, parent: Entity, r: f32, color: usize, kind: u8) {
    let tex = if kind == 3 || kind == 5 { 7 } else { 2 };
    let quad = w.resource::<VfxAssets>().quad.clone();
    let mat = material(w, tex, if kind == 2 { 8 } else { color }, 12, 0);
    let e = w
        .spawn((
            Mesh3d(quad),
            MeshMaterial3d(mat),
            Transform::from_xyz(0., 0.06, 0.)
                .with_rotation(Quat::from_rotation_x(-PI / 2.))
                .with_scale(Vec3::splat(r * 2.4)),
            NotShadowCaster,
            NotShadowReceiver,
            SpellDecal {
                color,
                kind,
                radius: r,
            },
        ))
        .id();
    w.entity_mut(parent).add_child(e);
}
pub fn beam(w: &mut World, start: Vec3, dir: Vec3, length: f32, color: usize, tex: usize) {
    // A crossed pair of ribbons stays visible from both a low and overhead camera.
    let quad = w.resource::<VfxAssets>().quad.clone();
    let mat = material(w, tex, color, 15, 0);
    let axis = dir.normalize_or_zero();
    let rot = Quat::from_rotation_arc(Vec3::Y, axis);
    for roll in [0., PI / 2.] {
        w.spawn((
            Mesh3d(quad.clone()),
            MeshMaterial3d(mat.clone()),
            Transform::from_translation(start + axis * length * 0.5)
                .with_rotation(rot * Quat::from_rotation_y(roll))
                .with_scale(Vec3::new(0.5, length, 1.)),
            NotShadowCaster,
            NotShadowReceiver,
            BeamLife {
                life: 0.18,
                max: 0.18,
                tex,
                color,
            },
        ));
    }
}
#[derive(Component)]
struct BeamLife {
    life: f32,
    max: f32,
    tex: usize,
    color: usize,
}
pub fn cast(w: &mut World, champ: usize, k: usize, pos: Vec3, dir: Vec3) {
    let color = match champ {
        0 => {
            if k == 3 {
                12
            } else {
                2
            }
        }
        1 | 4 => 2,
        2 => 4,
        3 => 5,
        _ => 3,
    };
    particle(
        w,
        pos + Vec3::Y * 1.2,
        Vec3::ZERO,
        9,
        color,
        Vec2::splat(2.),
        Vec2::splat(0.2),
        0.22,
        false,
    );
    if (champ == 5 && k == 2) || (champ == 0 && k == 1) {
        beam(
            w,
            pos + Vec3::Y,
            dir,
            if champ == 5 { 12. } else { 6. },
            color,
            if champ == 5 { 5 } else { 10 },
        );
    }
    if (champ == 1 && k == 2) || (champ == 4 && k == 2) {
        particle(
            w,
            pos + dir * 1.5 + Vec3::Y,
            dir * 2.,
            8,
            color,
            Vec2::new(4., 2.),
            Vec2::new(5., 0.1),
            0.35,
            false,
        );
    }
}
pub fn trail(w: &mut World, pos: Vec3, vel: Vec3, color: usize, rocket: bool, returning: bool) {
    let tex = if returning { 8 } else { 0 };
    let size = if rocket { 0.8 } else { 0.35 };
    particle(
        w,
        pos,
        -vel * 0.04,
        tex,
        color,
        Vec2::splat(size),
        Vec2::splat(0.03),
        0.22,
        false,
    );
    if rocket {
        particle(
            w,
            pos,
            -vel * 0.05 + Vec3::Y * 0.4,
            6,
            5,
            Vec2::splat(0.25),
            Vec2::splat(1.1),
            0.5,
            false,
        );
    }
}
pub fn clear(w: &mut World) {
    let ids: Vec<Entity> = w
        .query_filtered::<Entity, Or<(With<Particle>, With<BeamLife>)>>()
        .iter(w)
        .collect();
    for e in ids {
        w.entity_mut(e).despawn();
    }
}
pub fn update(w: &mut World) {
    let g = w.resource::<crate::Game>();
    if g.mode != 0 && g.mode != 1 {
        return;
    }
    let cam = g
        .camera
        .and_then(|id| w.get::<Transform>(id))
        .map(|t| t.rotation)
        .unwrap_or_default();
    let dt = w.resource::<Time>().delta_secs().min(0.05);
    let mut updates = vec![];
    let mut dead = vec![];
    for (e, mut p, mut tr) in w
        .query::<(Entity, &mut Particle, &mut Transform)>()
        .iter_mut(w)
    {
        p.life -= dt;
        if p.life <= 0. {
            dead.push(e);
            continue;
        }
        let age = 1. - p.life / p.max;
        tr.translation += p.velocity * dt;
        if p.tex == 1 {
            p.velocity.y -= dt * 4.;
        }
        p.angle += p.spin * dt;
        tr.rotation = if p.ground {
            Quat::from_rotation_x(-PI / 2.) * Quat::from_rotation_z(p.angle)
        } else {
            cam * Quat::from_rotation_z(p.angle)
        };
        tr.scale = p.start.lerp(p.end, age).extend(1.);
        updates.push((
            e,
            p.tex,
            p.color,
            ((1. - age) * 15.) as u8,
            if p.tex == 6 { (age * 3.99) as u8 } else { 0 },
        ));
    }
    for (e, mut b) in w.query::<(Entity, &mut BeamLife)>().iter_mut(w) {
        b.life -= dt;
        if b.life <= 0. {
            dead.push(e);
        } else {
            updates.push((e, b.tex, b.color, (b.life / b.max * 15.) as u8, 0));
        }
    }
    for (e, tex, color, fade, frame) in updates {
        let mat = material(w, tex, color, fade, frame);
        w.entity_mut(e).insert(MeshMaterial3d(mat));
    }
    for e in dead {
        w.entity_mut(e).despawn();
    }
    // Sparse motes make sustained fields read as energy, with clear ground boundaries.
    let time = w.resource::<Time>().elapsed_secs();
    if (time * 15.) as u32 != ((time - dt) * 15.) as u32 {
        let fields: Vec<_> = w
            .query::<(&GlobalTransform, &SpellDecal)>()
            .iter(w)
            .filter(|(_, d)| d.kind == 3 || d.kind == 4 || d.kind == 5)
            .map(|(t, d)| (t.translation(), d.color, d.radius, d.kind))
            .collect();
        for (pos, color, r, kind) in fields {
            let a = rand(w) * PI * 2.;
            let offset = Vec3::new(a.cos() * r * 0.65, 0.2, a.sin() * r * 0.65);
            particle(
                w,
                pos + offset,
                Vec3::Y * 2.,
                if kind == 5 || kind == 4 { 4 } else { 0 },
                color,
                Vec2::splat(if kind == 5 { 2. } else { 0.6 }),
                Vec2::splat(0.1),
                0.55,
                false,
            );
        }
    }
}
