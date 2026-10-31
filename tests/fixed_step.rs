#[path="../src/dodge_rules.rs"]mod rules;
// The accumulator is driven by each render cadence; the same timestamped
// simulation commands must produce identical swept hits and movement.
fn simulate(fps:u32)->([f32;2],u32,u32){
 let dt=1f64/60.;let mut acc=0.;let mut ticks=0;let mut pos=[0.,0.];let mut hits=0;let mut shot=[-4.,0.];
 for _ in 0..fps*12{acc+=1./fps as f64;while acc+1e-10>=dt{acc-=dt;
  let target=match ticks/90%4{0=>[4.,0.],1=>[4.,4.],2=>[-4.,4.],_=>[-4.,0.]};
  let next=rules::step_toward(pos,target,3.45/60.);let nextshot=[shot[0]+33./60.,shot[1]];
  if rules::swept_hit(pos,next,shot,nextshot,0.75){hits+=1;}
  shot=if nextshot[0]>12.{[-12.,(ticks%7)as f32]}else{nextshot};pos=next;ticks+=1;
 }}(pos,hits,ticks)
}
#[test]fn identical_30_60_120_144_outcomes(){let expected=simulate(60);assert_eq!(expected.2,720);for rate in [30,120,144]{assert_eq!(simulate(rate),expected,"render rate {rate}");}}
