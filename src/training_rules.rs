// Skill points follow level gates; champion level is not an ability rank.
pub fn ranks(player: usize, level: u32) -> [u32; 4] {
    let mut r = [0; 4];
    if player == 8 { r[3] = 1; }
    let order = match player { 3 => [2,0,1], 6 => [0,2,1], 9 => [2,1,0], 10 => [2,0,1], _ => [0,2,1] };
    for l in 1..=level.clamp(1,18) {
        if [6,11,16].contains(&l) { r[3] += 1; continue; }
        let cap = l.div_ceil(2).min(5);
        let slot = if l <= 3 { order[(l-1) as usize] } else { *order.iter().find(|&&s| r[s] < cap).unwrap_or(&order[2]) };
        r[slot] += 1;
    }
    r
}
pub fn stage(time: f32) -> u32 { ((time.max(0.) / 10.).floor() as u32 + 1).min(18) }
pub fn vi_charge_fraction(seconds:f32)->f32 {(seconds/1.25).clamp(0.,1.)}
pub fn vi_dash_range(seconds:f32)->f32 {2.5+4.75*vi_charge_fraction(seconds)}
pub fn guides(difficulty: usize) -> bool { difficulty == 0 }
pub fn fake_cast(difficulty: usize, roll: f32) -> bool { difficulty == 3 && roll < 0.24 }
pub fn interval(difficulty: usize, stage: u32) -> f32 {
    ([2.0,1.55,1.2,1.05][difficulty.min(3)] / (1. + (stage.saturating_sub(1)) as f32 * 0.045)).max(0.48)
}
// Intersection of a swept missile with an oriented finite wall, including thickness.
pub fn wall_hit(from: [f32;2], to: [f32;2], center: [f32;2], normal: [f32;2], half_width: f32, radius: f32) -> bool {
    let a=[from[0]-center[0],from[1]-center[1]];
    let b=[to[0]-center[0],to[1]-center[1]];
    let da=a[0]*normal[0]+a[1]*normal[1]; let db=b[0]*normal[0]+b[1]*normal[1];
    if da.min(db)>radius || da.max(db)< -radius { return false; }
    let t=if (da-db).abs()>0.00001 {(da/(da-db)).clamp(0.,1.)}else{0.};
    let x=a[0]+(b[0]-a[0])*t; let z=a[1]+(b[1]-a[1])*t;
    (-x*normal[1]+z*normal[0]).abs() <= half_width+radius
}
#[cfg(test)] mod tests {
    use super::*;
    #[test] fn charge_range_is_bounded_and_monotonic(){assert_eq!(vi_dash_range(0.),2.5);assert_eq!(vi_dash_range(1.25),7.25);assert_eq!(vi_dash_range(4.),7.25);assert!(vi_dash_range(0.6)>vi_dash_range(0.2));}
    #[test] fn caitlyn_starts_with_net(){assert_eq!(ranks(3,1),[0,0,1,0]);assert_eq!(ranks(1,1),[1,0,0,0]);}
    #[test] fn ranks_obey_level_gates_and_point_budget(){for p in 0..=10 {for l in 1..=18 {let r=ranks(p,l);assert_eq!(r.iter().sum::<u32>(),l+u32::from(p==8));for k in 0..3 {assert!(r[k]<=l.div_ceil(2).min(5));}assert_eq!(r[3],u32::from(l>=6)+u32::from(l>=11)+u32::from(l>=16)+u32::from(p==8));}}}
    #[test] fn only_newbie_has_guides(){assert!(guides(0));for d in 1..=3 {assert!(!guides(d));}}
    #[test] fn only_master_fakes(){for d in 0..3{assert!(!fake_cast(d,0.));}assert!(fake_cast(3,0.1));assert!(!fake_cast(3,0.9));}
    #[test] fn pressure_increases_but_is_bounded(){assert!(interval(2,18)<interval(2,1));assert!(interval(3,18)>=0.48);assert_eq!(stage(999.),18);}
    #[test] fn wall_blocks_fast_crossing_but_not_outside_edge(){assert!(wall_hit([-4.,0.],[4.,0.],[0.,0.],[1.,0.],2.,0.3));assert!(!wall_hit([-4.,4.],[4.,4.],[0.,0.],[1.,0.],2.,0.3));}
}
