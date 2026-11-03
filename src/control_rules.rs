//! Durations use the pinned client data in docs/integration-audit.json.
//! Ashe's distance interpolation remains a trainer approximation, not a
//! reconstruction of the server script (bounds 1..3.5 seconds are verified).
#[derive(Default, Clone, Copy)]
pub struct Control {pub root:f32,pub stun:f32,pub fear:f32,pub slow_time:f32,pub slow_amount:f32}
impl Control {
    pub fn tick(&mut self,dt:f32){self.root=(self.root-dt).max(0.);self.stun=(self.stun-dt).max(0.);self.fear=(self.fear-dt).max(0.);self.slow_time=(self.slow_time-dt).max(0.);if self.slow_time==0.{self.slow_amount=0.;}}
    pub fn slow(&mut self,amount:f32,duration:f32){self.slow_amount=self.slow_amount.max(amount.clamp(0.,0.8));self.slow_time=self.slow_time.max(duration);}
    pub fn remaining(&self)->f32 {self.root.max(self.stun).max(self.fear)}
    pub fn immobile(&self)->bool {self.remaining()>0.}
    pub fn label(&self)->&'static str {if self.stun>0.{"STUNNED"}else if self.fear>0.{"FEARED"}else if self.root>0.{"ROOTED"}else{""}}
    pub fn apply(&mut self,spell:usize,rank:usize,distance:f32)->f32 {
        if spell==9{self.fear=self.fear.max(crate::briar_rules::FEAR_SECONDS);return crate::briar_rules::FEAR_SECONDS;}
        let duration=match spell{4=>2.,5=>2.+0.25*rank.clamp(1,5).saturating_sub(1) as f32,6=>1.+2.5*(distance/28.).clamp(0.,1.),8=>1.,10=>0.75+distance.min(30.)/30.,_=>0.};
        if spell==6||spell==8||spell==10 {self.stun=self.stun.max(duration);}else{self.root=self.root.max(duration);}
        duration
    }
    pub fn blocks(&self,player:usize,slot:usize)->bool {
        if self.stun>0.||self.fear>0.{return true;}
        self.root>0.&&(slot==5||matches!((player,slot),(1,0)|(3,2)|(6,0)|(6,2)|(7,3)|(8,1)|(9,1)|(9,2)|(2,2)|(2,3)|(10,2)|(11,2)))
    }
}
#[cfg(test)] mod tests {
    use super::*;
    #[test] fn sion_contact_stun_lasts_and_has_bounded_duration(){let mut c=Control::default();assert_eq!(c.apply(10,1,0.),0.75);c.tick(0.7);assert!(c.immobile());c.tick(0.06);assert!(!c.immobile());assert_eq!(c.apply(10,1,300.),1.75);}
    #[test] fn root_holds_for_full_duration_and_releases(){let mut c=Control::default();assert_eq!(c.apply(5,1,8.),2.);c.tick(1.9);assert!(c.immobile());c.tick(0.11);assert!(!c.immobile());}
    #[test] fn overlap_does_not_shorten_or_add_durations(){let mut c=Control::default();c.apply(5,5,0.);c.tick(0.5);c.apply(4,1,0.);assert_eq!(c.remaining(),2.5);c.apply(6,1,28.);assert_eq!(c.remaining(),3.5);c.tick(3.5);assert!(!c.immobile());}
    #[test] fn roots_block_mobility_and_flash_without_silencing_q_or_ghost(){let c=Control{root:2.,..Default::default()};assert!(c.blocks(3,2));assert!(c.blocks(10,2));assert!(c.blocks(7,3));assert!(c.blocks(0,5));assert!(!c.blocks(10,0));assert!(!c.blocks(0,4));}
    #[test] fn slows_reduce_speed_without_blocking_spells_and_expire(){let mut c=Control::default();c.slow(0.3,2.);assert!(!c.immobile());assert!(!c.blocks(11,2));c.tick(1.);assert_eq!(c.slow_amount,0.3);c.tick(1.);assert_eq!(c.slow_amount,0.);}
    #[test] fn briar_fear_locks_actions_for_full_duration_and_releases(){let mut c=Control::default();assert_eq!(c.apply(9,1,0.),1.5);assert_eq!(c.label(),"FEARED");assert!(c.blocks(10,0)&&c.blocks(0,5));assert_eq!(c.root,0.);c.tick(1.4);assert!(c.immobile());c.tick(0.11);assert!(!c.immobile());assert!(!c.blocks(0,5));}
    #[test] fn stun_blocks_actions_and_non_cc_shots_do_not_root(){let mut c=Control::default();assert_eq!(c.apply(1,1,12.),0.);assert!(!c.immobile());c.apply(6,1,0.);assert_eq!(c.stun,1.);assert!(c.blocks(10,0));assert!(c.blocks(0,5));}
}
