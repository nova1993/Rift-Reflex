use bevy::prelude::*;
use std::f32::consts::PI;
#[derive(Resource, Clone)]
pub struct Art {
    pub cube: Handle<Mesh>,
    pub sphere: Handle<Mesh>,
    pub cylinder: Handle<Mesh>,
    pub cone: Handle<Mesh>,
    pub torus: Handle<Mesh>,
    pub mats: Vec<Handle<StandardMaterial>>,
}
// material palette: slate, bronze, cyan, purple, green, amber, skin, blue hair,
// red, ivory, black, grey, magenta, leaves, stone, brick, pavement, dark blue.
pub fn setup(world: &mut World) {
    let cube = world
        .resource_mut::<Assets<Mesh>>()
        .add(Cuboid::new(1., 1., 1.));
    let sphere = world
        .resource_mut::<Assets<Mesh>>()
        .add(Sphere::new(0.5).mesh().uv(12, 8));
    let cylinder = world
        .resource_mut::<Assets<Mesh>>()
        .add(Cylinder::new(0.5, 1.).mesh().resolution(12));
    let cone = world
        .resource_mut::<Assets<Mesh>>()
        .add(Cone::new(0.5, 1.).mesh().resolution(8));
    let torus = world.resource_mut::<Assets<Mesh>>().add(
        Torus::new(0.43, 0.5)
            .mesh()
            .major_resolution(24)
            .minor_resolution(6),
    );
    let colors = [
        (0.12, 0.17, 0.19),
        (0.49, 0.32, 0.15),
        (0.08, 0.8, 1.),
        (0.7, 0.1, 1.),
        (0.23, 0.7, 0.35),
        (1., 0.58, 0.18),
        (0.78, 0.54, 0.4),
        (0.04, 0.48, 0.82),
        (0.64, 0.11, 0.18),
        (0.85, 0.83, 0.69),
        (0.035, 0.04, 0.06),
        (0.35, 0.4, 0.42),
        (0.9, 0.16, 0.5),
        (0.12, 0.35, 0.24),
        (0.4, 0.47, 0.48),
        (0.2, 0.25, 0.27),
        (0.19, 0.24, 0.26),
        (0.09, 0.17, 0.33),
    ];
    let mut mats = vec![];
    for (i, (r, g, b)) in colors.iter().enumerate() {
        let mut m = StandardMaterial {
            base_color: Color::srgb(*r, *g, *b),
            perceptual_roughness: 0.85,
            ..default()
        };
        if [2, 3, 4, 5, 12].contains(&i) {
            m.emissive = LinearRgba::rgb(r * 2., g * 2., b * 2.);
        }
        if i == 1 {
            m.metallic = 0.7;
            m.perceptual_roughness = 0.35;
        }
        if i >= 14 && i <= 16 {
            let file = if i == 14 {
                "piltover-stonewall.png"
            } else if i == 15 {
                "zaun-stone.png"
            } else {
                "zaun-stone.png"
            };
            m.base_color = Color::WHITE;
            m.base_color_texture = Some(
                world
                    .resource::<AssetServer>()
                    .load(format!("environment/{file}")),
            );
        }
        mats.push(world.resource_mut::<Assets<StandardMaterial>>().add(m));
    }
    for file in [
        "piltover-mosaic.png",
        "wood-planks.png",
        "zaun-metal-grate.png",
    ] {
        let tex = world
            .resource::<AssetServer>()
            .load(format!("environment/{file}"));
        mats.push(
            world
                .resource_mut::<Assets<StandardMaterial>>()
                .add(StandardMaterial {
                    base_color_texture: Some(tex),
                    perceptual_roughness: 0.9,
                    ..default()
                }),
        );
    }
    world.insert_resource(Art {
        cube,
        sphere,
        cylinder,
        cone,
        torus,
        mats,
    });
}
pub fn root(world: &mut World, pos: Vec3) -> Entity {
    world
        .spawn((Transform::from_translation(pos), Visibility::default()))
        .id()
}
pub fn mesh(
    world: &mut World,
    a: &Art,
    parent: Entity,
    shape: usize,
    mat: usize,
    pos: Vec3,
    scale: Vec3,
    rot: Quat,
) -> Entity {
    let h = match shape {
        1 => a.sphere.clone(),
        2 => a.cylinder.clone(),
        3 => a.cone.clone(),
        4 => a.torus.clone(),
        _ => a.cube.clone(),
    };
    let e = world
        .spawn((
            Mesh3d(h),
            MeshMaterial3d(a.mats[mat].clone()),
            Transform::from_translation(pos)
                .with_scale(scale)
                .with_rotation(rot),
        ))
        .id();
    world.entity_mut(parent).add_child(e);
    e
}
fn boxy(
    w: &mut World,
    a: &Art,
    p: Entity,
    m: usize,
    x: f32,
    y: f32,
    z: f32,
    sx: f32,
    sy: f32,
    sz: f32,
) {
    mesh(
        w,
        a,
        p,
        0,
        m,
        Vec3::new(x, y, z),
        Vec3::new(sx, sy, sz),
        Quat::IDENTITY,
    );
}
fn round(w: &mut World, a: &Art, p: Entity, shape: usize, m: usize, pos: Vec3, s: Vec3) {
    mesh(w, a, p, shape, m, pos, s, Quat::IDENTITY);
}
pub struct Model {
    pub root: Entity,
    pub legs: [Entity; 2],
    pub arms: [Entity; 2],
}
pub fn person(w: &mut World, a: &Art, champ: usize, enemy: bool, kind: usize) -> Model {
    let p = root(w, Vec3::ZERO);
    let (coat, hair, skin) = if enemy {
        (
            [8, 0, 3, 17, 8][kind % 5],
            10,
            if kind == 2 { 3 } else { 6 },
        )
    } else {
        match champ {
            0 => (10, 7, 6),
            1 => (8, 12, 6),
            2 => (13, 9, 11),
            3 => (17, 17, 6),
            4 => (1, 10, 6),
            _ => (17, 10, 6),
        }
    };
    let broad = if enemy && kind == 2 { 1.45 } else { 1. };
    round(
        w,
        a,
        p,
        1,
        coat,
        Vec3::new(0., 1.27, 0.),
        Vec3::new(0.75 * broad, 0.95, 0.42 * broad),
    );
    boxy(w, a, p, 1, 0., 0.91, 0., 0.71 * broad, 0.13, 0.45);
    round(
        w,
        a,
        p,
        1,
        skin,
        Vec3::new(0., 1.96, 0.),
        Vec3::new(0.47, 0.56, 0.46),
    );
    round(
        w,
        a,
        p,
        1,
        hair,
        Vec3::new(0., 2.12, 0.035),
        Vec3::new(0.51, 0.34, 0.49),
    );
    for x in [-0.11, 0.11] {
        boxy(w, a, p, 9, x, 2., -0.217, 0.095, 0.045, 0.025);
        boxy(w, a, p, 10, x, 2., -0.235, 0.035, 0.04, 0.015);
    }
    let mut legs = [p; 2];
    for (i, x) in [-0.22, 0.22].iter().enumerate() {
        let l = root(w, Vec3::new(*x, 0.9, 0.));
        w.entity_mut(p).add_child(l);
        boxy(
            w,
            a,
            l,
            if champ == 0 && !enemy { 17 } else { 10 },
            0.,
            -0.33,
            0.,
            0.27,
            0.65,
            0.29,
        );
        boxy(w, a, l, 10, 0., -0.68, -0.075, 0.3, 0.22, 0.43);
        legs[i] = l;
    }
    let mut arms = [p; 2];
    for (i, x) in [-0.47 * broad, 0.47 * broad].iter().enumerate() {
        let ar = root(w, Vec3::new(*x, 1.55, 0.));
        w.entity_mut(p).add_child(ar);
        boxy(w, a, ar, skin, 0., -0.23, 0., 0.22, 0.5, 0.24);
        round(
            w,
            a,
            ar,
            1,
            if champ == 1 && !enemy { 1 } else { skin },
            Vec3::new(0., -0.49, -0.09),
            if champ == 1 && !enemy {
                Vec3::new(0.55, 0.46, 0.6)
            } else {
                Vec3::splat(0.25)
            },
        );
        if champ == 1 && !enemy {
            boxy(w, a, ar, 2, 0., -0.47, -0.4, 0.35, 0.2, 0.05);
        }
        arms[i] = ar;
    }
    if !enemy {
        match champ {
            0 => {
                for x in [-0.19, 0.19] {
                    for i in 0..9 {
                        round(
                            w,
                            a,
                            p,
                            1,
                            7,
                            Vec3::new(
                                x * (1. + i as f32 * 0.07),
                                1.99 - i as f32 * 0.14,
                                0.28 + i as f32 * 0.022,
                            ),
                            Vec3::new(0.13, 0.2, 0.13),
                        );
                    }
                }
                gun(w, a, p, 0);
                boxy(w, a, p, 12, -0.22, 0.4, -0.16, 0.05, 0.45, 0.02);
            }
            1 => {
                mesh(
                    w,
                    a,
                    p,
                    3,
                    12,
                    Vec3::new(0.08, 2.28, 0.),
                    Vec3::new(0.42, 0.3, 0.32),
                    Quat::from_rotation_z(-0.3),
                );
            }
            2 => {
                mesh(
                    w,
                    a,
                    p,
                    3,
                    9,
                    Vec3::new(0., 2.32, 0.),
                    Vec3::new(0.3, 0.47, 0.42),
                    Quat::from_rotation_z(-0.25),
                );
                boxy(w, a, p, 5, 0., 1.55, 0.25, 0.5, 0.2, 0.16);
                boxy(w, a, p, 4, 0., 1.25, 0.32, 0.36, 0.55, 0.2);
                mesh(
                    w,
                    a,
                    p,
                    0,
                    1,
                    Vec3::new(0.6, 1., -0.2),
                    Vec3::new(0.13, 1.4, 0.22),
                    Quat::from_rotation_x(-0.6),
                );
            }
            3 => {
                round(
                    w,
                    a,
                    p,
                    2,
                    17,
                    Vec3::new(0., 2.24, 0.),
                    Vec3::new(0.58, 0.24, 0.58),
                );
                round(
                    w,
                    a,
                    p,
                    2,
                    1,
                    Vec3::new(0., 2.14, 0.),
                    Vec3::new(0.75, 0.06, 0.72),
                );
                gun(w, a, p, 3);
            }
            4 => {
                boxy(w, a, p, 1, 0.63, 1.12, -0.6, 0.65, 0.65, 0.6);
                boxy(w, a, p, 2, 0.63, 1.12, -0.92, 0.45, 0.36, 0.04);
                boxy(w, a, p, 1, 0.63, 0.72, -0.4, 0.15, 1., 0.15);
            }
            _ => {
                boxy(w, a, p, 1, 0.42, 1.2, -0.25, 0.1, 2., 0.1);
                round(
                    w,
                    a,
                    p,
                    1,
                    2,
                    Vec3::new(0.42, 2.25, -0.25),
                    Vec3::splat(0.26),
                );
                boxy(w, a, p, 17, 0., 1.25, 0.25, 0.8, 1.4, 0.1);
                mesh(
                    w,
                    a,
                    p,
                    0,
                    1,
                    Vec3::new(-0.35, 2., 0.35),
                    Vec3::new(0.13, 0.7, 0.13),
                    Quat::from_rotation_z(0.7),
                );
                round(
                    w,
                    a,
                    p,
                    1,
                    2,
                    Vec3::new(-0.57, 2.3, 0.33),
                    Vec3::splat(0.17),
                );
            }
        }
    } else {
        if kind == 1 || kind == 3 {
            gun(w, a, p, 3);
        } else {
            mesh(
                w,
                a,
                p,
                0,
                1,
                Vec3::new(0.52, 0.9, -0.15),
                Vec3::new(0.15, 0.9, 0.15),
                Quat::from_rotation_x(-0.3),
            );
        }
        if kind == 2 {
            round(w, a, p, 1, 3, Vec3::new(-0.51, 1.6, 0.), Vec3::splat(0.5));
            round(w, a, p, 1, 3, Vec3::new(0.51, 1.6, 0.), Vec3::splat(0.5));
        } else {
            boxy(w, a, p, 10, 0., 1.9, -0.24, 0.38, 0.22, 0.16);
            for x in [-0.13, 0.13] {
                round(w, a, p, 1, 4, Vec3::new(x, 2.02, -0.24), Vec3::splat(0.1));
            }
        }
    }
    Model {
        root: p,
        legs,
        arms,
    }
}
fn gun(w: &mut World, a: &Art, p: Entity, kind: usize) {
    let len = if kind == 3 { 1.5 } else { 0.9 };
    mesh(
        w,
        a,
        p,
        2,
        10,
        Vec3::new(0.5, 1.2, -0.5),
        Vec3::new(0.2, len, 0.2),
        Quat::from_rotation_x(PI / 2.),
    );
    boxy(w, a, p, 1, 0.5, 1.2, -0.2, 0.28, 0.26, 0.4);
    round(
        w,
        a,
        p,
        1,
        if kind == 3 { 2 } else { 5 },
        Vec3::new(0.5, 1.2, -0.5 - len / 2.),
        Vec3::splat(0.13),
    );
}
pub fn animate(w: &mut World, m: &Model, t: f32, moving: bool, attacking: bool) {
    for (i, e) in m.legs.iter().enumerate() {
        if let Some(mut tr) = w.get_mut::<Transform>(*e) {
            tr.rotation = Quat::from_rotation_x(if moving {
                (t * 10. + i as f32 * PI).sin() * 0.5
            } else {
                0.
            });
        }
    }
    for (i, e) in m.arms.iter().enumerate() {
        if let Some(mut tr) = w.get_mut::<Transform>(*e) {
            tr.rotation = Quat::from_rotation_x(if attacking {
                -0.8
            } else if moving {
                (t * 10. + i as f32 * PI + PI).sin() * 0.3
            } else {
                -0.15
            });
        }
    }
}
pub fn arena(w: &mut World, a: &Art, zone: usize) -> (Entity, Vec<(Vec2, f32)>) {
    crate::environment::arena(w, a, zone)
}
#[derive(Component)]
pub struct DistrictLight;

#[derive(Component)]
pub struct Facade {
    pub center: Vec3,
    pub height: f32,
}
