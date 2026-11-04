struct Dash { start: Vec3, end: Vec3, elapsed: f32, duration: f32, arc: f32, damage: f32, radius: f32, stun: f32 }
fn dash(g: &mut Game, end: Vec3, duration: f32, arc: f32, damage: f32, radius: f32, stun: f32) {
    g.dash = Some(Dash {start:g.pos, end,elapsed:0.,duration,arc,damage,radius,stun});
    g.velocity = Vec3::ZERO;
    g.target = None;
}
fn update_dash(w: &mut World, a: &Art, g: &mut Game, dt: f32) {
    if let Some(mut d) = g.dash.take() {
        d.elapsed += dt;
        let t = (d.elapsed / d.duration).min(1.);
        g.pos = d.start.lerp(d.end, t);
        resolve(&mut g.pos, &g.obstacles, g.nav.as_deref());
        g.pos.y += (t * PI).sin() * d.arc;
        if t >= 1. {
            if d.damage > 0. { aoe(g, g.pos, d.radius, d.damage, false, d.stun); pulse(w,a,g,g.pos,d.radius,2,0.5); }
        } else { g.dash = Some(d); }
    }
}
fn cast(w: &mut World, a: &Art, g: &mut Game, k: usize, manual: bool) {
    if g.mode != 1 || g.cd[k] > 0. || k < 4 && g.rank[k] == 0 {
        return;
    }
    let nearest = g
        .nearest()
        .map(|i| g.enemies[i].pos)
        .unwrap_or(g.pos + g.dir * 8.);
    if !manual {
        let range = if g.champ == 1 {
            if k == 2 { 4.8 } else { 7. }
        } else if g.champ == 4 && g.hammer {
            if k == 0 { 7. } else { 4.5 }
        } else {
            17.
        };
        if nearest.distance(g.pos) > range || g.cast_timer > 0. {
            return;
        }
    }
    let target = if manual && !matches!((g.champ, k), (1, 3) | (3, 3) | (5, 0)) {
        g.aim.unwrap_or(nearest)
    } else {
        nearest
    };
    let dir = (target - g.pos).with_y(0.).normalize_or_zero();
    let dir = if dir.length() < 0.1 { g.dir } else { dir };
    let pos = g.pos;
    let s = g.stats;
    let rank = if k < 4 { g.rank[k] as f32 } else { 1. };
    let mut cooldown = match k {
        0 => 5.,
        1 => 9.,
        2 => 10.,
        3 => 28.,
        4 => 30.,
        _ => 12.,
    };
    if k == 4 {
        g.hp = (g.hp + s.hp * 0.28 + 50.).min(s.hp);
        pulse(w, a, g, pos, 3., 4, 0.6);
    } else if k == 5 {
        g.pos += dir * 6.;
        resolve(&mut g.pos, &g.obstacles, g.nav.as_deref());
        g.invul = 0.35;
        pulse(w, a, g, pos, 1.5, 5, 0.4);
    } else {
        if g.champ == 1 && k == 1 {
            return;
        }
        let switching=matches!((g.champ,k),(0,0)|(4,3));
        let cost = if switching {0.}else if k == 3 { 65. } else { 20. };
        if g.mana < cost {
            return;
        }
        g.mana -= cost;
        g.cast_clip = match g.champ {
            0 => match k {
                0 => 0,
                1 => 3,
                2 => 4,
                _ => 5,
            },
            4 => {
                if g.hammer {
                    if k == 2 { 4 } else { 3 }
                } else if k == 2 {
                    9
                } else {
                    8
                }
            }
            _ => 3 + k,
        };
        g.cast_timer = if switching {0.}else if k == 3 { 0.85 } else { 0.55 };
        g.cast_basic = false;
        g.attack_windup = None;
        g.spell_slot = k;
        g.cast_dir = dir;
        g.anim_serial += 1;
        if !(g.champ==0&&k==0) && !(g.champ==4&&g.hammer&&k<3) {league_vfx::emit(w,g.champ,k,"cast",pos+Vec3::Y*1.1,dir,None,0.);}
        match (g.champ, k) {
            (0, 0) => {
                g.rocket = !g.rocket;
                cooldown = 0.8;
            }
            (0, 1) => shot(
                w,
                a,
                g,
                pos + Vec3::Y,
                dir * 28.,
                40. + rank * 15. + s.ad * 1.35,
                false,
                2,
                0.,
                true,
                false,
                false,
                0.5,
            ),
            (0, 2) => {
                let center = pos + dir * 5.;
                let side = Vec3::new(-dir.z, 0., dir.x);
                for i in -1..=1 {
                    field(
                        w,
                        a,
                        g,
                        center + side * i as f32 * 1.6,
                        1.1,
                        7.,
                        0.5,
                        45. + rank * 18. + s.ap,
                        true,
                        1,
                        1.8,
                        5,
                    );
                }
            }
            (0, 3) => shot(
                w,
                a,
                g,
                pos + Vec3::Y,
                dir * 18.,
                200. + s.ad * 1.8 + s.ap * 0.25,
                false,
                12,
                5.5,
                true,
                false,
                false,
                0.,
            ),
            (1, 0) => {
                dash(g, pos + dir * 5., 0.3, 0., 35. + rank * 18. + s.ad * 1.3, 3.2, 0.8);
                g.invul = 0.3;
            }
            (1, 2) => {
                aoe(
                    g,
                    pos + dir * 2.,
                    3.8,
                    35. + rank * 18. + s.ad * 1.15 + s.ap * 0.65,
                    false,
                    0.,
                );
                g.empowered = true;
                pulse(w, a, g, pos + dir * 2., 3.8, 5, 0.35);
            }
            (1, 3) => {
                dash(g, pos + dir * (target.distance(pos) - 1.3).clamp(0.,8.), 0.5, 1.8, 150. + s.ad * 1.4, 4., 1.8);
                g.invul = 1.;
            }
            (2, 0) => shot(
                w,
                a,
                g,
                pos + Vec3::Y,
                dir * 14.,
                25. + rank * 12. + s.ap * 0.5,
                true,
                4,
                0.,
                true,
                false,
                true,
                0.2,
            ),
            (2, 1) => {
                field(
                    w,
                    a,
                    g,
                    target,
                    4.5,
                    5.,
                    1.5,
                    35. + s.ap * 0.3,
                    true,
                    3,
                    1.5,
                    4,
                );
                g.shield += 60. + s.ap * 0.8;
            }
            (2, 2) => {
                dash(g, pos + dir * 3.5, 0.24, 0.3, 0., 0., 0.);
                g.empowered = true;
                g.invul = 0.3;
                pulse(w, a, g, pos, 2., 4, 0.35);
            }
            (2, 3) => {
                if let Some((_, past, hp)) = g.history.first() {
                    g.pos = *past;
                    g.hp = g.hp.max(*hp).min(s.hp);
                }
                g.hp = (g.hp + 70. + s.ap * 0.3).min(s.hp);
                aoe(g, g.pos, 6., 180. + s.ap * 1.3, true, 0.5);
                g.invul = 0.8;
                pulse(w, a, g, g.pos, 6., 4, 0.9);
            }
            (3, 0) => shot(
                w,
                a,
                g,
                pos + Vec3::Y,
                dir * 30.,
                40. + rank * 20. + s.ad * 1.4,
                false,
                5,
                0.,
                true,
                false,
                false,
                0.,
            ),
            (3, 1) => {
                for offset in [-1.3, 0., 1.3] {
                    field(
                        w,
                        a,
                        g,
                        pos + dir * 5. + Vec3::new(-dir.z, 0., dir.x) * offset,
                        0.9,
                        9.,
                        0.3,
                        25. + s.ad * 0.8,
                        false,
                        1,
                        2.,
                        1,
                    );
                }
            }
            (3, 2) => {
                shot(
                    w,
                    a,
                    g,
                    pos + Vec3::Y,
                    dir * 15.,
                    35. + rank * 14. + s.ap * 0.8,
                    true,
                    2,
                    0.,
                    false,
                    false,
                    false,
                    1.,
                );
                dash(g, pos - dir * 3., 0.28, 0.25, 0., 0., 0.);
            }
            (3, 3) => {
                g.cast_timer=1.1;
                shot(w,a,g,pos+Vec3::Y,dir*35.,200.+s.ad*2.,false,5,0.,false,false,false,0.);
                cooldown = 22.;
            }
            (4, 0) => {
                if g.hammer {
                    dash(g, pos + dir * (target.distance(pos) - 1.5).clamp(0., 6.), 0.48, 2., 50. + s.ad * 1.2, 3.6, 0.5);
                } else {
                    shot(
                        w,
                        a,
                        g,
                        pos + Vec3::Y,
                        dir * 23.,
                        60. + rank * 12. + s.ad * 1.3,
                        false,
                        2,
                        3.,
                        false,
                        false,
                        false,
                        0.,
                    );
                }
            }
            (4, 1) => {
                if g.hammer {
                    field(w, a, g, pos, 4., 4., 0., 20. + s.ap * 0.3, true, 4, 0., 2);
                } else {
                    g.buff = 4.;
                }
            }
            (4, 2) => {
                if g.hammer {
                    aoe(
                        g,
                        pos + dir * 2.,
                        2.8,
                        60. + s.ad * 0.7 + s.ap * 0.4,
                        true,
                        0.8,
                    );
                    for e in &mut g.enemies {
                        if e.pos.distance(pos) < 4. {
                            e.pos += dir * 4.;
                        }
                    }
                } else {
                    g.excited = 3.;
                    g.empowered = true;
                    field(
                        w,
                        a,
                        g,
                        pos + dir * 3.,
                        3.,
                        3.,
                        0.,
                        10. + s.ap * 0.2,
                        true,
                        0,
                        0.,
                        2,
                    );
                }
            }
            (4, 3) => {
                g.hammer = !g.hammer;
                g.excited = 1.5;
                g.cd[0] = 0.;
                g.cd[1] = 0.;
                g.cd[2] = 0.;
                cooldown = 8.;
            }
            (5, 0) => {
                shot(w,a,g,pos+Vec3::Y,dir*30.,35.+rank*15.+s.ap*0.5,true,2,0.,false,false,false,0.);
                league_vfx::emit(w,5,0,"field",pos+Vec3::Y,dir,g.hero.as_ref().map(|h|h.root),0.6);
                g.shield += 45. + s.ap * 0.5;
                g.empowered = true;
                pulse(w, a, g, pos, 1.7, 2, 0.4);
            }
            (5, 1) => field(
                w,
                a,
                g,
                target,
                4.2,
                5.,
                0.75,
                8. + s.ap * 0.12,
                true,
                3,
                0.75,
                3,
            ),
            (5, 2) => shot(
                w,
                a,
                g,
                pos + Vec3::Y,
                dir * 30.,
                50. + rank * 20. + s.ap * 0.9,
                true,
                3,
                0.,
                true,
                false,
                false,
                0.,
            ),
            (5, 3) => field(
                w,
                a,
                g,
                target,
                5.,
                7.,
                0.,
                55. + s.ap * 0.45,
                true,
                5,
                0.15,
                3,
            ),
            _ => {}
        }
        if g.champ == 1 {
            g.shield = g.shield.max(s.hp * 0.12);
        }
        if let (Some(dash),Some(hero))=(&g.dash,&g.hero) {league_vfx::emit(w,g.champ,k,"missile",pos+Vec3::Y,dir,Some(hero.root),dash.duration);}
        if g.inventory.contains(&6692) {
            g.shield = g.shield.max(40. + s.ad * 0.25);
        }
    }
    g.cd[k] = cooldown * 100. / (100. + s.haste);
    g.events.push(format!("cast{k}"));
}
fn spawn_enemy(w: &mut World, a: &Art, g: &mut Game, boss: bool) {
    let angle = g.rand() * PI * 2.;
    let dist = 18. + g.rand() * 6.;
    let mut pos = g.pos + Vec3::new(angle.cos() * dist, 0., angle.sin() * dist);
    resolve(&mut pos, &g.obstacles, g.nav.as_deref());
    let n = g.rand();
    let kind = if boss {
        2
    } else if n < 0.18 {
        2
    } else if n < 0.38 {
        1
    } else {
        0
    };
    let kind = match g.zone {
        0 | 4 => {
            if kind == 1 {
                1
            } else {
                3
            }
        }
        2 => {
            if kind == 0 && n > 0.7 {
                4
            } else {
                kind
            }
        }
        3 => {
            if kind == 0 {
                4
            } else {
                kind
            }
        }
        _ => kind,
    };
    let m = art::person(w, a, 0, true, kind);
    let hp = if boss {
        3000. + g.zone as f32 * 250.
    } else {
        (65. + g.time * 0.65) * if kind == 2 { 2.8 } else { 1. }
    };
    if let Some(mut tr) = w.get_mut::<Transform>(m.root) {
        tr.translation = pos;
        tr.scale = Vec3::splat(if boss {
            2.2
        } else if kind == 2 {
            1.3
        } else {
            0.9
        });
    }
    g.enemies.push(Enemy {
        model: m,
        pos,
        hp,
        max: hp,
        kind,
        boss,
        cd: if boss { 3. } else { 1. },
        slow: 0.,
        stun: 0.,
        hits: 0,
        shred: 0.,
    });
}
fn seg_distance(p: Vec3, a: Vec3, b: Vec3) -> f32 {
    let d = b - a;
    let t = ((p - a).dot(d) / d.length_squared().max(0.001)).clamp(0., 1.);
    p.distance(a + d * t)
}
fn update_combat(w: &mut World, a: &Art, g: &mut Game, dt: f32) {
    let mut incoming = vec![];
    let mut hostile = vec![];
    let mut slams = vec![];
    g.flow_tick-=dt;
    if g.flow_tick<=0. {if let Some(nav)=&g.nav {g.flow=nav.flow(g.pos);}g.flow_tick=0.8;}
    let positions: Vec<Vec3> = g.enemies.iter().map(|e| e.pos).collect();
    for (idx, e) in g.enemies.iter_mut().enumerate() {
        e.cd -= dt;
        e.slow = (e.slow - dt).max(0.);
        e.stun = (e.stun - dt).max(0.);
        e.shred = (e.shred - dt).max(0.);
        if e.hp <= 0. {
            continue;
        }
        let delta = g.pos - e.pos;
        let dist = delta.length();
        let dir = delta.normalize_or_zero();
        let ranged = e.kind == 1;
        let desired = if ranged { 9. } else { 1.5 };
        let mut movement = Vec3::ZERO;
        if e.stun <= 0. && dist > desired {
            movement = if let Some(nav)=&g.nav {nav.chase(e.pos,g.pos,&g.flow)}else{dir};
            for (j, p) in positions.iter().enumerate() {
                if idx != j {
                    let d = e.pos - *p;
                    let len = d.length();
                    if len > 0.01 && len < 1.1 {
                        movement += d / len * (1.1 - len) * 1.5;
                    }
                }
            }
            e.pos += movement.normalize_or_zero()
                * (if e.boss { 2.5 } else { 2.1 + g.time * 0.003 })
                * (if e.slow > 0. { 0.45 } else { 1. })
                * dt;
            resolve(&mut e.pos, &g.obstacles, g.nav.as_deref());
        }
        if e.cd <= 0. && e.stun <= 0. {
            if e.boss {
                match g.zone {
                    0 => {
                        for angle in [-0.22, 0., 0.22] {
                            hostile.push((
                                e.pos + Vec3::Y,
                                Quat::from_rotation_y(angle) * dir * 13.,
                                32.,
                            ));
                        }
                        slams.push(g.pos);
                        e.cd = 3.5;
                    }
                    1 => {
                        slams.push(e.pos);
                        slams.push(e.pos + dir * 4.);
                        hostile.push((e.pos + Vec3::Y, dir * 7., 28.));
                        e.cd = 3.;
                    }
                    2 => {
                        slams.push(g.pos);
                        slams.push(g.pos + Vec3::X * 5.);
                        slams.push(g.pos - Vec3::X * 5.);
                        e.cd = 4.;
                    }
                    3 => {
                        e.pos += dir * 4.;
                        resolve(&mut e.pos, &g.obstacles, g.nav.as_deref());
                        slams.push(e.pos);
                        e.cd = 2.8;
                    }
                    _ => {
                        for n in 0..8 {
                            let ang = n as f32 * PI / 4.;
                            hostile.push((
                                e.pos + Vec3::Y,
                                Vec3::new(ang.cos(), 0., ang.sin()) * 9.,
                                28.,
                            ));
                        }
                        slams.push(g.pos);
                        e.cd = 4.;
                    }
                }
            } else if ranged && dist < 15. {
                hostile.push((e.pos + Vec3::Y, dir * 10., 18.));
                e.cd = 2.8;
            } else if dist < 1.8 {
                incoming.push((20. + g.time * 0.12, false));
                if g.inventory.contains(&3075) {
                    e.hp -= 20. + g.stats.armor * 0.3;
                }
                e.cd = 1.;
            }
        }
        if let Some(mut tr) = w.get_mut::<Transform>(e.model.root) {
            tr.translation = e.pos;
            tr.rotation = Quat::from_rotation_y((-dir.x).atan2(-dir.z));
        }
        art::animate(
            w,
            &e.model,
            g.clock + idx as f32 * 0.3,
            movement.length_squared() > 0.1 && e.stun <= 0.,
            ranged,
        );
    }
    for (d, m) in incoming {
        hurt(g, d, m);
    }
    for (p, v, d) in hostile {
        shot(w, a, g, p, v, d, true, 3, 0., false, true, false, 0.);
    }
    for p in slams {
        field(w, a, g, p, 5., 1.2, 1., 65., true, 2, 0., 8);
    }
    let mut hits = vec![];
    let mut blasts = vec![];
    let mut player_hits = vec![];
    for s in &mut g.shots {
        s.life -= dt;
        s.age += dt;
        if s.age<0. {continue}
        if s.age-dt<0. && !s.enemy {league_vfx::emit(w,s.champ,s.spell,"missile",s.pos,s.vel.normalize_or_zero(),Some(s.entity),2.);}
        if let Some(target)=s.target {if let Some(enemy)=g.enemies.iter().find(|e|e.model.root==target&&e.hp>0.) {s.vel=(enemy.pos+Vec3::Y-s.pos).normalize_or_zero()*s.vel.length();}}
        let old = s.pos;
        if (s.age * 24.) as u32 != ((s.age - dt) * 24.) as u32 {
            if s.enemy {vfx::trail(w, s.pos, s.vel, s.color, false, false);}
        }
        if s.returning && s.age > 0.65 {
            if s.age - dt <= 0.65 {
                s.hits.clear();
                league_vfx::stop_bound(w,s.entity);
                league_vfx::emit(w,s.champ,s.spell,"return",s.pos,s.vel.normalize_or_zero(),Some(s.entity),2.);
            }
            s.vel = (g.pos + Vec3::Y - s.pos).normalize_or_zero() * 18.;
            if s.pos.distance(g.pos + Vec3::Y) < 0.5 {
                s.life = 0.;
            }
        }
        s.pos += s.vel * dt;
        if s.enemy {
            if seg_distance(g.pos + Vec3::Y, old, s.pos) < 0.7 {
                player_hits.push(s.raw);
                s.life = 0.;
            }
        } else {
            for (i, e) in g.enemies.iter().enumerate() {
                if e.hp > 0.
                    && !s.hits.contains(&e.model.root)
                    && seg_distance(e.pos + Vec3::Y, old, s.pos) < if e.boss { 1.8 } else { 0.9 }
                {
                    s.hits.push(e.model.root);
                    league_vfx::emit(w,s.champ,s.spell,"impact",e.pos+Vec3::Y,s.vel.normalize_or_zero(),None,0.);
                    if s.radius > 0. {
                        blasts.push((s.pos, s.radius, s.raw, s.magic, s.color));
                        s.life = 0.;
                        break;
                    } else {
                        hits.push((i, s.raw, s.magic, s.stun));
                        if !s.pierce {
                            s.life = 0.;
                            break;
                        }
                    }
                }
            }
        }
        if let Some(mut tr) = w.get_mut::<Transform>(s.entity) {
            tr.translation = s.pos;
            tr.rotation=Quat::from_rotation_arc(Vec3::Y,s.vel.normalize_or_zero());
        }
    }
    for (i, d, m, s) in hits {
        hit(g, i, d, m, s);
    }
    for d in player_hits {
        hurt(g, d, true);
    }
    for (p, r, d, m, c) in blasts {
        aoe(g, p, r, d, m, 0.);
        pulse(w, a, g, p, r, c, 0.45);
    }
    let mut i = 0;
    while i < g.shots.len() {
        if g.shots[i].life <= 0. {
            let s = g.shots.swap_remove(i);
            despawn(w, s.entity);
        } else {
            i += 1;
        }
    }
    let mut areas = vec![];
    let mut harmful = vec![];
    for f in &mut g.fields {
        f.life -= dt;
        f.delay -= dt;
        f.tick -= dt;
        if f.kind == 4 {
            f.pos = g.pos;
        }
        if f.kind == 5 {
            if let Some(e) = g.enemies.iter().min_by(|a, b| {
                a.pos
                    .distance_squared(f.pos)
                    .total_cmp(&b.pos.distance_squared(f.pos))
            }) {
                f.pos += (e.pos - f.pos).normalize_or_zero() * dt * 2.;
            }
        }
        if f.delay <= 0. && f.tick <= 0. {
            if f.kind == 2 {
                if g.pos.distance(f.pos) < f.r {
                    harmful.push(f.damage);
                }
                f.life = 0.;
            } else if f.kind == 1 {
                if g.enemies
                    .iter()
                    .any(|e| e.hp > 0. && e.pos.distance(f.pos) < f.r + 0.6)
                {
                    areas.push((f.pos, f.r + 0.5, f.damage, f.magic, f.stun));
                    f.life = 0.;
                }
            } else {
                areas.push((f.pos, f.r, f.damage, f.magic, f.stun));
                f.tick = 0.7;
            }
        }
        if let Some(mut tr) = w.get_mut::<Transform>(f.entity) {
            tr.translation = f.pos + Vec3::Y * 0.1;

        }
    }
    for (p, r, d, m, s) in areas {
        aoe(g, p, r, d, m, s);
    }
    for d in harmful {
        hurt(g, d, true);
    }
    let mut i = 0;
    while i < g.fields.len() {
        if g.fields[i].life <= 0. {
            let f = g.fields.swap_remove(i);
            despawn(w, f.entity);
        } else {
            i += 1;
        }
    }
    let mut i = 0;
    while i < g.enemies.len() {
        if g.enemies[i].hp <= 0. {
            let e = g.enemies.swap_remove(i);
            let boss = e.boss;
            despawn(w, e.model.root);
            g.kills += 1;
            g.gold += if boss { 500 } else { 8 };
            if g.champ == 0 {
                g.excited = 2.5;
            }
            if g.champ == 5 && g.kills % 20 == 0 {
                g.bonuses[0] += 1;
                g.recompute();
                g.mana = (g.mana + 60.).min(400.);
            }
            let gem = art::root(w, e.pos + Vec3::Y * 0.3);
            art::mesh(
                w,
                a,
                gem,
                3,
                2,
                Vec3::ZERO,
                Vec3::new(0.32, 0.65, 0.32),
                Quat::IDENTITY,
            );
            g.gems.push(Gem {
                entity: gem,
                pos: e.pos,
                xp: if e.kind == 2 { 3 } else { 1 },
            });
            if boss {
                if g.expedition {g.boss_spawned=false;g.duration=g.time+180.;g.message="Rift hunt complete · +500 gold".into();g.events.push("hunt".into());}
                else {g.mode = 5;g.events.push("victory".into());}
            }
            if g.kills % 12 == 0 {
                g.hp = (g.hp + 40.).min(g.stats.hp);
            }
        } else {
            i += 1;
        }
    }
    let mut i = 0;
    while i < g.gems.len() {
        let gem = &mut g.gems[i];
        let d = g.pos - gem.pos;
        if d.length() < 6. {
            gem.pos += d.normalize_or_zero() * dt * 14.;
        }
        if let Some(mut tr) = w.get_mut::<Transform>(gem.entity) {
            tr.translation = gem.pos + Vec3::Y * (0.4 + (g.clock * 3.).sin() * 0.1);
            tr.rotation = Quat::from_rotation_y(g.clock);
        }
        if d.length() < 0.8 {
            let gem = g.gems.swap_remove(i);
            g.xp += gem.xp;
            despawn(w, gem.entity);
        } else {
            i += 1;
        }
    }
    if g.gems.len() > 180 {
        let gem = g.gems.remove(0);
        g.xp += gem.xp;
        despawn(w, gem.entity);
    }
    let mut i = 0;
    while i < g.fx.len() {
        let f = &mut g.fx[i];
        f.life -= dt;
        if let Some(mut tr) = w.get_mut::<Transform>(f.entity) {
            tr.translation = f.pos + Vec3::Y * 0.12;
            tr.scale = Vec3::splat(0.7 + 0.5 * (1. - f.life / f.max));
        }
        if f.life <= 0. {
            let f = g.fx.swap_remove(i);
            despawn(w, f.entity);
        } else {
            i += 1;
        }
    }
    for n in &mut g.numbers {
        n.life -= dt;
        n.pos.y += dt * 0.8;
    }
    g.numbers.retain(|n| n.life > 0.);
}
fn update_camera(w: &mut World, g: &mut Game, inp: &Input, dt: f32) {
    if let Some(id) = g.camera {
        let menu = g.mode == 0;
        let zoom = inp.zoom.clamp(5., 30.);
        let yaw = if g.drill.is_some() { dodge::CAMERA_YAW } else if menu { inp.yaw + 0.25 } else { inp.yaw };
        if g.drill.is_some(){
            if inp.camera_locked || inp.camera_hold {g.camera_focus=g.pos;}
            else {
                if let Some(p)=inp.camera_point {g.camera_focus.x=p[0].clamp(-74.,73.);g.camera_focus.z=p[1].clamp(-74.,73.);}
                let right=Vec3::X;let up=Vec3::Z;
                g.camera_focus+=(right*inp.camera_pan[0]+up*inp.camera_pan[1])*dt;
                g.camera_focus.x=g.camera_focus.x.clamp(-74.,73.);g.camera_focus.z=g.camera_focus.z.clamp(-74.,73.);
                if let Some(nav)=&g.nav{g.camera_focus.y=nav.height(g.camera_focus);}
            }
        }
        let mut target=if g.drill.is_some(){g.camera_focus+Vec3::Y*0.6}else{g.pos+Vec3::Y*1.35};
        let pitch = if menu {
            (inp.pitch - 0.36).clamp(0.08, 1.1)
        } else {
            inp.pitch.clamp(0.16, 1.32)
        };
        let orbit = if menu { zoom * 0.38 } else { zoom };
        let dist = orbit * pitch.cos();
        let height = orbit * pitch.sin();
        let mut desired = target + Vec3::new(yaw.sin() * dist, height, yaw.cos() * dist);
        if menu {
            let rotation=Transform::from_translation(desired).looking_at(target,Vec3::Y).rotation;
            let center=inp.preview_center.map(|v|if v.is_finite(){v.clamp(-2.,2.)}else{0.});
            let shift=-(rotation*Vec3::X)*center[0]*orbit*0.4142*inp.aspect.clamp(0.3,4.)
                -(rotation*Vec3::Y)*center[1]*orbit*0.4142;
            desired+=shift;target+=shift;
        }
        if let Some(mut tr) = w.get_mut::<Transform>(id) {
            tr.translation = if !g.model_ready {desired}else{tr.translation.lerp(desired, 1. - (-dt * 22.).exp())};
            *tr = tr.looking_at(target, Vec3::Y);
            tr.scale=if g.drill.is_some(){view_rules::SCALE}else{Vec3::ONE};
        }
        if let Some(mut camera)=w.get_mut::<Camera>(id){camera.invert_culling=g.drill.is_some();}
        let camera_rotation=w.get::<Transform>(id).map_or(Quat::IDENTITY,|t|t.rotation);
        oracle::highlight(w,g.pos,camera_rotation,g.mode==1&&g.resume_remaining==0.&&inp.champion_highlight);
        let ray = desired - target;
        let flat = Vec2::new(ray.x, ray.z);
        let len = flat.length_squared();
        for (f, mut visibility) in w.query::<(&art::Facade, &mut Visibility)>().iter_mut(w) {
            let d = Vec2::new(f.center.x - target.x, f.center.z - target.z);
            let t = d.dot(flat) / len.max(0.01);
            let blocked = !menu
                && t > 0.
                && t < 1.1
                && (d - flat * t).length() < 5.
                && f.height > target.y + ray.y * t;
            *visibility = if blocked {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            };
        }
        let desired = if inp.quality == 0 {
            Msaa::Off
        } else {
            Msaa::Sample4
        };
        if w.get::<Msaa>(id).is_some_and(|v| *v != desired) {
            w.entity_mut(id).insert(desired);
        }
    }
}
fn publish(w: &World, g: &mut Game) {
    let camera = g.camera.and_then(|e| w.get::<Transform>(e));
    let project = |p: Vec3| -> [f32; 2] {
        if let Some(c) = camera {
            let q = view_rules::view_point(c.rotation, c.scale, p - c.translation);
            if q.z >= -0.1 {
                return [-5., -5.];
            }
            return [q.x / (-q.z * 0.4142), q.y / (-q.z * 0.4142)];
        }
        [-5., -5.]
    };
    let enemies: Vec<_> = g
        .enemies
        .iter()
        .map(|e| json!([e.pos.x, e.pos.z, e.hp / e.max, e.kind, e.boss]))
        .collect();
    let bars: Vec<_> = g
        .enemies
        .iter()
        .filter(|e| e.hp < e.max || e.boss)
        .take(30)
        .map(|e| {
            let p = project(e.pos + Vec3::Y * if e.boss { 5.2 } else { 2.6 });
            json!([p[0], p[1], e.hp / e.max, e.boss])
        })
        .collect();
    let nums: Vec<_> = g
        .numbers
        .iter()
        .map(|n| {
            let p = project(n.pos);
            json!([p[0], p[1], n.text, n.magic, n.life])
        })
        .collect();
    let boss = g
        .enemies
        .iter()
        .find(|e| e.boss)
        .map(|e| json!({"hp":e.hp.max(0.),"max":e.max}));
    let s = g.stats;
    send_state(&json!({"resources":{"entities":w.entities().count_spawned(),"meshes":w.resource::<Assets<Mesh>>().len(),"images":w.resource::<Assets<Image>>().len(),"materials":w.resource::<Assets<StandardMaterial>>().len(),"effects":league_vfx::diagnostics(w)},"controlScreen":project(g.pos+Vec3::Y*2.8),"moveTarget":g.target.map(|t|[t.x,t.z]),"camera":[g.camera_focus.x,g.camera_focus.z],"resume":g.resume_remaining,"drill":dodge::state(w,g),"mobility":training::state(g),"expedition":g.expedition,"explored":g.explored,"bonuses":g.bonuses,"mode":(["menu","play","upgrade","paused","dead","win"][g.mode as usize]),"champ":g.player,"zone":g.zone,"build":g.build,"time":g.time,"duration":g.duration,"hp":g.hp,"maxhp":s.hp,"mana":g.mana,"shield":g.shield,"level":g.level,"xp":g.xp,"need":g.need(),"kills":g.kills,"gold":g.gold,"ranks":g.rank,"cooldowns":g.cd,"items":g.inventory,"choices":g.choices,"stats":{"ad":s.ad,"ap":s.ap,"armor":s.armor,"mr":s.mr,"haste":s.haste,"crit":s.crit,"lethality":s.lethality,"speed":s.speed},"pos":[g.pos.x,g.pos.z],"enemies":enemies,"bars":bars,"numbers":nums,"boss":boss,"rocket":g.rocket,"hammer":g.hammer,"message":g.message,"events":g.events,"trainingReady":g.model_ready&&training::effects_ready(w,g)&&dodge::ready(w,g)&&rift::ready(w),"modelReady":g.model_ready && training::effects_ready(w,g) && (g.zone!=5 || rift::ready(w))}).to_string());
    g.events.clear();
}
