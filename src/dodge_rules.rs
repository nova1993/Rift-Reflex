// Collision is swept in relative space: neither a fast missile nor a moving
// player can tunnel through the other between two rendered frames.
pub fn approaching(player:[f32;2], shot:[f32;2], direction:[f32;2], radius:f32)->bool {
    // A global missile keeps its original lifetime/VFX, but stops occupying an
    // encounter pressure slot once it has safely passed the player.
    (player[0]-shot[0])*direction[0]+(player[1]-shot[1])*direction[1]>=-radius-1.
}
pub fn travel_is_timed(tier:usize)->bool {tier>0}
// A clean miss is counted when the missile passes the player, never on a
// cancelled cast, wind-wall block, or late projectile lifetime expiry.
#[derive(Default)]
pub struct DodgeMilestones {pub clean:u32,pub jukes:u32,window:Vec<f32>}
impl DodgeMilestones {
    pub fn record(&mut self,now:f32){
        self.clean+=1;
        self.window.retain(|t|now-*t<=8.);
        self.window.push(now);
        if self.window.len()>=5 {self.jukes+=1;self.window.clear();}
    }
}
pub fn hit_failure(hits:u32,limit:u32)->Option<String> {
    if hits>limit {Some(format!("Hit limit exceeded — {hits} / {limit}"))}
    else {None}
}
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
    fn juke_windows_require_five_distinct_misses_within_eight_seconds(){
        let mut m=DodgeMilestones::default();
        for t in [0.,2.,4.,6.,8.] {m.record(t);}
        assert_eq!((m.clean,m.jukes),(5,1));
        for t in [20.,23.,26.,29.,32.] {m.record(t);}
        assert_eq!((m.clean,m.jukes),(10,1));
        m.record(33.);m.record(34.);assert_eq!(m.jukes,2);
    }
    #[test]
    fn global_shot_behind_player_does_not_block_new_casts() {
        assert!(approaching([0.,0.],[-8.,0.],[1.,0.],1.3));
        assert!(approaching([0.,0.],[1.,0.],[1.,0.],1.3));
        assert!(!approaching([0.,0.],[4.,0.],[1.,0.],1.3));
        assert!(!approaching([0.,0.],[0.,-4.],[0.,-1.],1.3));
    }
    #[test]
    fn beginner_travel_is_not_a_hidden_failure_timer() {
        assert!(!travel_is_timed(0));assert!(travel_is_timed(1));
    }
    #[test]
    fn every_skillshot_including_ashe_uses_the_hit_allowance() {
        assert!(swept_hit([0.,0.],[0.,0.],[-2.,0.],[2.,0.],1.75));
        assert!(hit_failure(1,8).is_none());
        assert!(hit_failure(0,8).is_none());
        assert!(hit_failure(8,8).is_none());
        assert_eq!(hit_failure(9,8).as_deref(),Some("Hit limit exceeded — 9 / 8"));
    }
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
