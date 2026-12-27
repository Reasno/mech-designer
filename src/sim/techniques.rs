use super::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ImpactKind {
    Hit,
    Chip,
    Block,
    GuardBreak,
    Break,
    Parry,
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
            ImpactKind::GuardBreak => 26,
            ImpactKind::Parry => 22,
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
    pub beats: u8,
    pub interrupted: bool,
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
    pub fn offsets(kind: u8) -> &'static [u32] {
        match kind {
            0 => &[0, 9],
            1 => &[0, 6, 12],
            2 => &[0, 9],
            3 => &[0, 10],
            4 => &[0, 10],
            _ => &[0, 10],
        }
    }
    pub fn beats_at(&self) -> impl Iterator<Item = u32> + '_ {
        Self::offsets(self.kind)[..self.beats as usize]
            .iter()
            .map(|t| self.born + self.delay + t)
    }
    pub fn final_age(&self) -> u32 {
        self.delay + Self::offsets(self.kind).last().unwrap()
    }
    pub fn complete(&self) -> bool {
        self.beats as usize == Self::offsets(self.kind).len()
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
            if !matches!(kind, ImpactKind::Break | ImpactKind::GuardBreak) {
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
            beats: 0,
            interrupted: false,
        });
        let b = &mut self.bots[i];
        b.cd[3] = spec.n("cooldown");
        b.protect = 0.;
        b.act = Action::Skill;
        b.hold = (delay + Cast::offsets(k).last().unwrap() + 9) as f32 * DT;
        b.guard = false;
        b.vx = 0.;
        b.vz = 0.;
        self.cue = 3;
    }
    /// Control attached to telegraphed techniques. The anchor slam is the only
    /// root source: it locks a grounded victim's actuators for a short beat.
    pub(super) fn apply_kit_control(&mut self, kind: u8, j: usize, beat: u8) {
        let grounded = kind == 3
            && beat == 1
            && {
                let b = &self.bots[j];
                b.y <= arena::floor(self.map, b.x, b.z, b.y) + 0.25
            };
        let b = &mut self.bots[j];
        match kind {
            0 => b.apply_slow(1.1, 0.55),
            2 => b.apply_slow(1.3, 0.60),
            3 => {
                b.apply_slow(1.5, 0.55);
                if grounded {
                    b.apply_root(0.45);
                }
            }
            _ => {}
        }
    }
    pub(super) fn advance_casts(&mut self) {
        let mut n = 0;
        while n < self.casts.len() {
            let c = self.casts[n];
            let age = c.age(self.tick);
            if age >= c.final_age() + c.linger() {
                self.casts.remove(n);
                continue;
            }
            if !c.complete() && !c.interrupted {
                let b = &self.bots[c.owner];
                if !b.alive() || b.act != Action::Skill {
                    if c.beats == 0 {
                        self.casts.remove(n);
                        continue;
                    }
                    self.casts[n].interrupted = true;
                } else if age >= c.delay + Cast::offsets(c.kind)[c.beats as usize] {
                    self.casts[n].beats += 1;
                    self.release(c, c.beats);
                }
            }
            n += 1
        }
    }
    fn release(&mut self, c: Cast, beat: u8) {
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
                if c.kind == 0 && beat == 0 {
                    let map = self.map;
                    let bots = &self.bots;
                    self.shots.retain(|s| {
                        !(bots[s.owner].team != c.team && fan(s.p) && arena::clear(map, p, s.p))
                    });
                    return;
                }
                let power = if c.kind == 0 { power } else { power * if beat == 0 { 0.30 } else { 0.70 } };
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
                                && gap(q, forward(p, c.end, t)) < if beat == 0 { 0.33 } else { 0.5 }
                                && arena::clear(self.map, p, q)
                        }
                        _ => {
                            (q[0] - c.end[0]).hypot(q[2] - c.end[2]) <= if beat == 0 { 1.45 } else { 2.0 }
                                && q[1] >= c.end[1] - 0.1
                                && q[1] - c.end[1] <= 1.8
                                && arena::clear(self.map, [c.end[0], c.end[1] + 0.5, c.end[2]], q)
                                && arena::clear(self.map, p, [c.end[0], c.end[1] + 0.5, c.end[2]])
                        }
                    };
                    if hit {
                        let landed = self.hit_at(c.owner, j, power, id, q, std::array::from_fn(|n| {
                            q[n] - if c.kind == 3 { c.end[n] } else { p[n] }
                        }), beat != 0);
                        if landed {
                            self.apply_kit_control(c.kind, j, beat);
                        }
                    }
                }
            }
            1 => {
                if beat == 0 {
                    self.bots[c.owner].aim_gen += 1;
                }
                let q = c.end;
                let d = (q[0] - p[0]).hypot(q[2] - p[2]).max(0.5);
                if self.shots.len() < 96 {
                    let side = [-1., 0., 1.][beat as usize];
                    let yaw = c.yaw + side * 0.13;
                    let start = [
                        p[0] + c.yaw.cos() * side * 0.30,
                        p[1] + side.abs() * 0.13,
                        p[2] - c.yaw.sin() * side * 0.30,
                    ];
                    if !arena::clear(self.map, p, start)
                        || arena::solid(self.map, start[0], start[1], start[2], 0.)
                    {
                        return;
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
                        wait: 0.,
                        age: 0.,
                        bounce: 0,
                        cluster_carrier:false,
                        cluster_hits:0,
                        kind: 6,
                        alt: true,
                        home: arena::clear(self.map, p, q),
                        slow: 0.70,
                        slow_time: 0.8,
                    });
                }
            }
            4 => {
                for (i, b) in self.bots.iter_mut().enumerate() {
                    if b.team == c.team
                        && b.alive()
                        && (beat != 0 || i == c.owner)
                        && gap(p, b.pos()) <= c.radius
                        && arena::clear(self.map, p, b.pos())
                    {
                        b.shield = if i == c.owner {
                            (b.shield + power * 0.5).min(power)
                        } else {
                            power
                        };
                        b.shield_t = 3.;
                        b.shielding = Some(c.owner);
                    }
                }
            }
            _ => {
                let b = &mut self.bots[c.owner];
                if beat == 0 {
                    b.hot = false;
                    b.fuel = (b.fuel + power).min(b.d.p(2).n("tank"));
                } else {
                    b.overdrive = 4.5;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_designs::combat_builds;
    fn placed(k: u8, duo: bool) -> Battle {
        let mut d = crate::parts::Design::default();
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
        let c = b.casts[0];
        for (beat, offset) in Cast::offsets(c.kind).iter().enumerate() {
            b.tick = c.born + c.delay + offset - 1;
            b.advance_casts();
            assert_eq!(b.casts[0].beats as usize, beat);
            b.tick += 1;
            b.advance_casts();
            assert_eq!(b.casts[0].beats as usize, beat + 1);
        }
        assert!(b.casts[0].complete());
    }
    #[test]
    fn six_commands_keep_the_approved_shell() {
        for d in &combat_builds() {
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
                    assert!(b.shots.iter().all(|s| s.kind == 6 && s.damage == 46.));
                    assert_eq!(b.bots[0].aim_gen, 1);
                }
                4 => {
                    assert_eq!(b.bots[0].shield, 185.);
                    assert_eq!(b.bots[1].shielding, Some(0));
                    assert_eq!(b.bots[2].shield, 0.);
                    let ally_hp = b.bots[1].hp;
                    assert!(!b.hit(2, 1, 170., 100));
                    assert_eq!(b.bots[1].hp, ally_hp);
                    assert_eq!(b.bots[1].shield, 15.);
                }
                _ => {
                    assert_eq!(b.bots[0].fuel, 55.);
                    b.drill = true;
                    for _ in 0..255 {
                        b.advance(Some(Cmd::default()));
                    }
                    b.bots[0].cd[0] = 2.;
                    b.advance(Some(Cmd::default()));
                    assert!((b.bots[0].cd[0] - (2. - DT * 1.8)).abs() < 0.001);
                    for _ in 0..16 {
                        b.advance(Some(Cmd::default()));
                    }
                    b.bots[0].cd[0] = 2.;
                    b.advance(Some(Cmd::default()));
                    assert!((b.bots[0].cd[0] - (2. - DT)).abs() < 0.001);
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
    #[test]
    fn first_beat_has_its_own_effect_and_interrupts_cancel_only_pending_beats() {
        for k in 0..6 {
            let mut b = placed(k, true);
            b.bots[0].fuel = 0.;
            if k == 0 {
                b.fire(2, false);
                assert!(!b.shots.is_empty());
            }
            let hp = b.bots[2].hp;
            b.special(0);
            let cast = b.casts[0];
            b.tick = cast.delay;
            b.advance_casts();
            assert_eq!(b.casts[0].beats, 1);
            match k {
                0 => {
                    assert!(b.shots.is_empty());
                    assert_eq!(b.bots[2].hp, hp);
                }
                1 => assert_eq!(b.shots.len(), 1),
                2 | 3 => assert!(b.bots[2].hp < hp),
                4 => {
                    assert_eq!(b.bots[0].shield, 92.5);
                    assert_eq!(b.bots[1].shield, 0.);
                }
                _ => {
                    assert_eq!(b.bots[0].fuel, 55.);
                    assert_eq!(b.bots[0].overdrive, 0.);
                }
            }
            if k == 1 {
                b.projectiles();
                assert_eq!(b.shots.len(), 1);
                assert!(b.shots[0].age > 0.);
            }
            b.hit(3, 0, 100., 400);
            let hp = b.bots[2].hp;
            b.tick = cast.final_age();
            b.advance_casts();
            assert!(b.casts[0].interrupted);
            assert_eq!(b.casts[0].beats, 1);
            assert_eq!(b.bots[2].hp, hp);
            assert_eq!(b.shots.len(), if k == 1 { 1 } else { 0 });
            assert_eq!(b.bots[1].shield, 0.);
            assert_eq!(b.bots[0].overdrive, 0.);
        }
    }
}
