use bevy::prelude::*;

// The extracted League terrain/navigation keep their original X/Z coordinates:
// +X is minimap-right, +Z is minimap-up. A normal right-handed camera cannot
// preserve both directions. Reflect the view (with Camera::invert_culling),
// not the map data, and use the same transform for aiming and HUD projection.
pub const YAW: f32 = std::f32::consts::PI;
pub const SCALE: Vec3 = Vec3::new(-1., 1., 1.);
pub fn ray(rotation: Quat, scale: Vec3, point: [f32; 2], aspect: f32) -> Vec3 {
    rotation * (scale * Vec3::new(point[0] * aspect.max(0.4) * 0.4142, point[1] * 0.4142, -1.))
}
pub fn view_point(rotation: Quat, scale: Vec3, offset: Vec3) -> Vec3 {
    (rotation.inverse() * offset) / scale
}
