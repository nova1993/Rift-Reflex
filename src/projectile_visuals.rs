use bevy::prelude::*;

// These missile systems are authored with local +Y as travel. The SCB
// vertices themselves stay unchanged: Jinx is long on Y, Ashe is long on -Z
// before its authored 90-degree X birth rotation.
pub fn flight_frame(direction: Vec3) -> Quat {
    Quat::from_rotation_y(direction.x.atan2(direction.z))
        * Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)
}
pub fn mesh_rotation(direction: Vec3, birth: Vec3, spin: Vec3) -> Quat {
    let radians = std::f32::consts::PI / 180.;
    let birth = birth * radians;
    let spin = spin * radians;
    flight_frame(direction)
        * Quat::from_euler(EulerRot::ZYX, birth.z, birth.y, birth.x)
        * Quat::from_euler(EulerRot::ZYX, spin.z, spin.y, spin.x)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn volley_follow_roots_keep_each_arrow_horizontal_and_aligned(){
        for heading in 0..16{let a=heading as f32*std::f32::consts::TAU/16.;let center=Vec3::new(a.sin(),0.,a.cos());
            for angle in crate::arena_rules::volley_angles(){let ray=Quat::from_rotation_y(angle)*center;let root=Quat::from_rotation_arc(Vec3::Y,ray);let followed=root*Vec3::Y;
                let nose=mesh_rotation(followed,Vec3::new(90.,0.,0.),Vec3::ZERO)*-Vec3::Z;
                assert!(nose.dot(ray)>0.9999);assert!(nose.y.abs()<0.0001);
            }
        }
    }
    #[test]
    fn original_missile_axes_stay_aligned_at_every_heading_and_roll() {
        for heading in 0..16 {
            let angle = heading as f32 * std::f32::consts::TAU / 16.;
            let direction = Vec3::new(angle.sin(), 0., angle.cos());
            let rocket = mesh_rotation(direction, Vec3::new(0., -120., 0.), Vec3::ZERO) * Vec3::Y;
            assert!(rocket.dot(direction) > 0.9999);
            let peacemaker=mesh_rotation(-direction,Vec3::new(-90.,180.,180.),Vec3::ZERO)*Vec3::Z;
            assert!(peacemaker.dot(direction)>0.9999,"Caitlyn's projectile must point along its travel, not into the sky");
            for roll in [0., 45., 90., 180., 270., 360., 720.] {
                let arrow = mesh_rotation(direction, Vec3::new(90., 0., 0.), Vec3::new(0., 0., roll)) * -Vec3::Z;
                assert!(arrow.dot(direction) > 0.9999, "arrow nose must never tumble away from its path");
                assert!(arrow.y.abs() < 0.0001);
            }
        }
    }
}
