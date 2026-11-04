//! Difficulty changes the director, never the committed missile's speed or path.
// 99 keeps the other reference-only spells out of ranked encounters.
// Xerath W enters at Silver, R at Master, and both remain above those tiers.
pub const UNLOCK: [usize;18] = [0,0,0,6,1,2,5,3,4,7,8,99,99,99,3,8,99,99];
pub fn roster(tier:usize)->Vec<usize>{(0..UNLOCK.len()).filter(|&i|UNLOCK[i]<=tier.min(10)).collect()}
// Seven distinct walkable positions are guaranteed at every pit arrival.
// Prioritize the newest three threats; rotate the older pool between locations.
pub fn encounter_roster(tier:usize,stage:usize)->Vec<usize>{
    let mut pool=roster(tier);pool.sort_by_key(|&i|std::cmp::Reverse(UNLOCK[i]));
    if pool.len()<=7{return pool;}
    let mut older=pool.split_off(3);let len=older.len();older.rotate_left(stage%len);
    pool.extend(older.into_iter().take(4));pool
}
pub fn ambush_count(tier:usize)->usize{2+tier.min(10)/2}
// Trainer director settings. Player cooldowns and missile physics stay authored.
pub const CADENCE:[f32;11]=[1.95,1.8,1.65,1.5,1.35,1.18,1.02,0.88,0.65,0.52,0.42];
pub const RECOVERY_SCALE:[f32;11]=[0.95,0.90,0.85,0.78,0.70,0.62,0.54,0.46,0.36,0.30,0.24];
pub fn interval(tier:usize,seconds:f32,travel:bool)->f32 {
    (CADENCE[tier.min(10)]/(1.+seconds.max(0.).min(180.)*0.004)).max(0.25)*if travel{1.2}else{1.}
}
pub fn enemy_cooldown(tier:usize,authored:f32)->f32 {
    let t=tier.min(10);let ultimate_cap=[100.,90.,80.,65.,50.,38.,30.,24.,18.,16.,14.][t];
    (authored.min(ultimate_cap)*RECOVERY_SCALE[t]).max(1.2)
}
pub fn lead(tier:usize,windup:f32,distance:f32,speed:f32)->f32 {
    let accuracy=[0.08,0.16,0.25,0.34,0.43,0.53,0.63,0.72,0.85,0.94,1.0][tier.min(10)];
    ((windup+distance/speed.max(1.))*accuracy).min(0.9)
}
pub fn aim_mix(tier:usize,cast:u32)->f32 {if tier>=8{[1.,0.55,0.,0.85][cast as usize%4]}else{1.}}
pub fn volley(tier:usize,cast:u32,seconds:f32)->usize {
    if seconds<6.{1}else if tier>=9 && cast%3==0{3}else if tier>=8 || tier>=4 && cast%3==0{2}else{1}
}
pub fn flank_speed(tier:usize)->f32{0.035+tier.min(10) as f32*0.013}
pub fn overtime(phase:u8,stage:usize,remaining:f32)->bool{phase==0&&stage>0&&remaining<=0.}
pub fn windwall_blocks(spell:usize)->bool{spell!=10&&!crate::arena_rules::stationary(spell)}
pub fn pressure(enraged:bool)->f32{if enraged{11.}else{1.}}
/// Overtime adds real, long-range pressure from stationary brush casters.
/// Keep authored missile range/speed; only the director's cadence changes.
pub const SIEGE_SPELLS:[usize;3]=[3,6,15];
pub fn siege(enraged:bool,travel:bool,spell:usize)->bool{enraged&&travel&&SIEGE_SPELLS.contains(&spell)}
pub fn cast_range(authored:f32,enraged:bool,travel:bool,spell:usize)->f32{
    if siege(enraged,travel,spell){authored}else{authored.min(12.5)}
}
#[cfg(test)] mod tests {
 use super::*;
 #[test] fn overtime_globals_reach_a_player_waiting_at_the_previous_objective(){
  for spell in SIEGE_SPELLS{assert!(cast_range(50.,true,true,spell)>30.);assert_eq!(cast_range(50.,false,true,spell),12.5);assert!(!siege(true,false,spell));}
  assert_eq!(cast_range(13.,true,true,1),12.5);
 }
 #[test] fn xerath_ground_strikes_unlock_in_ranked_tiers(){assert!(!roster(2).contains(&14));for t in 3..=10{assert!(roster(t).contains(&14));}assert!(!roster(7).contains(&15));for t in 8..=10{assert!(encounter_roster(t,0).contains(&15));}for i in [11,12,13,16,17]{assert!(!roster(10).contains(&i));}assert!(!windwall_blocks(14)&&!windwall_blocks(15));}
 #[test] fn higher_tiers_add_champions_without_removing_earlier_threats(){
  assert_eq!(roster(0),vec![0,1,2]);assert!(roster(3).contains(&7));assert!(roster(4).contains(&8));
  for t in 1..=10{for s in roster(t-1){assert!(roster(t).contains(&s));}assert!(interval(t,60.,false)<interval(t-1,60.,false));assert!(ambush_count(t)>=ambush_count(t-1));}
 }
 #[test] fn ultimate_roster_and_windwall_preserve_body_versus_missile_rules(){assert!(!roster(6).contains(&9));assert!(roster(7).contains(&9));assert!(!roster(7).contains(&10));assert!(roster(8).contains(&10));assert!(windwall_blocks(9));assert!(!windwall_blocks(10));}
 #[test] fn new_ultimates_cannot_be_lost_to_crowded_pit_placement(){for stage in 0..3{let pool=encounter_roster(8,stage);assert_eq!(pool.len(),7);assert!(pool.contains(&9)&&pool.contains(&10));let mut unique=pool.clone();unique.sort();unique.dedup();assert_eq!(unique.len(),7);}assert_ne!(encounter_roster(8,0),encounter_roster(8,1));}
 #[test] fn travel_remains_dodgeable_and_prediction_is_bounded(){assert!(lead(0,0.6,12.,12.)<0.2);assert!(lead(10,0.6,12.,12.)<=0.9);assert!(interval(10,120.,true)>interval(10,120.,false));assert!(ambush_count(0)>0);}
 #[test] fn every_rank_increases_real_cast_pressure(){for t in 1..=10{assert!(enemy_cooldown(t,8.)<enemy_cooldown(t-1,8.));assert!(enemy_cooldown(t,120.)<enemy_cooldown(t-1,120.));assert!(lead(t,0.25,8.,20.)>lead(t-1,0.25,8.,20.));}for t in 0..=10{assert!(interval(t,180.,false)>=0.25);assert!(enemy_cooldown(t,5.)>=1.2);}}
 #[test] fn apex_requires_more_than_repeating_one_dodge(){assert_eq!(volley(0,3,60.),1);assert_eq!(volley(8,4,60.),2);assert_eq!(volley(10,3,60.),3);assert_eq!(volley(10,3,0.),1);assert_eq!(aim_mix(10,2),0.);assert_eq!(aim_mix(10,0),1.);}
 #[test] fn pit_clock_zero_triggers_exactly_one_thousand_percent_more_pressure(){assert!(!overtime(0,1,0.001));assert!(overtime(0,1,0.));assert!(overtime(0,2,0.));assert!(!overtime(1,1,0.));assert!(!overtime(0,0,0.));assert_eq!((pressure(true)-1.)*100.,1000.);}
}
