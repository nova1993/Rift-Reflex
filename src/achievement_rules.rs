//! Successful player casts and completed checkpoints, independent of UI polling.
#[derive(Default, Clone, Copy, Debug)]
pub struct Usage { pub abilities:u32, pub summoners:u32 }
impl Usage {
    pub fn cast(&mut self, slot:usize) {
        match slot {0..=3=>self.abilities+=1,4..=5=>self.summoners+=1,_=>{}}
    }
}
#[derive(Default, Clone, Copy, Debug)]
pub struct Totals {pub seconds:f32,pub hits:u32,pub dodged:u32,pub usage:Usage}
#[derive(Clone, Debug)]
pub struct Checkpoint {
    pub sequence:u32,pub seconds:f32,pub hits:u32,pub dodged:u32,
    pub abilities:u32,pub summoners:u32,pub total_abilities:u32,pub total_summoners:u32,
    pub total_hits:u32,pub total_dodged:u32,pub full_run:bool,pub valid:bool,
}
#[derive(Default)]
pub struct Ledger {pub sequence:u32,previous:Totals,pub checkpoints:Vec<Checkpoint>}
impl Ledger {
    pub fn complete(&mut self, now:Totals, valid:bool, full_run:bool) {
        self.sequence+=1;
        self.checkpoints.push(Checkpoint{
            sequence:self.sequence,seconds:(now.seconds-self.previous.seconds).max(0.),
            hits:now.hits.saturating_sub(self.previous.hits),dodged:now.dodged.saturating_sub(self.previous.dodged),
            abilities:now.usage.abilities.saturating_sub(self.previous.usage.abilities),
            summoners:now.usage.summoners.saturating_sub(self.previous.usage.summoners),
            total_abilities:now.usage.abilities,total_summoners:now.usage.summoners,
            total_hits:now.hits,total_dodged:now.dodged,full_run,valid,
        });
        self.previous=now;
        if self.checkpoints.len()>8{self.checkpoints.remove(0);}
    }
}
#[cfg(test)] mod tests {
 use super::*;
 #[test] fn every_successful_slot_has_the_correct_category(){let mut u=Usage::default();for slot in 0..6{u.cast(slot);}u.cast(9);assert_eq!((u.abilities,u.summoners),(4,2));}
 #[test] fn usage_before_arrival_counts_and_next_stage_starts_fresh(){
  let mut l=Ledger::default();let mut t=Totals{seconds:20.,hits:1,dodged:8,..Default::default()};
  t.usage.cast(4);t.usage.cast(5);t.usage.cast(0);l.complete(t,true,false);
  assert_eq!((l.checkpoints[0].summoners,l.checkpoints[0].abilities),(2,1));
  t.seconds=40.;t.dodged=16;l.complete(t,true,false);let c=&l.checkpoints[1];
  assert_eq!((c.summoners,c.abilities,c.hits,c.dodged),(0,0,0,8));assert_eq!(c.total_summoners,2);assert_eq!(c.seconds,20.);
 }
 #[test] fn failed_final_checkpoint_is_not_a_clear(){let mut l=Ledger::default();l.complete(Totals{seconds:60.,..Default::default()},false,true);assert!(!l.checkpoints[0].valid);}
 #[test] fn long_aram_run_retains_bounded_checkpoint_history(){let mut l=Ledger::default();for i in 1..100{l.complete(Totals{seconds:i as f32*30.,..Default::default()},true,false);}assert_eq!(l.sequence,99);assert_eq!(l.checkpoints.len(),8);assert_eq!(l.checkpoints[0].sequence,92);}
}
