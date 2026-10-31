//! Endless survival uses fixed lives and escalating waves; it never awards ranks.
pub const WAVE_SECONDS:f32=30.;
pub const HIT_ALLOWANCE:u32=8;
pub fn wave(seconds:f32)->usize{(seconds.max(0.)/WAVE_SECONDS).floor() as usize+1}
pub fn tier(start:usize,seconds:f32)->usize{(start+wave(seconds)-1).min(10)}
pub fn pressure(seconds:f32)->f32{(1.+(seconds-300.).max(0.)/240.).min(2.5)}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn waves_keep_growing_after_tier_cap(){assert_eq!(wave(29.9),1);assert_eq!(wave(30.),2);assert_eq!(wave(3600.),121);assert_eq!(tier(3,60.),5);assert_eq!(tier(8,300.),10);assert_eq!(pressure(300.),1.);assert!(pressure(600.)>1.);assert_eq!(pressure(3600.),2.5);}
}
