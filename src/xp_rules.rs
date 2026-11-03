//! The moving bonus zone never replaces the route objective or its boundary.
pub const RADIUS:f32=3.;
pub fn offset(seconds:f32,tier:usize)->[f32;2]{
 let t=seconds.max(0.);let tier=tier.min(10) as f32;
 let amplitude=(t/12.).min(1.)*(0.8+tier*0.16+(t/180.).min(1.)*0.5);
 let phase=t*(0.12+tier*0.018)+t*t.min(180.)*0.0002;
 [phase.sin()*amplitude,(phase*0.71).sin()*amplitude*0.7]
}
pub fn reward(distance:f32,active:bool)->u32{
 if !active||!distance.is_finite(){return 10;}
 10+((1.-((distance-RADIUS)/3.).clamp(0.,1.))*20.).round() as u32
}
#[cfg(test)] mod tests{
 use super::*;
 #[test] fn inside_near_and_far_rewards(){assert_eq!(reward(0.,true),30);assert_eq!(reward(3.,true),30);assert_eq!(reward(4.5,true),20);assert_eq!(reward(6.,true),10);assert_eq!(reward(0.,false),10);}
 #[test] fn zone_stays_near_objective_and_never_jumps(){for tier in 0..11{assert_eq!(offset(0.,tier),[0.,0.]);for n in 1..10800{let a=offset(n as f32/60.,tier);let b=offset((n-1) as f32/60.,tier);assert!(a[0].hypot(a[1])<4.);assert!((a[0]-b[0]).hypot(a[1]-b[1])<0.05);}}}
}
