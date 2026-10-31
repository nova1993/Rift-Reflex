use bevy::prelude::*;
use serde::Deserialize;
use std::{cmp::Reverse, collections::{BinaryHeap, VecDeque}};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Navigation {
    pub width: usize,
    pub height: usize,
    origin: [f32; 3],
    cell_size: f32,
    heights: Vec<f32>,
    flags: Vec<u16>,
    #[serde(skip)]
    brush_regions: std::sync::OnceLock<Vec<usize>>,
}

#[cfg(test)]
mod hop_tests {
    use super::*;
    fn terrain(walls:&[(usize,usize)])->Navigation {
        let mut flags=vec![0;32*24];
        for &(from,to) in walls{for z in 0..24{for x in from..to{flags[z*32+x]=2;}}}
        Navigation{width:32,height:24,origin:[7500.,0.,7500.],cell_size:25.,heights:vec![0.;32*24],flags,brush_regions:Default::default()}
    }
    #[test] fn thin_wall_hop_has_clear_landing_while_ground_dash_stays_blocked(){
        let nav=terrain(&[(12,16)]);let start=Vec3::new(2.75,0.,2.);let end=start+Vec3::X*2.25;
        assert!(!nav.line_clear(start,end));assert!(nav.slide(start,end).x<3.);
        let landing=nav.small_obstacle_hop(start,end).unwrap();assert!(nav.line_clear(landing,landing));assert_eq!(landing,end);
        assert!(nav.small_obstacle_hop(Vec3::new(4.25,0.,2.),Vec3::new(2.,0.,2.)).is_some());
    }
    #[test] fn thick_walls_blocked_landings_distant_takeoffs_and_edges_cannot_be_hopped(){
        let start=Vec3::new(2.75,0.,2.);
        assert!(terrain(&[(12,20)]).small_obstacle_hop(start,start+Vec3::X*2.25).is_none());
        assert!(terrain(&[(12,16)]).small_obstacle_hop(start,Vec3::new(3.8,0.,2.)).is_none());
        assert!(terrain(&[(16,18)]).small_obstacle_hop(start,start+Vec3::X*2.25).is_none());
        assert!(terrain(&[]).small_obstacle_hop(Vec3::new(7.,0.,2.),Vec3::new(9.25,0.,2.)).is_none());
        assert!(terrain(&[]).small_obstacle_hop(start,start+Vec3::X*2.25).is_none());
    }
    #[test] fn separate_obstacles_and_unsafe_elevation_do_not_become_one_jump(){
        let start=Vec3::new(2.75,0.,2.);let end=start+Vec3::X*2.25;
        assert!(terrain(&[(12,14),(16,18)]).small_obstacle_hop(start,end).is_none());
        let mut nav=terrain(&[(12,16)]);for z in 0..24{for x in 16..32{nav.heights[z*32+x]=200.;}}
        assert!(nav.small_obstacle_hop(start,end).is_none());
    }
    #[test] fn third_q_can_take_off_when_previous_qs_stopped_at_wall(){
        let nav=terrain(&[(12,16)]);let takeoff=Vec3::new(2.95,0.,2.);
        assert!(!nav.line_clear(takeoff,takeoff));assert!(nav.small_obstacle_hop(takeoff,takeoff+Vec3::X*2.25).is_some());
    }
    #[test] fn brush_detection_is_local_and_does_not_grant_normal_visibility(){
        let mut nav=terrain(&[]);nav.flags[8*32+16]=1;let enemy=Vec3::new(4.125,0.,2.125);let player=Vec3::new(2.,0.,2.);
        assert!(nav.in_brush(enemy));assert!(!nav.in_brush(player));assert!(nav.near_brush(player,3.));assert!(!nav.near_brush(player,1.));assert!(!nav.visible(player,enemy));assert!(nav.visible(enemy,enemy));
    }
}
impl Navigation {
    // Seeds are verified inside the two connected mid-river brush regions of
    // the original map11 nav grid. Match the full region, not a rough rectangle.
    pub const MID_BRUSH_SEEDS:[[f32;2];2]=[[-12.261049,8.577558],[11.738951,-10.922442]];
    pub fn mid_river_brush(&self,pos:Vec3)->Option<usize>{
        let labels=self.brush_labels();let region=labels[self.index(pos)?];
        if region==0{return None;}
        Self::MID_BRUSH_SEEDS.iter().position(|p|self.index(Vec3::new(p[0],0.,p[1])).is_some_and(|i|labels[i]==region))
    }
    fn brush_labels(&self)->&[usize]{
        self.brush_regions.get_or_init(||{
            let mut labels=vec![0;self.flags.len()];let mut region=0;
            for i in 0..labels.len(){if labels[i]!=0||self.flags[i]&1==0{continue;}region+=1;labels[i]=region;let mut queue=vec![i];
                while let Some(j)=queue.pop(){let x=j%self.width;let z=j/self.width;
                    for (dx,dz) in [(-1,0),(1,0),(0,-1),(0,1)]{let nx=x as isize+dx;let nz=z as isize+dz;if nx<0||nz<0||nx>=self.width as isize||nz>=self.height as isize{continue;}let k=nz as usize*self.width+nx as usize;if labels[k]==0&&self.flags[k]&1!=0{labels[k]=region;queue.push(k);}}
                }
            }labels
        })
    }

    pub fn in_brush(&self,pos:Vec3)->bool{self.index(pos).is_some_and(|i|self.flags[i]&1!=0)}
    pub fn near_brush(&self,pos:Vec3,radius:f32)->bool{
        let Some(i)=self.index(pos)else{return false;};let x=i%self.width;let z=i/self.width;
        let cells=(radius*100./self.cell_size).ceil()as usize;
        for nz in z.saturating_sub(cells)..=(z+cells).min(self.height-1){for nx in x.saturating_sub(cells)..=(x+cells).min(self.width-1){
            if self.flags[nz*self.width+nx]&1!=0&&((nx as f32-x as f32).powi(2)+(nz as f32-z as f32).powi(2)).sqrt()*self.cell_size/100.<=radius{return true;}
        }}false
    }
    /// Find an unobstructed firing position, not merely a walkable cell on the
    /// other side of a pit wall. The arrival point and every candidate share
    /// a walkable segment and mutual visibility (including brush rules).
    pub fn casting_position(&self, target:Vec3, heading:f32, occupied:&[Vec3]) -> Option<Vec3> {
        for radius in [8.,6.5,10.,5.,11.5,4.5] {
            for step in 0..32 {
                let turn=if step%2==0{step/2}else{-(step+1)/2};
                let angle=heading+turn as f32*std::f32::consts::TAU/32.;
                let mut p=target+Vec3::new(angle.cos(),0.,angle.sin())*radius;
                p.y=self.height(p);
                if occupied.iter().any(|q|(*q-p).with_y(0.).length()<2.2){continue;}
                if self.line_clear(target,p)&&self.visible(p,target)&&self.visible(target,p){return Some(p);}
            }
        }
        None
    }
    /// Stationary ambush cover on the real brush grid, with a clear shot to
    /// the walking route. Never fall back to open ground or through pit walls.
    pub fn brush_ambush_position(&self, route:&[Vec3], anchor:Vec3, occupied:&[Vec3])->Option<Vec3>{
        let center=self.index(anchor)?;let cx=center%self.width;let cz=center/self.width;
        let reach=(24.*100./self.cell_size).ceil()as usize;let mut best=None;let mut score=f32::INFINITY;
        for z in cz.saturating_sub(reach)..=(cz+reach).min(self.height-1){
            for x in cx.saturating_sub(reach)..=(cx+reach).min(self.width-1){
                let i=z*self.width+x;if self.flags[i]&1==0||!self.open(i){continue;}
                let p=self.point(i);if !self.line_clear(p,p)||occupied.iter().any(|q|(*q-p).with_y(0.).length()<1.65){continue;}
                let value=(p-anchor).with_y(0.).length_squared();if value>=score{continue;}
                if route.iter().any(|&q|{let distance=(p-q).with_y(0.).length();(3.0..11.5).contains(&distance)&&self.line_clear(p,q)&&self.visible(p,q)}){best=Some(p);score=value;}
            }
        }best
    }
    // Client nav flags are verified; this conservative trainer visibility rule
    // is not a reconstruction of League's server-side vision implementation.
    pub fn visible(&self, from:Vec3, to:Vec3) -> bool {
        if (to-from).with_y(0.).length()>13.5{return false;}
        let (Some(a),Some(b))=(self.index(from),self.index(to))else{return false;};
        let regions=self.brush_labels();
        if regions[b]!=0&&regions[a]!=regions[b]{return false;}
        let steps=((to-from).with_y(0.).length()/0.2).ceil().max(1.)as usize;
        (0..=steps).all(|i|self.index(from.lerp(to,i as f32/steps as f32)).is_some_and(|j|self.flags[j]&2==0||self.flags[j]&64!=0))
    }
    pub fn index(&self, p: Vec3) -> Option<usize> {
        let x = ((p.x * 100. + 7500. - self.origin[0]) / self.cell_size).floor() as isize;
        let z = ((p.z * 100. + 7500. - self.origin[2]) / self.cell_size).floor() as isize;
        if x < 0 || z < 0 || x >= self.width as isize || z >= self.height as isize {
            None
        } else {
            Some(z as usize * self.width + x as usize)
        }
    }
    fn open(&self, i: usize) -> bool {
        self.flags.get(i).is_some_and(|v| v & 2 == 0)
    }
    fn walkable(&self, p: Vec3) -> bool {
        self.index(p).is_some_and(|i| self.open(i))
    }
    pub fn line_clear(&self, a: Vec3, b: Vec3) -> bool {
        let n = ((b - a).with_y(0.).length() / 0.12).ceil().max(1.) as usize;
        (0..=n).all(|i| {
            let p = a.lerp(b, i as f32 / n as f32);
            [
                Vec3::ZERO,
                Vec3::X * 0.13,
                Vec3::NEG_X * 0.13,
                Vec3::Z * 0.13,
                Vec3::NEG_Z * 0.13,
            ]
            .into_iter()
            .all(|offset| self.walkable(p + offset))
        })
    }
    pub fn slide(&self, from: Vec3, mut to: Vec3) -> Vec3 {
        let clear = |a: Vec3, b: Vec3| {
            let n = ((b - a).with_y(0.).length() / 0.12).ceil().max(1.) as usize;
            (1..=n).all(|i| self.walkable(a.lerp(b, i as f32 / n as f32)))
        };
        if !clear(from, to) {
            let x = Vec3::new(to.x, from.y, from.z);
            let z = Vec3::new(from.x, from.y, to.z);
            to = if clear(from, x) {
                x
            } else if clear(from, z) {
                z
            } else {
                from
            };
        }
        to.y = self.height(to);
        to
    }
    /// Riven Q3 can cross one thin obstacle, within its existing 225-unit dash.
    /// Require a nearby takeoff, a clear landing footprint and similar ground
    /// height. Never snap a blocked landing through a thick wall or map edge.
    pub fn small_obstacle_hop(&self,from:Vec3,mut to:Vec3)->Option<Vec3>{
        let distance=(to-from).with_y(0.).length();
        // Ground Qs can stop with the champion's edge touching the wall.
        // The takeoff center must be walkable; the landing needs full clearance.
        if !(0.01..=2.2501).contains(&distance)||!self.walkable(from)||!self.line_clear(to,to){return None;}
        to.y=self.height(to);
        if (to.y-self.height(from)).abs()>1.5{return None;}
        let steps=(distance/0.08).ceil() as usize;let mut first=None;let mut last=0.;let mut exited=false;
        for i in 1..=steps{
            let p=from.lerp(to,i as f32/steps as f32);let index=self.index(p)?;
            if !self.open(index){
                if exited{return None;}
                first.get_or_insert(distance*(i-1) as f32/steps as f32);
                last=distance*i as f32/steps as f32;
            }else if first.is_some(){exited=true;}
        }
        let first=first?;
        if !exited||first>0.85||last-first>1.6{return None;}
        Some(to)
    }
    pub fn point(&self, i: usize) -> Vec3 {
        Vec3::new(
            (self.origin[0] + (i % self.width) as f32 * self.cell_size + self.cell_size * 0.5
                - 7500.)
                * 0.01,
            self.heights[i] * 0.01,
            (self.origin[2] + (i / self.width) as f32 * self.cell_size + self.cell_size * 0.5
                - 7500.)
                * 0.01,
        )
    }
    fn neighbors(&self, i: usize) -> Vec<usize> {
        let x = i % self.width;
        let z = i / self.width;
        let mut out = Vec::with_capacity(8);
        for (dx, dz) in [
            (-1, 0),
            (1, 0),
            (0, -1),
            (0, 1),
            (-1, -1),
            (1, -1),
            (-1, 1),
            (1, 1),
        ] {
            let (nx, nz) = (x as isize + dx, z as isize + dz);
            if nx < 0 || nz < 0 || nx >= self.width as isize || nz >= self.height as isize {
                continue;
            }
            let j = nz as usize * self.width + nx as usize;
            if self.open(j)
                && (dx == 0
                    || dz == 0
                    || (self.open(z * self.width + nx as usize)
                        && self.open(nz as usize * self.width + x)))
            {
                out.push(j)
            }
        }
        out
    }
    pub fn snap(&self, p: &mut Vec3) {
        if let Some(i) = self.index(*p) {
            if self.open(i) {
                p.y = self.height(*p);
                return;
            }
        }
        let mut best = None;
        let mut dist = f32::MAX;
        for dz in -10..=10 {
            for dx in -10..=10 {
                let q = *p + Vec3::new(dx as f32 * 0.5, 0., dz as f32 * 0.5);
                if let Some(i) = self.index(q) {
                    if self.open(i) {
                        let point = self.point(i);
                        let d = Vec2::new(point.x - p.x, point.z - p.z).length_squared();
                        if d < dist {
                            dist = d;
                            best = Some(point)
                        }
                    }
                }
            }
        }
        if let Some(q) = best {
            *p = q
        }
    }
    pub fn height(&self, p: Vec3) -> f32 {
        let x = (p.x * 100. + 7500. - self.origin[0]) / self.cell_size - 0.5;
        let z = (p.z * 100. + 7500. - self.origin[2]) / self.cell_size - 0.5;
        let (ix, iz) = (x.floor() as isize, z.floor() as isize);
        let (fx, fz) = (x - x.floor(), z - z.floor());
        let mut height = 0.;
        let mut weight = 0.;
        for (dx, dz, w) in [
            (0, 0, (1. - fx) * (1. - fz)),
            (1, 0, fx * (1. - fz)),
            (0, 1, (1. - fx) * fz),
            (1, 1, fx * fz),
        ] {
            let (nx, nz) = (ix + dx, iz + dz);
            if nx >= 0 && nz >= 0 && nx < self.width as isize && nz < self.height as isize {
                let i = nz as usize * self.width + nx as usize;
                if self.open(i) {
                    height += self.heights[i] * w;
                    weight += w;
                }
            }
        }
        if weight > 0.001 {
            height / weight * 0.01
        } else {
            self.index(p)
                .and_then(|i| self.heights.get(i))
                .copied()
                .unwrap_or(53.3)
                * 0.01
        }
    }
    pub fn ray(&self, origin: Vec3, dir: Vec3) -> Option<Vec3> {
        let direction = dir.normalize_or_zero();
        for n in 1..600 {
            let mut p = origin + direction * n as f32 * 0.3;
            if p.y <= self.height(p) {
                p.y = self.height(p);
                return Some(p);
            }
        }
        None
    }
    pub fn path(&self, start: Vec3, mut end: Vec3) -> VecDeque<Vec3> {
        self.snap(&mut end);
        if self.line_clear(start, end) {
            return VecDeque::from([end]);
        }
        let (Some(a), Some(b)) = (self.index(start), self.index(end)) else {
            return VecDeque::new();
        };
        let mut cost = vec![u32::MAX; self.flags.len()];
        let mut prev = vec![usize::MAX; cost.len()];
        let mut heap = BinaryHeap::new();
        cost[a] = 0;
        heap.push((Reverse(0), a));
        while let Some((_, i)) = heap.pop() {
            if i == b {
                break;
            }
            for j in self.neighbors(i) {
                let next = cost[i]
                    + if i % self.width == j % self.width || i / self.width == j / self.width {
                        10
                    } else {
                        14
                    };
                if next < cost[j] {
                    cost[j] = next;
                    prev[j] = i;
                    let dx = (j % self.width).abs_diff(b % self.width);
                    let dz = (j / self.width).abs_diff(b / self.width);
                    heap.push((Reverse(next + (dx.max(dz) * 10 + dx.min(dz) * 4) as u32), j));
                }
            }
        }
        if cost[b] == u32::MAX {
            return VecDeque::new();
        }
        let mut path = VecDeque::new();
        let mut i = b;
        while i != a {
            path.push_front(self.point(i));
            i = prev[i];
        }
        path.push_back(end);
        let points: Vec<_> = path.into_iter().collect();
        let mut smooth = VecDeque::new();
        let mut anchor = start;
        let mut i = 0;
        while i < points.len() {
            let mut far = i;
            for j in i + 1..points.len() {
                if self.line_clear(anchor, points[j]) {
                    far = j
                } else {
                    break;
                }
            }
            anchor = points[far];
            smooth.push_back(anchor);
            i = far + 1;
        }
        smooth
    }
    pub fn flow(&self, target: Vec3) -> Vec<u32> {
        let mut distance = vec![u32::MAX; self.flags.len()];
        let Some(i) = self.index(target) else {
            return distance;
        };
        let mut queue = VecDeque::from([i]);
        distance[i] = 0;
        while let Some(i) = queue.pop_front() {
            for j in self.neighbors(i) {
                if distance[j] == u32::MAX {
                    distance[j] = distance[i] + 1;
                    queue.push_back(j)
                }
            }
        }
        distance
    }
    pub fn chase(&self, pos: Vec3, target: Vec3, flow: &[u32]) -> Vec3 {
        let Some(i) = self.index(pos) else {
            return target - pos;
        };
        let Some(next) = self
            .neighbors(i)
            .into_iter()
            .min_by_key(|j| flow.get(*j).copied().unwrap_or(u32::MAX))
        else {
            return Vec3::ZERO;
        };
        if flow.get(i).copied().unwrap_or(0) > 2 {
            let mut d = self.point(next) - pos;
            d.y = 0.;
            d.normalize_or_zero()
        } else {
            (target - pos).with_y(0.).normalize_or_zero()
        }
    }
}
