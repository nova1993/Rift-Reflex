//! One reveal on entering each of the two mid-river bushes; never at the pits.
pub const SWEEP_SECONDS:f32=8.;
#[derive(Default)]
pub struct Sweeper { pub used:[bool;2], pub remaining:f32 }
impl Sweeper {
 pub fn update(&mut self,dt:f32,rift:bool,mid_brush:Option<usize>)->bool{
  self.remaining=(self.remaining-dt.max(0.)).max(0.);
  if !rift {self.remaining=0.;return false;}
  if let Some(side)=mid_brush.filter(|side|*side<2){
   if !self.used[side]{self.used[side]=true;self.remaining=SWEEP_SECONDS;}
  }
  self.remaining>0.
 }
}
#[cfg(test)] mod tests{
 use super::*;
 #[test] fn each_mid_bush_triggers_once_in_either_order(){for first in 0..2{
  let mut s=Sweeper::default();assert!(!s.update(1.,true,None));
  assert!(s.update(0.,true,Some(first)));assert_eq!(s.remaining,8.);
  assert!(s.update(2.,true,None));assert!(s.update(1.,true,Some(first)));assert_eq!(s.remaining,5.);
  assert!(!s.update(6.,true,Some(first)));assert!(!s.update(0.,true,None));assert!(!s.update(0.,true,Some(first)));
  assert!(s.update(0.,true,Some(1-first)));assert_eq!(s.used,[true,true]);
  assert!(!s.update(9.,true,None));assert!(!s.update(0.,true,Some(0)));assert!(!s.update(0.,true,Some(1)));
 }}
 #[test] fn aram_and_non_mid_brushes_never_activate(){for brush in [None,Some(0),Some(1)]{let mut s=Sweeper::default();assert!(!s.update(0.,false,brush));assert_eq!(s.used,[false,false]);}
  let mut s=Sweeper::default();assert!(!s.update(0.,true,None));assert!(!s.update(0.,true,Some(2)));
 }
 #[test] fn paused_sweep_does_not_expire_and_new_run_resets(){let mut s=Sweeper::default();s.update(0.,true,Some(0));s.update(0.,true,Some(0));assert_eq!(s.remaining,8.);assert_eq!(Sweeper::default().used,[false,false]);}
}
