//! Conservative world bounds against the real (including mirrored) camera.
use bevy::prelude::*;
pub fn in_view(min:Vec3,max:Vec3,clip:Mat4,margin:f32)->bool{
    let lo=min-Vec3::splat(margin);let hi=max+Vec3::splat(margin);
    let corners:[Vec4;8]=std::array::from_fn(|i|clip*Vec4::new(if i&1==0{lo.x}else{hi.x},if i&2==0{lo.y}else{hi.y},if i&4==0{lo.z}else{hi.z},1.));
    // WebGPU clip space. A box crossing the camera is kept conservatively.
    !(corners.iter().all(|p|p.x < -p.w)||corners.iter().all(|p|p.x>p.w)
      ||corners.iter().all(|p|p.y < -p.w)||corners.iter().all(|p|p.y>p.w)
      ||corners.iter().all(|p|p.z<0.)||corners.iter().all(|p|p.z>p.w))
}
pub fn near(min:Vec3,max:Vec3,p:Vec3,radius:f32)->bool{
    let x=p.x.clamp(min.x,max.x);let z=p.z.clamp(min.z,max.z);
    Vec2::new(p.x-x,p.z-z).length_squared()<=radius*radius
}
#[cfg(test)] mod tests{
 use super::*;
 #[test] fn visible_and_crossing_boxes_are_kept(){assert!(in_view(Vec3::splat(-2.),Vec3::splat(2.),Mat4::IDENTITY,0.));assert!(in_view(Vec3::new(-0.5,-0.5,0.1),Vec3::splat(0.5),Mat4::IDENTITY,0.));assert!(!in_view(Vec3::splat(3.),Vec3::splat(4.),Mat4::IDENTITY,0.));}
 #[test] fn nearby_ground_ignores_height_and_margin_prefetches(){assert!(near(Vec3::ZERO,Vec3::ONE,Vec3::new(2.,100.,0.),1.));assert!(!near(Vec3::ZERO,Vec3::ONE,Vec3::new(3.,0.,0.),1.));assert!(in_view(Vec3::splat(1.1),Vec3::splat(2.),Mat4::IDENTITY,0.2));}
}
