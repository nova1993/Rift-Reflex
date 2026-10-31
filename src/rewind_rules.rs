use bevy::prelude::*;
/// Sample the recorded route by timestamp, preserving corners and wall crossings.
pub fn sample(history:&[(f32,Vec3,f32)],at:f32)->Option<Vec3>{
 let first=history.first()?;let last=history.last()?;
 if at<=first.0{return Some(first.1);}if at>=last.0{return Some(last.1);}
 let i=history.partition_point(|p|p.0<at);let a=history[i-1];let b=history[i];
 Some(a.1.lerp(b.1,((at-a.0)/(b.0-a.0).max(0.00001)).clamp(0.,1.)))
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn rewind_follows_corner_not_a_straight_shortcut(){let h=[(0.,Vec3::ZERO,1.),(2.,Vec3::X*4.,1.),(4.,Vec3::new(4.,0.,4.),1.)];assert_eq!(sample(&h,1.),Some(Vec3::X*2.));assert_eq!(sample(&h,3.),Some(Vec3::new(4.,0.,2.)));assert_eq!(sample(&h,-1.),Some(Vec3::ZERO));assert_eq!(sample(&h,10.),Some(h[2].1));assert_eq!(sample(&[],0.),None);}
}
