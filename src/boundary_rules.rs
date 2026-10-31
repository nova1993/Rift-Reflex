use bevy::prelude::*;
pub const RETURN_SECONDS:f32=6.;
pub fn inside_route(pos:Vec3,route:&[Vec3],radius:f32)->bool{
 route.iter().any(|p|(*p-pos).with_y(0.).length()<=radius)||route.windows(2).any(|pair|{
  let a=pair[0].with_y(0.);let delta=(pair[1]-pair[0]).with_y(0.);
  let t=((pos.with_y(0.)-a).dot(delta)/delta.length_squared().max(0.0001)).clamp(0.,1.);
  (pos.with_y(0.)-a-delta*t).length()<=radius
 })
}
pub fn allowed(pos:Vec3,objective:Vec3,phase:u8,route:&[Vec3])->bool{
 let distance=(pos-objective).with_y(0.).length();
 if phase==1{distance<=16.}else{distance<=14.||inside_route(pos,route,7.5)}
}
pub fn boundary_time(outside:f32,inside:bool,dt:f32)->f32{if inside{0.}else{outside+dt}}
#[cfg(test)] mod tests{
 use super::*;
 #[test] fn routes_allow_travel_but_not_escape(){let route=[Vec3::ZERO,Vec3::new(0.,0.,30.),Vec3::new(30.,0.,30.)];assert!(allowed(Vec3::new(3.,0.,12.),route[2],0,&route));assert!(!allowed(Vec3::new(30.,0.,0.),route[2],0,&route));assert!(!allowed(route[0],route[2],1,&route));assert!(allowed(route[2]+Vec3::X*15.,route[2],1,&route));}
 #[test] fn returning_resets_grace_and_six_seconds_expires(){let mut t=0.;for _ in 0..60{t=boundary_time(t,false,0.1);}assert!(t>=RETURN_SECONDS-0.001);assert_eq!(boundary_time(t,true,0.1),0.);}
}
