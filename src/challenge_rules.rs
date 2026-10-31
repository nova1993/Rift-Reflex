//! Trainer design rules, not League gameplay facts. Shared immutable run preset.
pub const TIERS: [&str;11] = ["Copper","Iron","Bronze","Silver","Gold","Platinum","Emerald","Diamond","Master","Grandmaster","Challenger"];
pub const TIMES: [f32;11] = [60.,65.,70.,80.,90.,100.,110.,120.,150.,165.,180.];
pub const HITS: [u32;11] = [7,6,6,5,5,4,4,3,2,1,0];
pub const RATES: [u32;11] = [65,70,75,80,84,87,90,93,96,98,100];
pub const CONCURRENT: [usize;11] = [1,2,2,2,3,3,4,4,4,5,6];
pub fn tier(v:usize)->usize {v.min(10)}
pub fn allowed(mode:&str, selected:usize, earned:usize)->bool {mode=="testing" || selected<=earned.min(10)}
pub fn minimum_threats(tier:usize)->u32 {[12,14,16,20,24,28,32,36,48,56,64][tier.min(10)]}
pub fn location(stage:usize,arena:usize)->&'static str {
 if arena==0{["Mid lane","Baron pit","Dragon pit"][stage.min(2)]}
 else{["Bridge entry","Mid bridge","Far bridge"][stage.min(2)]}
}
pub fn objective(stage:usize,arena:usize)->[f32;2] {
 if arena!=0{let offset=6.+stage.min(2) as f32*5.;return [-19.715886+offset,-19.56009+offset];}
 [[6.239,-2.922],[-24.93,29.71],[23.376738,-31.022388]][stage.min(2)]
}
pub fn final_location(completed:usize)->bool {completed>=3}
pub fn pass(t:usize,hits:u32,avoided:u32,objective:bool,completed:bool)->bool {
 let t=tier(t);let total=hits+avoided;
 objective&&completed&&hits<=HITS[t]&&total>=minimum_threats(t)&&avoided*100>=RATES[t]*total
}
pub fn qualified(origin:[f32;2],direction:[f32;2],point:[f32;2],range:f32,radius:f32)->bool {
 let d=[point[0]-origin[0],point[1]-origin[1]];
 let along=d[0]*direction[0]+d[1]*direction[1];
 along>=0.&&along<=range&&(-d[0]*direction[1]+d[1]*direction[0]).abs()<=radius
}
#[cfg(test)] mod tests {
 use super::*;
 #[test] fn hit_allowance_is_inclusive(){assert!(pass(0,7,20,true,true));assert!(!pass(0,8,30,true,true));}
 #[test] fn no_empty_or_unfinished_pass(){assert!(!pass(0,0,0,true,true));assert!(!pass(0,0,20,false,true));assert!(!pass(0,0,20,true,false));}
 #[test] fn harmless_shots_do_not_qualify(){assert!(qualified([0.,0.],[1.,0.],[4.,0.],10.,0.5));assert!(!qualified([0.,0.],[1.,0.],[4.,3.],10.,0.5));assert!(!qualified([0.,0.],[1.,0.],[-4.,0.],10.,0.5));}
 #[test] fn release_does_not_unlock_by_selection(){assert!(allowed("testing",10,0));assert!(!allowed("release",10,0));assert!(allowed("release",0,0));}
}
