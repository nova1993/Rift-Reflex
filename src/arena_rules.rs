//! Arena-only training balance. These values do not alter ranked challenges.
pub const RADIUS:f32=15.;
pub fn health(value:u32)->u32 {match value{1|3|5=>value,_=>3}}
pub fn wave(seconds:f32)->usize {(seconds.max(0.)/30.) as usize+1}
pub fn tier(seconds:f32,hard:bool)->usize {((wave(seconds)-1)/2+if hard{3}else{0}).min(10)}
pub fn roster(seconds:f32)->Vec<usize> {
    // Start with readable binds; introduce faster shots, then ultimates.
    let order=[4,5,0,7,1,2,8,6,3,9,10];
    order[..(2+(wave(seconds)-1)/2).min(order.len())].to_vec()
}
pub fn multiplier(streak:u32,hard:bool,hp:u32)->f32 {
    (1.+(streak/3).min(8) as f32*0.25)*if hard{1.25}else{1.}*match hp{1=>1.25,5=>0.85,_=>1.}
}
pub fn heal(hp:u32,max:u32)->u32 {(hp+1).min(max)}
pub fn near_miss(distance:f32,hit_radius:f32)->bool {distance>hit_radius&&distance<=hit_radius+0.7}
pub fn ranged(champ:usize,cougar:bool)->bool {matches!(champ,0|3|4|5|7|11)||(champ==8&&!cougar)}
pub fn attack_range(champ:usize,cougar:bool)->f32 {if champ==11{5.5}else if ranged(champ,cougar){6.5}else{2.1}}
#[cfg(test)] mod tests {
 use super::*;
 #[test] fn supported_health_and_healing_are_bounded(){assert_eq!(health(0),3);assert_eq!(health(999),3);assert_eq!(heal(3,3),3);assert_eq!(heal(0,3),1);}
 #[test] fn escalating_rosters_keep_earlier_casters(){assert_eq!(roster(0.),vec![4,5]);for t in [60.,120.,240.,600.]{assert!(roster(t).len()>=roster(t-30.).len());}assert!(tier(60.,true)>tier(60.,false));assert_eq!(tier(9999.,true),10);}
 #[test] fn close_pass_is_not_collision_or_far_miss(){assert!(!near_miss(0.4,0.5));assert!(!near_miss(0.5,0.5));assert!(near_miss(0.8,0.5));assert!(!near_miss(3.,0.5));}
 #[test] fn multiplier_rewards_risk_and_caps_streak(){assert!(multiplier(6,true,1)>multiplier(0,false,3));assert_eq!(multiplier(24,false,3),multiplier(500,false,3));}
}
