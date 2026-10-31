//! Trainer follow-up timing; the initial missile is the single scored hit.
pub const WINDUP:f32=0.6;
pub const SPEED:f32=20.;
pub const LANDING_GAP:f32=0.7;
pub const FEAR_SECONDS:f32=1.5;
pub fn step(pos:[f32;2],target:[f32;2],dt:f32)->([f32;2],bool){
 let dx=target[0]-pos[0];let dz=target[1]-pos[1];let distance=dx.hypot(dz);
 let travel=(distance-LANDING_GAP).max(0.).min(SPEED*dt.max(0.));
 let next=if distance>0.001{[pos[0]+dx/distance*travel,pos[1]+dz/distance*travel]}else{pos};
 (next,distance-travel<=LANDING_GAP+0.001)
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn lunge_tracks_a_moving_target_and_cannot_overshoot(){let (p,done)=step([0.,0.],[10.,0.],0.1);assert_eq!(p,[2.,0.]);assert!(!done);let(p,done)=step(p,[2.,5.],0.1);assert_eq!(p,[2.,2.]);assert!(!done);let(p,done)=step(p,[2.,5.],1.);assert!(done);assert!((p[1]-4.3).abs()<0.001);}
 #[test]fn paused_lunge_and_contact_are_stable(){assert_eq!(step([0.,0.],[10.,0.],0.),([0.,0.],false));assert_eq!(step([0.,0.],[0.,0.],1.),([0.,0.],true));}
}
