// Collision is swept in relative space: neither a fast missile nor a moving
// player can tunnel through the other between two rendered frames.
pub fn swept_hit(
    player_from: [f32; 2],
    player_to: [f32; 2],
    shot_from: [f32; 2],
    shot_to: [f32; 2],
    radius: f32,
) -> bool {
    let a = [shot_from[0] - player_from[0], shot_from[1] - player_from[1]];
    let b = [shot_to[0] - player_to[0], shot_to[1] - player_to[1]];
    let d = [b[0] - a[0], b[1] - a[1]];
    let length = d[0] * d[0] + d[1] * d[1];
    let t = if length > 0.000001 {
        (-(a[0] * d[0] + a[1] * d[1]) / length).clamp(0., 1.)
    } else {
        0.
    };
    (a[0] + d[0] * t).powi(2) + (a[1] + d[1] * t).powi(2) <= radius * radius
}
pub fn step_toward(from: [f32; 2], target: [f32; 2], distance: f32) -> [f32; 2] {
    let d = [target[0] - from[0], target[1] - from[1]];
    let length = (d[0] * d[0] + d[1] * d[1]).sqrt();
    if length <= distance.max(0.) || length < 0.00001 {
        target
    } else {
        [
            from[0] + d[0] / length * distance.max(0.),
            from[1] + d[1] / length * distance.max(0.),
        ]
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fast_shot_crosses_player_between_frames() {
        assert!(swept_hit([0., 0.], [0., 0.], [-2., 0.], [2., 0.], 0.5));
    }
    #[test]
    fn player_can_cross_a_projectile_between_frames() {
        assert!(swept_hit([0., -2.], [0., 2.], [0., 0.], [0., 0.], 0.5));
    }
    #[test]
    fn parallel_paths_are_a_true_miss() {
        assert!(!swept_hit([0., 0.], [2., 0.], [0., 1.], [2., 1.], 0.5));
    }
    #[test]
    fn simultaneous_crossing_not_just_intersecting_paths() {
        assert!(!swept_hit([-2., 0.], [2., 0.], [0., 1.], [0., 3.], 0.3));
    }
    #[test]
    fn short_click_stops_without_overshoot() {
        assert_eq!(step_toward([0., 0.], [0.03, 0.], 0.1), [0.03, 0.]);
    }
    #[test]
    fn diagonal_speed_is_not_faster() {
        let p = step_toward([0., 0.], [4., 4.], 1.);
        assert!((p[0] * p[0] + p[1] * p[1] - 1.).abs() < 0.00001);
    }
}
