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
impl Navigation {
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
    // Client nav flags are verified; this conservative trainer visibility rule
    // is not a reconstruction of League's server-side vision implementation.
    pub fn visible(&self, from:Vec3, to:Vec3) -> bool {
        if (to-from).with_y(0.).length()>13.5{return false;}
        let (Some(a),Some(b))=(self.index(from),self.index(to))else{return false;};
        let regions=self.brush_regions.get_or_init(||{
            let mut labels=vec![0;self.flags.len()];let mut region=0;
            for i in 0..labels.len(){if labels[i]!=0||self.flags[i]&1==0{continue;}region+=1;labels[i]=region;let mut queue=vec![i];
                while let Some(j)=queue.pop(){let x=j%self.width;let z=j/self.width;
                    for (dx,dz) in [(-1,0),(1,0),(0,-1),(0,1)]{let nx=x as isize+dx;let nz=z as isize+dz;if nx<0||nz<0||nx>=self.width as isize||nz>=self.height as isize{continue;}let k=nz as usize*self.width+nx as usize;if labels[k]==0&&self.flags[k]&1!=0{labels[k]=region;queue.push(k);}}
                }
            }labels
        });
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
