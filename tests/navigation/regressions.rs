#![allow(dead_code)]
#[path="../../src/streaming_rules.rs"]
mod streaming_rules;
#[path="../../src/xp_rules.rs"]
mod xp_rules;
#[path="../../src/achievement_rules.rs"]
mod achievement_rules;
#[path="../../src/arena_rules.rs"]
mod arena_rules;
#[path="../../src/infinite_rules.rs"]
mod infinite_rules;
#[path="../../src/rewind_rules.rs"]
mod rewind_rules;
#[path="../../src/oracle_rules.rs"]
mod oracle_rules;
#[path="../../src/vfx_curves.rs"]
mod vfx_curves;
#[path="../../src/briar_rules.rs"]
mod briar_rules;
#[path="../../src/boundary_rules.rs"]
mod boundary_rules;
#[path="../../src/navigation.rs"]
mod navigation;
#[path="../../src/view_rules.rs"]
mod view_rules;
#[path="../../src/projectile_visuals.rs"]
mod projectile_visuals;
#[path="../../src/windwall_rules.rs"]
mod windwall_rules;
#[path="../../src/encounter_rules.rs"]
mod encounter_rules;
#[path="../../src/control_rules.rs"]
mod control_rules;
#[path="../../src/dodge_rules.rs"]
mod dodge_rules;
#[path="../../src/challenge_rules.rs"]
mod challenge_rules;

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::prelude::*;
    fn nav()->navigation::Navigation {
        serde_json::from_str(include_str!("../../dist/assets/rift/navigation.json")).unwrap()
    }
    #[test]
    fn oracle_uses_only_the_two_original_mid_brush_regions_at_entry() {
        let nav=nav();let mut cells=[0;2];let mut excluded=0;
        for i in 0..nav.width*nav.height{let p=nav.point(i);
            if let Some(side)=nav.mid_river_brush(p){assert!(nav.in_brush(p));cells[side]+=1;}
            else if nav.in_brush(p){excluded+=1;}
        }
        assert_eq!(cells,[110,105]);assert!(excluded>100);
        let mut sweep=oracle_rules::Sweeper::default();
        for (side,seed) in navigation::Navigation::MID_BRUSH_SEEDS.iter().enumerate(){
            let start=Vec3::new(0.239,0.,0.078);let end=Vec3::new(seed[0],0.,seed[1]);
            assert_eq!(nav.mid_river_brush(start),None);
            let path=nav.path(start,end);assert!(!path.is_empty());let mut last=start;let mut entered=false;
            for waypoint in path{let steps=(last.distance(waypoint)/0.1).ceil()as usize;
                for i in 1..=steps{let p=last.lerp(waypoint,i as f32/steps as f32);let brush=nav.mid_river_brush(p);
                    if brush==Some(side)&&!entered{assert!(sweep.update(0.,true,brush));assert!(sweep.used[side]);assert_eq!(sweep.remaining,8.);entered=true;}
                    else{sweep.update(0.03,true,brush);}
                }last=waypoint;
            }assert!(entered);sweep.update(9.,true,None);
        }
        assert_eq!(sweep.used,[true,true]);
        for point in [challenge_rules::objective(1,0),challenge_rules::objective(2,0)]{
            assert_eq!(nav.mid_river_brush(Vec3::new(point[0],0.,point[1])),None);
            assert!(!sweep.update(0.,true,None));
        }
    }
    #[test]
    fn both_river_routes_supply_separate_real_brush_ambushes(){
        let nav=nav();
        for stage in 1..=2{let a=challenge_rules::objective(stage-1,0);let b=challenge_rules::objective(stage,0);
            let mut from=Vec3::new(a[0],0.,a[1]);let mut to=Vec3::new(b[0],0.,b[1]);nav.snap(&mut from);nav.snap(&mut to);
            let route:Vec<_>=std::iter::once(from).chain(nav.path(from,to)).collect();let mut occupied=vec![];
            for i in 0..7{let anchor=route[(route.len()-1)*(i+1)/8];if let Some(p)=nav.brush_ambush_position(&route,anchor,&occupied){
                assert!(nav.in_brush(p));assert!(nav.line_clear(p,p));assert!(occupied.iter().all(|q: &Vec3|(*q-p).with_y(0.).length()>=1.64));
                assert!(route.iter().any(|q|(*q-p).with_y(0.).length()<12.&&nav.visible(p,*q)&&nav.line_clear(p,*q)));occupied.push(p);
            }}assert!(occupied.len()>=5,"route {stage} needs enough separate bush positions: {}",occupied.len());
        }
    }
    #[test]
    fn original_rift_has_a_valid_short_wall_jump_near_mid() {
        let nav=nav();let center=Vec3::new(0.239,0.533,0.078);
        let mut points:Vec<_>=(0..nav.width*nav.height).map(|i|nav.point(i)).filter(|p|(*p-center).with_y(0.).length()<18.).collect();
        points.sort_by(|a,b|a.distance_squared(center).total_cmp(&b.distance_squared(center)));
        for start in points{for heading in 0..16{let angle=heading as f32*std::f32::consts::TAU/16.;let end=start+Vec3::new(angle.cos(),0.,angle.sin())*2.25;
            if let Some(landing)=nav.small_obstacle_hop(start,end){
                assert!(!nav.line_clear(start,landing));assert!(nav.line_clear(landing,landing));
                assert!((nav.slide(start,landing)-landing).with_y(0.).length()>0.5);
                println!("Rift short wall: {start:?} -> {landing:?}");return;
            }
        }}
        panic!("Riven Q3 must have usable small obstacles on the actual Rift");
    }
    #[test]
    fn whole_level_walks_mid_baron_dragon_without_teleporting() {
        let nav=nav();let mut position=Vec3::new(0.239,0.533,0.078);nav.snap(&mut position);
        for stage in 0..3 {
            let point=challenge_rules::objective(stage,0);let mut goal=Vec3::new(point[0],0.,point[1]);nav.snap(&mut goal);
            let route=nav.path(position,goal);assert!(!route.is_empty(),"route to {}",challenge_rules::location(stage,0));
            let boundary:Vec<_>=std::iter::once(position).chain(route.iter().copied()).collect();
            for waypoint in route {
                let mut ticks=0;
                while (position-waypoint).with_y(0.).length()>0.04 {
                    let next=dodge_rules::step_toward([position.x,position.z],[waypoint.x,waypoint.z],3.4/60.);
                    position=nav.slide(position,Vec3::new(next[0],position.y,next[1]));ticks+=1;
                    assert!(boundary_rules::allowed(position,goal,0,&boundary),"valid objective route must stay inside training boundaries");
                    assert!(ticks<3600,"stalled on route to {}",challenge_rules::location(stage,0));
                }
            }
            assert!((position-goal).with_y(0.).length()<0.05);
            assert_eq!(challenge_rules::final_location(stage+1),stage==2,"only Dragon ends the whole level");
        }
    }
    fn camera()->Quat {
        let position=Vec3::new(view_rules::YAW.sin()*8.,14.,view_rules::YAW.cos()*8.);
        let back=position.normalize();let right=Vec3::Y.cross(back).normalize();let up=back.cross(right);
        Quat::from_mat3(&Mat3::from_cols(right,up,back))
    }
    #[test]
    fn four_landmarks_match_minimap_quadrants() {
        for (name,p,right,up) in [
            ("Baron",Vec3::new(-24.93,0.,29.71),false,true),
            ("Dragon",Vec3::new(23.376738,0.,-31.022388),true,false),
            ("Blue base",Vec3::new(-60.,0.,-60.),false,false),
            ("Red base",Vec3::new(60.,0.,60.),true,true),
        ] {
            let q=view_rules::view_point(camera(),view_rules::SCALE,p);
            assert_eq!(q.x>0.,right,"{name} horizontal");assert_eq!(q.y>0.,up,"{name} vertical");
        }
    }
    #[test]
    fn mouse_rays_round_trip_and_preserve_screen_directions() {
        let rotation=camera();
        for ndc in [[-0.7,0.6],[0.6,-0.7],[0.,0.]] {
            let ray=view_rules::ray(rotation,view_rules::SCALE,ndc,16./9.);
            let q=view_rules::view_point(rotation,view_rules::SCALE,ray*12.);
            assert!((q.x/(-q.z*0.4142)/(16./9.)-ndc[0]).abs()<0.0001);
            assert!((q.y/(-q.z*0.4142)-ndc[1]).abs()<0.0001);
        }
        let center=view_rules::ray(rotation,view_rules::SCALE,[0.,0.],1.);
        assert!(view_rules::ray(rotation,view_rules::SCALE,[0.8,0.],1.).x>center.x);
        assert!(view_rules::ray(rotation,view_rules::SCALE,[0.,0.8],1.).z>center.z);
    }
    #[test]
    fn both_pits_support_full_roster_at_arrival() {
        let nav=nav();
        for mut pit in [Vec3::new(23.376738,0.,-31.022388),Vec3::new(-24.93,0.,29.71)] {
            nav.snap(&mut pit);
            // Cover the entire 3-unit arrival trigger, not just its center.
            for offset in [Vec3::ZERO,Vec3::X*2.8,Vec3::NEG_X*2.8,Vec3::Z*2.8,Vec3::NEG_Z*2.8] {
                let mut arrival=pit+offset;nav.snap(&mut arrival);
                let mut occupied=vec![];
                for i in 0..encounter_rules::encounter_roster(10,0).len() {
                    let p=nav.casting_position(arrival,i as f32/7.*std::f32::consts::TAU,&occupied).expect("pit must provide a fair cast position");
                    assert!(nav.visible(p,arrival)&&nav.visible(arrival,p));
                    assert!(nav.line_clear(p,arrival));assert!(!nav.path(p,arrival).is_empty());
                    occupied.push(p);
                }
            }
        }
    }
    #[test]
    fn casters_can_reposition_from_old_wall_occluded_spawns() {
        let nav=nav();let mut checked=0;
        for mut target in [Vec3::new(23.376738,0.,-31.022388),Vec3::new(-24.93,0.,29.71)] {
            nav.snap(&mut target);
            for i in 0..7 {
                let angle=i as f32/7.*std::f32::consts::TAU;
                let mut old=target+Vec3::new(angle.cos(),0.,angle.sin())*10.;nav.snap(&mut old);
                if nav.visible(old,target)&&nav.visible(target,old){continue;}
                let goal=nav.casting_position(target,angle,&[]).unwrap();
                assert!(!nav.path(old,goal).is_empty(),"occluded caster must be able to approach");checked+=1;
            }
        }
        assert!(checked>=4,"regression must exercise blocked pit-wall spawns");
    }
    #[test]
    fn pit_casters_have_separate_destinations_between_casts() {
        let nav=nav();let mut center=Vec3::new(23.376738,0.,-31.022388);nav.snap(&mut center);
        let mut positions=vec![];
        for i in 0..7{positions.push(nav.casting_position(center,i as f32/7.*std::f32::consts::TAU,&positions).unwrap());}
        let before=positions.clone();
        for i in 0..7 {
            let others:Vec<_>=positions.iter().enumerate().filter(|(j,_)|*j!=i).map(|(_,p)|*p).collect();
            let mut reserved=others.clone();reserved.push(positions[i]);
            positions[i]=nav.casting_position(center,i as f32/7.*std::f32::consts::TAU+1.,&reserved).unwrap();
            assert!(others.iter().all(|p|(*p-positions[i]).with_y(0.).length()>=2.19));
            assert!(!nav.path(before[i],positions[i]).is_empty());
        }
        assert!(positions.iter().zip(before).filter(|(a,b)|(**a-*b).with_y(0.).length()>1.).count()>=5);
    }
}
