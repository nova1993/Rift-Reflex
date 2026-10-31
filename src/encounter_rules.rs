//! Difficulty changes the director, never the committed missile's speed or path.
pub const UNLOCK: [usize;11] = [0,0,0,6,1,2,5,3,4,7,8];
pub fn roster(tier:usize)->Vec<usize>{(0..UNLOCK.len()).filter(|&i|UNLOCK[i]<=tier.min(10)).collect()}
// Seven distinct walkable positions are guaranteed at every pit arrival.
// Prioritize the newest two threats; rotate the older pool between locations.
pub fn encounter_roster(tier:usize,stage:usize)->Vec<usize>{
    let mut pool=roster(tier);pool.sort_by_key(|&i|std::cmp::Reverse(UNLOCK[i]));
    if pool.len()<=7{return pool;}
    let mut older=pool.split_off(2);let len=older.len();older.rotate_left(stage%len);
    pool.extend(older.into_iter().take(5));pool
}
pub fn ambush_count(tier:usize)->usize{2+tier.min(10)/2}
pub fn interval(tier:usize,seconds:f32,travel:bool)->f32 {
    let base=2.2-tier.min(10) as f32*0.135;
    (base/(1.+seconds.max(0.).min(120.)*0.0035)).max(0.55)*if travel{1.25}else{1.}
}
pub fn lead(tier:usize,windup:f32,distance:f32,speed:f32)->f32 {
    ((windup+distance/speed.max(1.))*tier.min(10) as f32*0.07).min(0.65)
}
pub fn flank_speed(tier:usize)->f32{0.035+tier.min(10) as f32*0.013}
pub fn overtime(phase:u8,stage:usize,remaining:f32)->bool{phase==0&&stage>0&&remaining<=0.}
pub fn windwall_blocks(spell:usize)->bool{spell!=10}
pub fn pressure(enraged:bool)->f32{if enraged{11.}else{1.}}
#[cfg(test)] mod tests {
 use super::*;
 #[test] fn higher_tiers_add_champions_without_removing_earlier_threats(){
  assert_eq!(roster(0),vec![0,1,2]);assert!(roster(3).contains(&7));assert!(roster(4).contains(&8));
  for t in 1..=10{for s in roster(t-1){assert!(roster(t).contains(&s));}assert!(interval(t,60.,false)<interval(t-1,60.,false));assert!(ambush_count(t)>=ambush_count(t-1));}
 }
 #[test] fn ultimate_roster_and_windwall_preserve_body_versus_missile_rules(){assert!(!roster(6).contains(&9));assert!(roster(7).contains(&9));assert!(!roster(7).contains(&10));assert!(roster(8).contains(&10));assert!(windwall_blocks(9));assert!(!windwall_blocks(10));}
 #[test] fn new_ultimates_cannot_be_lost_to_crowded_pit_placement(){for stage in 0..3{let pool=encounter_roster(8,stage);assert_eq!(pool.len(),7);assert!(pool.contains(&9)&&pool.contains(&10));let mut unique=pool.clone();unique.sort();unique.dedup();assert_eq!(unique.len(),7);}assert_ne!(encounter_roster(8,0),encounter_roster(8,1));}
 #[test] fn travel_remains_dodgeable_and_prediction_is_bounded(){assert_eq!(lead(0,0.6,12.,12.),0.);assert!(lead(10,0.6,12.,12.)<=0.65);assert!(interval(10,120.,true)>interval(10,120.,false));assert!(ambush_count(0)>0);}
 #[test] fn pit_clock_zero_triggers_exactly_one_thousand_percent_more_pressure(){assert!(!overtime(0,1,0.001));assert!(overtime(0,1,0.));assert!(overtime(0,2,0.));assert!(!overtime(1,1,0.));assert!(!overtime(0,0,0.));assert_eq!((pressure(true)-1.)*100.,1000.);}
}
