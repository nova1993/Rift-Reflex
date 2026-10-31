use bevy::prelude::*;
pub fn normal(position:Vec3,aim:Option<Vec3>,facing:Vec3)->Vec3{
    let direction=(aim.unwrap_or(position+facing)-position).with_y(0.);
    if direction.length_squared()>0.0001{direction.normalize()}else{facing.with_y(0.).normalize_or(Vec3::Z)}
}
// Source wall meshes are already Y-up. Their authored 90-degree rotations
// leave the long edge along local Z; turn that edge across the cast normal.
pub fn mesh_rotation(normal:Vec3,authored:Quat)->Quat{
    Quat::from_rotation_y(normal.x.atan2(normal.z)+std::f32::consts::FRAC_PI_2)*authored
}
pub fn ground_rotation(normal:Vec3)->Quat{
    Quat::from_rotation_y(normal.x.atan2(normal.z))*Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)*Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)
}
#[cfg(test)] mod tests{
 use super::*;
 #[test] fn wall_faces_cursor_and_spans_perpendicular_at_every_heading(){
  let authored=Quat::from_euler(EulerRot::ZYX,std::f32::consts::FRAC_PI_2,std::f32::consts::FRAC_PI_2,std::f32::consts::FRAC_PI_2);
  for i in 0..16{let a=i as f32*std::f32::consts::TAU/16.;let dir=Vec3::new(a.sin(),0.,a.cos());let n=normal(Vec3::ZERO,Some(dir*8.),-dir);assert!(n.dot(dir)>0.999);let r=mesh_rotation(n,authored);assert!((r*Vec3::X).dot(n).abs()<0.001);assert!((r*Vec3::Y).y>0.999);assert!((ground_rotation(n)*Vec3::Z).y.abs()>0.999);}
 }
}
