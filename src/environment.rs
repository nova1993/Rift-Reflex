use crate::art::{self, Art, DistrictLight, Facade};
use bevy::prelude::*;
use std::f32::consts::PI;
fn block(w: &mut World, a: &Art, p: Entity, m: usize, pos: Vec3, size: Vec3) {
    art::mesh(w, a, p, 0, m, pos, size, Quat::IDENTITY);
}
fn tube(w: &mut World, a: &Art, p: Entity, m: usize, from: Vec3, to: Vec3, r: f32) {
    let d = to - from;
    art::mesh(
        w,
        a,
        p,
        2,
        m,
        (from + to) * 0.5,
        Vec3::new(r * 2., d.length(), r * 2.),
        Quat::from_rotation_arc(Vec3::Y, d.normalize_or_zero()),
    );
}
fn ring(w: &mut World, a: &Art, p: Entity, m: usize, pos: Vec3, r: f32, rot: Quat) {
    art::mesh(w, a, p, 4, m, pos, Vec3::splat(r * 2.), rot);
}
fn lamp(w: &mut World, a: &Art, p: Entity, pos: Vec3, color: usize) {
    tube(w, a, p, 1, pos, pos + Vec3::Y * 3.2, 0.055);
    block(w, a, p, 1, pos + Vec3::Y * 3.1, Vec3::new(0.65, 0.12, 0.65));
    block(
        w,
        a,
        p,
        color,
        pos + Vec3::Y * 3.45,
        Vec3::new(0.32, 0.6, 0.32),
    );
    block(w, a, p, 1, pos + Vec3::Y * 3.8, Vec3::new(0.65, 0.12, 0.65));
    for x in [-0.22, 0.22] {
        for z in [-0.22, 0.22] {
            tube(
                w,
                a,
                p,
                1,
                pos + Vec3::new(x, 3.15, z),
                pos + Vec3::new(x, 3.75, z),
                0.025,
            );
        }
    }
}
fn barrel(w: &mut World, a: &Art, p: Entity, pos: Vec3) {
    art::mesh(
        w,
        a,
        p,
        2,
        19,
        pos + Vec3::Y * 0.6,
        Vec3::new(0.8, 1.2, 0.8),
        Quat::IDENTITY,
    );
    for y in [0.12, 1.08] {
        ring(w, a, p, 1, pos + Vec3::Y * y, 0.43, Quat::IDENTITY);
    }
    art::mesh(
        w,
        a,
        p,
        2,
        1,
        pos + Vec3::Y * 1.22,
        Vec3::new(0.75, 0.05, 0.75),
        Quat::IDENTITY,
    );
}
fn building(
    w: &mut World,
    a: &Art,
    parent: Entity,
    x: f32,
    z: f32,
    h: f32,
    width: f32,
    zone: usize,
    seed: usize,
) {
    let p = art::root(w, Vec3::ZERO);
    w.entity_mut(parent).add_child(p);
    w.entity_mut(p).insert(Facade {
        center: Vec3::new(x, h * 0.5, z),
        height: h + 4.,
    });
    let wall = if zone == 0 || zone == 4 { 14 } else { 15 };
    let dark = if zone == 0 { 17 } else { 0 };
    block(
        w,
        a,
        p,
        wall,
        Vec3::new(x, h * 0.5, z),
        Vec3::new(width, h, 6.),
    );
    // Masonry courses, pilasters and stepped cornices break the large wall mass.
    for y in [0.3, 3.5, 6.8, h - 0.15] {
        if y < h {
            block(
                w,
                a,
                p,
                1,
                Vec3::new(x, y, z),
                Vec3::new(width + 0.3, 0.16, 6.25),
            );
        }
    }
    for dx in [-width * 0.48, width * 0.48] {
        tube(
            w,
            a,
            p,
            1,
            Vec3::new(x + dx, 0.1, z - 3.12),
            Vec3::new(x + dx, h + 0.3, z - 3.12),
            0.11,
        );
    }
    block(
        w,
        a,
        p,
        dark,
        Vec3::new(x, h + 0.15, z),
        Vec3::new(width + 0.6, 0.4, 6.5),
    );
    for yy in 0..((h - 1.) / 2.8) as usize {
        for xx in [-0.3, 0., 0.3] {
            for side in [-1., 1.] {
                let wx = x + xx * width;
                let wy = 1.7 + yy as f32 * 2.8;
                let wz = z + side * 3.03;
                block(
                    w,
                    a,
                    p,
                    10,
                    Vec3::new(wx, wy, wz),
                    Vec3::new(0.95, 1.65, 0.12),
                );
                let glow = if (seed + yy) % 4 == 0 { 4 } else { 5 };
                block(
                    w,
                    a,
                    p,
                    glow,
                    Vec3::new(wx, wy, wz + side * 0.08),
                    Vec3::new(0.7, 1.3, 0.035),
                );
                block(
                    w,
                    a,
                    p,
                    1,
                    Vec3::new(wx, wy, wz + side * 0.12),
                    Vec3::new(0.055, 1.4, 0.055),
                );
                block(
                    w,
                    a,
                    p,
                    1,
                    Vec3::new(wx, wy, wz + side * 0.12),
                    Vec3::new(0.85, 0.055, 0.055),
                );
                block(
                    w,
                    a,
                    p,
                    1,
                    Vec3::new(wx, wy - 0.85, wz + side * 0.16),
                    Vec3::new(1.15, 0.13, 0.45),
                );
            }
        }
    }
    if zone == 0 || zone == 4 {
        art::mesh(
            w,
            a,
            p,
            3,
            17,
            Vec3::new(x, h + 1.4, z),
            Vec3::new(width + 1., 2.8, 7.),
            Quat::IDENTITY,
        );
    } else {
        for dx in [-width * 0.35, width * 0.3] {
            tube(
                w,
                a,
                p,
                1,
                Vec3::new(x + dx, 1., z + 3.35),
                Vec3::new(x + dx, h + 2., z + 3.35),
                0.17,
            );
            for y in [2., 5., 8.] {
                if y < h {
                    ring(
                        w,
                        a,
                        p,
                        0,
                        Vec3::new(x + dx, y, z + 3.35),
                        0.24,
                        Quat::IDENTITY,
                    );
                }
            }
        }
    }
    if seed % 2 == 0 {
        let face = if z > 0. { -1. } else { 1. };
        let front = z + face * 3.8;
        block(
            w,
            a,
            p,
            19,
            Vec3::new(x, 3.6, front),
            Vec3::new(width * 0.65, 0.18, 1.6),
        );
        for dx in [-width * 0.32, width * 0.32] {
            tube(
                w,
                a,
                p,
                1,
                Vec3::new(x + dx, 3.7, front + face * 0.65),
                Vec3::new(x + dx, 4.6, front + face * 0.65),
                0.04,
            );
        }
        tube(
            w,
            a,
            p,
            1,
            Vec3::new(x - width * 0.32, 4.6, front + face * 0.65),
            Vec3::new(x + width * 0.32, 4.6, front + face * 0.65),
            0.045,
        );
    }
}
fn tree(w: &mut World, a: &Art, p: Entity, pos: Vec3, height: f32, scale: f32) {
    tube(
        w,
        a,
        p,
        19,
        pos,
        pos + Vec3::new(0.5, height, 0.),
        0.5 * scale,
    );
    for j in 0..5 {
        let angle = j as f32 * PI * 0.4;
        let dir = Vec3::new(angle.cos(), 0., angle.sin());
        let branch = pos + Vec3::Y * height * 0.6 + dir * scale * 2.;
        tube(
            w,
            a,
            p,
            19,
            pos + Vec3::Y * height * 0.4,
            branch,
            0.22 * scale,
        );
        art::mesh(
            w,
            a,
            p,
            1,
            13,
            branch + Vec3::Y * 1.4,
            Vec3::new(4.5, 3., 4.) * scale,
            Quat::from_rotation_y(angle),
        );
        tube(
            w,
            a,
            p,
            19,
            pos + Vec3::Y * 0.6,
            pos + dir * scale * 1.8,
            0.16 * scale,
        );
    }
}
pub fn arena(w: &mut World, a: &Art, zone: usize) -> (Entity, Vec<(Vec2, f32)>) {
    let p = art::root(w, Vec3::ZERO);
    let mut obstacles = vec![];
    let ground = if zone == 0 || zone == 4 {
        18
    } else if zone == 3 {
        19
    } else {
        16
    };
    for x in -9..9 {
        for z in -9..9 {
            let at = Vec3::new(x as f32 * 4. + 2., -0.13, z as f32 * 4. + 2.);
            block(w, a, p, ground, at, Vec3::new(4., 0.24, 4.));
        }
    }
    // Painted stone roads and inset gutters, rather than an oversized checkerboard.
    for side in [-1., 1.] {
        block(
            w,
            a,
            p,
            1,
            Vec3::new(side * 6., 0.015, 0.),
            Vec3::new(0.08, 0.03, 60.),
        );
        block(
            w,
            a,
            p,
            0,
            Vec3::new(side * 6.35, 0.018, 0.),
            Vec3::new(0.5, 0.035, 60.),
        );
        for z in -7..8 {
            block(
                w,
                a,
                p,
                20,
                Vec3::new(side * 6.35, 0.045, z as f32 * 4.),
                Vec3::new(0.48, 0.035, 0.95),
            );
        }
    }
    if zone != 3 {
        for i in -4..=4 {
            let x = i as f32 * 7.2;
            for side in [-1., 1.] {
                let h = 7. + ((i + 4) as usize * 7 + if side > 0. { 3 } else { 0 }) as f32 % 8.;
                building(w, a, p, x, side * 31.5, h, 6.9, zone, (i + 4) as usize);
            }
        }
        for i in -3..=3 {
            let z = i as f32 * 8.5;
            for side in [-1., 1.] {
                building(
                    w,
                    a,
                    p,
                    side * 32.,
                    z,
                    8. + (i + 3) as f32 % 3. * 2.,
                    6.5,
                    zone,
                    (i + 3) as usize,
                );
            }
        }
    } else {
        for i in 0..18 {
            let an = i as f32 * PI / 9.;
            let pos = Vec3::new(an.cos() * 30., 0., an.sin() * 30.);
            tree(w, a, p, pos, 8. + (i % 3) as f32, 1.2);
        }
        tree(w, a, p, Vec3::new(-14., 0., -20.), 15., 2.5);
        obstacles.push((Vec2::new(-14., -20.), 3.));
    }
    for (i, (x, z)) in [
        (-11., -10.),
        (11., -10.),
        (-11., 10.),
        (11., 10.),
        (-23., 0.),
        (23., 0.),
    ]
    .iter()
    .enumerate()
    {
        let pos = Vec3::new(*x, 0., *z);
        obstacles.push((Vec2::new(*x, *z), 1.8));
        match zone {
            1 | 2 => {
                let c = if zone == 2 { 3 } else { 4 };
                art::mesh(
                    w,
                    a,
                    p,
                    2,
                    0,
                    pos + Vec3::Y * 0.3,
                    Vec3::new(3.4, 0.6, 3.4),
                    Quat::IDENTITY,
                );
                art::mesh(
                    w,
                    a,
                    p,
                    2,
                    1,
                    pos + Vec3::Y * 2.,
                    Vec3::new(2.2, 3.5, 2.2),
                    Quat::IDENTITY,
                );
                art::mesh(
                    w,
                    a,
                    p,
                    2,
                    c,
                    pos + Vec3::Y * 2.,
                    Vec3::new(2.25, 2.4, 2.25),
                    Quat::IDENTITY,
                );
                for yy in [0.6, 3.2] {
                    ring(w, a, p, 1, pos + Vec3::Y * yy, 1.2, Quat::IDENTITY);
                }
                for n in 0..8 {
                    let an = n as f32 * PI / 4.;
                    let d = Vec3::new(an.cos() * 1.15, 0., an.sin() * 1.15);
                    tube(
                        w,
                        a,
                        p,
                        0,
                        pos + d + Vec3::Y * 0.7,
                        pos + d + Vec3::Y * 3.3,
                        0.065,
                    );
                }
                tube(w, a, p, 1, pos + Vec3::Y * 3.7, pos + Vec3::Y * 5., 0.2);
                tube(
                    w,
                    a,
                    p,
                    1,
                    pos + Vec3::Y * 5.,
                    pos + Vec3::new(3., 5., 0.),
                    0.2,
                );
                ring(
                    w,
                    a,
                    p,
                    1,
                    pos + Vec3::new(0.0, 2., 1.4),
                    0.55,
                    Quat::from_rotation_x(PI / 2.),
                );
            }
            0 | 4 => {
                art::mesh(
                    w,
                    a,
                    p,
                    2,
                    14,
                    pos + Vec3::Y * 0.25,
                    Vec3::new(3.5, 0.5, 3.5),
                    Quat::IDENTITY,
                );
                for dx in [-1.3, 1.3] {
                    tube(
                        w,
                        a,
                        p,
                        1,
                        pos + Vec3::X * dx,
                        pos + Vec3::X * dx + Vec3::Y * 5.,
                        0.12,
                    );
                }
                ring(
                    w,
                    a,
                    p,
                    1,
                    pos + Vec3::Y * 3.,
                    1.7,
                    Quat::from_rotation_x(PI / 2.),
                );
                ring(
                    w,
                    a,
                    p,
                    2,
                    pos + Vec3::Y * 3.,
                    1.45,
                    Quat::from_rotation_x(PI / 2.),
                );
                art::mesh(
                    w,
                    a,
                    p,
                    3,
                    2,
                    pos + Vec3::Y * 3.,
                    Vec3::new(0.55, 1.7, 0.55),
                    Quat::IDENTITY,
                );
            }
            _ => tree(w, a, p, pos, 5., 0.6),
        }
        if i < 4 {
            w.spawn((
                PointLight {
                    color: if zone == 1 || zone == 3 {
                        Color::srgb(0.25, 1., 0.6)
                    } else if zone == 2 {
                        Color::srgb(0.7, 0.25, 1.)
                    } else {
                        Color::srgb(0.2, 0.7, 1.)
                    },
                    intensity: 45000.,
                    range: 13.,
                    shadows_enabled: false,
                    ..default()
                },
                Transform::from_translation(pos + Vec3::Y * 3.),
            ))
            .insert(DistrictLight);
        }
    }
    // Narrow elevated walkways, hanging lamps and wires give the city depth.
    for z in [-22., 22.] {
        for x in [-19., 19.] {
            block(w, a, p, 19, Vec3::new(x, 4.5, z), Vec3::new(11., 0.22, 2.2));
            for side in [-1., 1.] {
                for n in 0..8 {
                    tube(
                        w,
                        a,
                        p,
                        1,
                        Vec3::new(x - 5. + n as f32 * 1.4, 4.6, z + side),
                        Vec3::new(x - 5. + n as f32 * 1.4, 5.5, z + side),
                        0.035,
                    );
                }
                tube(
                    w,
                    a,
                    p,
                    1,
                    Vec3::new(x - 5.5, 5.5, z + side),
                    Vec3::new(x + 5.5, 5.5, z + side),
                    0.045,
                );
            }
        }
        for n in 0..20 {
            let x = -29. + n as f32 * 3.;
            let next = x + 3.;
            let y = 8.5 - 1.8 * (1. - (x / 30.).powi(2));
            let ny = 8.5 - 1.8 * (1. - (next / 30.).powi(2));
            tube(
                w,
                a,
                p,
                10,
                Vec3::new(x, y, z),
                Vec3::new(next, ny, z),
                0.025,
            );
            if n % 3 == 0 {
                block(
                    w,
                    a,
                    p,
                    5,
                    Vec3::new(x, y - 0.45, z),
                    Vec3::new(0.17, 0.35, 0.17),
                );
                tube(
                    w,
                    a,
                    p,
                    1,
                    Vec3::new(x, y, z),
                    Vec3::new(x, y - 0.3, z),
                    0.02,
                );
            }
        }
    }
    for i in 0..20 {
        let an = i as f32 * PI / 10.;
        let pos = Vec3::new(an.cos() * 26., 0., an.sin() * 26.);
        if i % 3 == 0 {
            lamp(w, a, p, pos, if zone == 1 { 4 } else { 5 });
        } else {
            barrel(w, a, p, pos);
            if i % 2 == 0 {
                block(
                    w,
                    a,
                    p,
                    19,
                    pos + Vec3::new(1., 0.45, 0.),
                    Vec3::new(0.85, 0.9, 0.85),
                );
            }
        }
    }
    // Large brass machinery silhouettes behind the Zaun skyline.
    if zone == 1 || zone == 2 {
        for x in [-23., 24.] {
            let pos = Vec3::new(x, 8., -34.);
            ring(w, a, p, 1, pos, 4., Quat::from_rotation_x(PI / 2.));
            for n in 0..12 {
                let an = n as f32 * PI / 6.;
                let d = Vec3::new(an.cos(), an.sin(), 0.);
                tube(w, a, p, 1, pos + d * 0.8, pos + d * 4.2, 0.09);
            }
            tube(
                w,
                a,
                p,
                0,
                Vec3::new(x, 0., -34.),
                Vec3::new(x, 18., -34.),
                0.7,
            );
        }
    }
    (p, obstacles)
}
