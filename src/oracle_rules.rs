//! Two finite route reveals per Rift run. Proximity alone never triggers a sweep.
pub const SWEEP_SECONDS:f32=8.;
#[derive(Default)]
pub struct Sweeper { pub used:[bool;2], pub remaining:f32, was_in_brush:bool }
impl Sweeper {
 pub fn begin_leg(&mut self,in_brush:bool){self.was_in_brush=in_brush;}
 pub fn update(&mut self,dt:f32,rift:bool,stage:usize,travel:bool,arrived:bool,in_brush:bool)->bool{
  self.remaining=(self.remaining-dt.max(0.)).max(0.);
  if !rift {self.remaining=0.;self.was_in_brush=in_brush;return false;}
  let trigger=if stage==1&&arrived{Some(0)}else if stage==2&&travel&&in_brush&&!self.was_in_brush{Some(1)}else{None};
  self.was_in_brush=in_brush;
  if let Some(index)=trigger {if !self.used[index]{self.used[index]=true;self.remaining=SWEEP_SECONDS;}}
  self.remaining>0.
 }
}
#[cfg(test)] mod tests{
 use super::*;
 #[test] fn only_arrival_and_first_dragon_brush_activate(){
  let mut s=Sweeper::default();
  assert!(!s.update(1.,true,0,true,false,true));
  assert!(!s.update(1.,true,1,true,false,false));
  assert!(s.update(1.,true,1,false,true,false));assert_eq!(s.used,[true,false]);
  assert!(!s.update(9.,true,1,false,true,true)); // Re-entering Baron cannot refresh it.
  s.begin_leg(true);assert!(!s.update(0.,true,2,true,false,true));
  assert!(!s.update(0.,true,2,true,false,false));
  assert!(s.update(0.,true,2,true,false,true));assert_eq!(s.used,[true,true]);
  assert!(s.update(2.,true,2,true,false,false)); // Leaving brush does not cancel.
  assert_eq!(s.remaining,6.);assert!(s.update(1.,true,2,true,false,true));assert_eq!(s.remaining,5.);
  assert!(!s.update(6.,true,2,true,false,false));assert!(!s.update(0.,true,2,true,false,true));
 }
 #[test] fn aram_and_dragon_combat_never_activate(){for stage in 0..3 {let mut s=Sweeper::default();assert!(!s.update(0.,false,stage,true,true,true));assert_eq!(s.used,[false,false]);}
  let mut s=Sweeper::default();assert!(!s.update(0.,true,2,false,false,true));
 }
 #[test] fn paused_sweep_does_not_expire_and_new_run_resets(){let mut s=Sweeper::default();s.update(0.,true,1,false,true,false);s.update(0.,true,1,false,false,false);assert_eq!(s.remaining,8.);assert_eq!(Sweeper::default().used,[false,false]);}
}
