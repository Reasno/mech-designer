use super::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ImpactKind {
    Hit,
    Chip,
    Block,
    Break,
}
#[derive(Clone, Copy)]
pub struct Impact {
    pub pair: Option<(usize, usize)>,
    pub dir: [f32; 3],
    pub p: [f32; 3],
    pub kind: ImpactKind,
    pub team: usize,
    pub born: u32,
    pub seed: u32,
}
impl Impact {
    pub fn life(self) -> u32 {
        match self.kind {
            ImpactKind::Break => 39,
            ImpactKind::Hit => 19,
            ImpactKind::Block => 22,
            ImpactKind::Chip => 13,
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Cast {
    pub owner: usize,
    pub target: usize,
    pub team: usize,
    pub kind: u8,
    pub born: u32,
    pub delay: u32,
    pub source: [f32; 3],
    pub end: [f32; 3],
    pub yaw: f32,
    pub radius: f32,
    pub fired: bool,
}
impl Cast {
    pub fn age(&self, tick: u32) -> u32 {
        tick - self.born
    }
    pub fn linger(&self) -> u32 {
        match self.kind {
            2 => 25,
            3 => 36,
            4 => 43,
            5 => 48,
            _ => 30,
        }
    }
}
fn gap(a: [f32; 3], b: [f32; 3]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}
pub(super) fn forward(p: [f32; 3], q: [f32; 3], s: f32) -> [f32; 3] {
    std::array::from_fn(|k| p[k] + (q[k] - p[k]) * s)
}
impl Battle {
    pub(super) fn impact(
        &mut self,
        p: [f32; 3],
        team: usize,
        kind: ImpactKind,
        dir: [f32; 3],
        pair: Option<(usize, usize)>,
    ) {
        if self.fx.len() >= 32 {
            if kind != ImpactKind::Break {
                return;
            }
            self.fx.remove(0);
        }
        self.fx.push(Impact {
            pair,
            dir,
            p,
            team,
            kind,
            born: self.tick,
            seed: self.tick.wrapping_mul(31) + self.fx.len() as u32,
        });
    }
    pub(super) fn special(&mut self, i: usize) {
        let b = &self.bots[i];
        let j = b.target;
        let q = self.bots[j].pos();
        let p = b.pos();
        let k = b.d.parts[4];
        let spec = b.d.p(4);
        let radius = spec.n("range");
        let delay = (spec.n("windup") / DT).round() as u32;
        let d = gap(p, q).max(0.001);
        let yaw = if d > 0.01 {
            (q[0] - p[0]).atan2(q[2] - p[2])
        } else {
            b.yaw
        };
        let mut end = q;
        if k == 2 {
            // Trace the same segment used by both the brass sight line and damage.
            end = p;
            let dir = if d > 0.01 {
                std::array::from_fn(|n| (q[n] - p[n]) / d)
            } else {
                [yaw.sin(), 0., yaw.cos()]
            };
            for step in 1..=(radius * 16.).ceil() as u32 {
                let t = (step as f32 / 16.).min(radius);
                let v = std::array::from_fn(|n| p[n] + t * dir[n]);
                if v[1] <= 0. || arena::solid(self.map, v[0], v[1], v[2], 0.) {
                    break;
                }
                end = v;
            }
        } else if k == 3 {
            end = forward(p, q, (radius / d).min(1.));
            end[1] = arena::floor(self.map, end[0], end[2], end[1]) + 0.07;
        }
        self.casts.push(Cast {
            owner: i,
            target: j,
            team: b.team,
            kind: k,
            born: self.tick,
            source: p,
            end,
            yaw,
            radius,
            delay,
            fired: false,
        });
        let b = &mut self.bots[i];
        b.cd[3] = spec.n("cooldown");
        b.protect = 0.;
        b.act = Action::Skill;
        b.hold = (delay + 9) as f32 * DT;
        b.vx = 0.;
        b.vz = 0.;
        self.cue = 3;
    }
    pub(super) fn advance_casts(&mut self) {
        let mut n = 0;
        while n < self.casts.len() {
            let c = self.casts[n];
            let age = c.age(self.tick);
            if age >= c.delay + c.linger()
                || (!c.fired
                    && (!self.bots[c.owner].alive() || self.bots[c.owner].act != Action::Skill))
            {
                self.casts.remove(n);
                continue;
            }
            if !c.fired && age >= c.delay {
                self.casts[n].fired = true;
                self.release(c);
            }
            n += 1
        }
    }
    fn release(&mut self, c: Cast) {
        let p = c.source;
        let power = self.bots[c.owner].d.p(4).n("power");
        let id = c.born * 4 + c.owner as u32;
        match c.kind {
            0 | 2 | 3 => {
                let fan = |q: [f32; 3]| {
                    let (x, z) = (q[0] - p[0], q[2] - p[2]);
                    let dist = x.hypot(z);
                    dist <= c.radius
                        && (q[1] - p[1]).abs() < 1.0
                        && (dist < 0.02 || (x * c.yaw.sin() + z * c.yaw.cos()) / dist >= 0.32)
                };
                if c.kind == 0 {
                    let map = self.map;
                    let bots = &self.bots;
                    self.shots.retain(|s| {
                        !(bots[s.owner].team != c.team && fan(s.p) && arena::clear(map, p, s.p))
                    });
                }
                let axis: [f32; 3] = std::array::from_fn(|k| c.end[k] - p[k]);
                for j in 0..self.bots.len() {
                    let b = &self.bots[j];
                    if !b.alive() || b.team == c.team {
                        continue;
                    }
                    let q = b.pos();
                    let hit = match c.kind {
                        0 => fan(q) && arena::clear(self.map, p, q),
                        2 => {
                            let len = gap(p, c.end);
                            let t = (0..3).map(|k| (q[k] - p[k]) * axis[k]).sum::<f32>()
                                / (len * len).max(0.0001);
                            (0.0..=1.0).contains(&t)
                                && gap(q, forward(p, c.end, t)) < 0.5
                                && arena::clear(self.map, p, q)
                        }
                        _ => {
                            (q[0] - c.end[0]).hypot(q[2] - c.end[2]) <= 2.0
                                && q[1] >= c.end[1] - 0.1
                                && q[1] - c.end[1] <= 1.8
                                && arena::clear(self.map, [c.end[0], c.end[1] + 0.5, c.end[2]], q)
                                && arena::clear(self.map, p, [c.end[0], c.end[1] + 0.5, c.end[2]])
                        }
                    };
                    if hit {
                        self.hit(c.owner, j, power, id);
                    }
                }
            }
            1 => {
                self.bots[c.owner].aim_gen += 1;
                let q = c.end;
                let d = (q[0] - p[0]).hypot(q[2] - p[2]).max(0.5);
                for (j, side) in [-1., 0., 1.].into_iter().enumerate() {
                    if self.shots.len() >= 96 {
                        break;
                    }
                    let yaw = c.yaw + side * 0.13;
                    let start = [
                        p[0] + c.yaw.cos() * side * 0.30,
                        p[1] + side.abs() * 0.13,
                        p[2] - c.yaw.sin() * side * 0.30,
                    ];
                    if !arena::clear(self.map, p, start)
                        || arena::solid(self.map, start[0], start[1], start[2], 0.)
                    {
                        continue;
                    }
                    self.shots.push(Shot {
                        path: FlightPath::new(start),
                        action_id: id,
                        width: 0.37,
                        p: start,
                        v: [yaw.sin() * 16., (q[1] - p[1]) / d * 16., yaw.cos() * 16.],
                        owner: c.owner,
                        target: c.target,
                        lock_epoch: self.bots[c.target].aim_gen,
                        damage: power / 3.,
                        ttl: c.radius / 16.,
                        wait: j as f32 * 0.085,
                        age: 0.,
                        bounce: 0,
                        kind: 6,
                        alt: true,
                        home: arena::clear(self.map, p, q),
                    });
                }
            }
            4 => {
                for b in &mut self.bots {
                    if b.team == c.team
                        && b.alive()
                        && gap(p, b.pos()) <= c.radius
                        && arena::clear(self.map, p, b.pos())
                    {
                        b.shield = power;
                        b.shield_t = 3.;
                        b.shielding = Some(c.owner);
                    }
                }
            }
            _ => {
                let b = &mut self.bots[c.owner];
                b.overdrive = 4.;
                b.hot = false;
                b.fuel = (b.fuel + power).min(b.d.p(2).n("tank"));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parts::DB;
    fn placed(k: u8, duo: bool) -> Battle {
        let mut d = DB.presets[0].clone();
        d.parts[4] = k;
        let mut b = Battle::new(0, vec![d; if duo { 4 } else { 2 }], 81);
        for (i, bot) in b.bots.iter_mut().enumerate() {
            bot.x = 0.;
            bot.z = if bot.team == 0 {
                -(i as f32) * 0.85
            } else {
                2.8
            };
        }
        b
    }
    fn pop(b: &mut Battle) {
        let at = b.casts[0].delay;
        b.tick += at - 1;
        b.advance_casts();
        assert!(!b.casts[0].fired);
        b.tick += 1;
        b.advance_casts();
        assert!(b.casts[0].fired);
    }
    #[test]
    fn six_commands_keep_the_approved_shell() {
        for d in &DB.presets {
            let v = d.visual_parts();
            assert_eq!(v, d.parts);
            for k in 0..6 {
                let mut other = d.clone();
                other.parts[4] = k;
                assert_eq!(other.visual_parts(), v);
            }
        }
    }
    #[test]
    fn all_six_resolve_once_after_their_tell() {
        for k in 0..6 {
            let mut b = placed(k, true);
            let hp = b.bots[2].hp;
            b.bots[0].fuel = 0.;
            b.special(0);
            assert!(!b.bots[0].can_cast());
            pop(&mut b);
            match k {
                0 | 2 | 3 => assert!(b.bots[2].hp < hp),
                1 => {
                    assert_eq!(b.shots.len(), 3);
                    assert!(b.shots.iter().all(|s| s.kind == 6 && s.damage == 38.));
                    assert_eq!(b.bots[0].aim_gen, 1);
                }
                4 => {
                    assert_eq!(b.bots[0].shield, 155.);
                    assert_eq!(b.bots[1].shielding, Some(0));
                    assert_eq!(b.bots[2].shield, 0.);
                }
                _ => {
                    assert_eq!(b.bots[0].fuel, 45.);
                    assert_eq!(b.bots[0].overdrive, 4.);
                    b.bots[0].cd[0] = 2.;
                    b.advance(Some(Cmd::default()));
                    assert!((b.bots[0].cd[0] - (2. - DT * 1.8)).abs() < 0.001);
                }
            }
            let after = (b.bots[2].hp, b.shots.len());
            b.advance_casts();
            assert_eq!((b.bots[2].hp, b.shots.len()), after);
        }
    }
    #[test]
    fn tells_can_be_evaded_and_cover_stops_offensive_techniques() {
        for k in [0, 2, 3] {
            let mut b = placed(k, false);
            let hp = b.bots[1].hp;
            b.special(0);
            b.bots[1].x = 6.;
            pop(&mut b);
            assert_eq!(hp, b.bots[1].hp);
        }
        for k in [2, 3] {
            let mut b = placed(k, false);
            b.map = 1;
            b.bots[0].x = 3.5;
            b.bots[0].z = -4.9;
            b.bots[1].x = 3.5;
            b.bots[1].z = 3.5;
            let hp = b.bots[1].hp;
            b.special(0);
            pop(&mut b);
            assert_eq!(hp, b.bots[1].hp);
        }
        let mut b = placed(2, false);
        b.special(0);
        b.bots[0].hp = 0;
        b.tick += 50;
        b.advance_casts();
        assert!(b.casts.is_empty());
    }
}
