use super::*;

const ANCHOR_TICKS: u32 = 300;
const OVERDRIVE_SECONDS: f32 = 7.;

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
    pub charge_ticks: u32,
    tracking: bool,
    pub channel: bool,
    pub ground: [f32;3],
    field_clear: bool,
    pub wall_hp: f32,
}
impl Cast {
    pub fn age(&self, tick: u32) -> u32 {
        tick - self.born
    }
    pub fn linger(&self) -> u32 {
        match self.kind {
            2 => 25,
            3 => ANCHOR_TICKS,
            4 => WALL_TICKS,
            5 => (OVERDRIVE_SECONDS / DT).round() as u32,
            1 => 170,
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
    pub fn field(&self) -> Option<([f32;3], f32)> {
        if !self.complete() || self.interrupted || !self.field_clear {return None;}
        match self.kind {3=>Some((self.end,2.)),5=>Some((self.ground,3.)),_=>None}
    }
    pub fn wall(&self, tick: u32) -> Option<[f32; 3]> {
        (self.kind == 4 && self.complete() && self.wall_hp > 0.
            && self.age(tick) < self.final_age() + WALL_TICKS).then_some(self.end)
    }
    pub(super) fn damage_wall(&mut self, amount: f32) {
        self.wall_hp = (self.wall_hp - amount).max(0.);
    }
    fn covers(&self,map:usize,bot:&Bot)->bool {
        self.field().is_some_and(|(p,r)| {
            (bot.x-p[0]).hypot(bot.z-p[2])<=r && (bot.y-p[1]).abs()<1.5
                && arena::clear(map,[p[0],p[1]+0.45,p[2]],bot.pos())
        })
    }
}
fn gap(a: [f32; 3], b: [f32; 3]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}
pub(super) fn forward(p: [f32; 3], q: [f32; 3], s: f32) -> [f32; 3] {
    std::array::from_fn(|k| p[k] + (q[k] - p[k]) * s)
}
pub(super) const FALCON_SPEED: f32 = 16.;

fn falcon_aim(origin: [f32; 3], target: &Bot) -> [f32; 3] {
    let q = target.pos();
    let lead = (gap(origin, q) / FALCON_SPEED).min(0.12);
    std::array::from_fn(|k| q[k] + [target.vx, target.vy, target.vz][k] * lead)
}

pub(super) fn steer_falcon(shot: &mut Shot, target: &Bot) {
    let q = falcon_aim(shot.p, target);
    let [x, y, z] = std::array::from_fn(|k| q[k] - shot.p[k]);
    if x.hypot(z).hypot(y) < 0.001 {
        return;
    }
    let yaw = shot.v[0].atan2(shot.v[2]);
    let pitch = shot.v[1].atan2(shot.v[0].hypot(shot.v[2]));
    let yaw = yaw + wrap(x.atan2(z) - yaw).clamp(-8. * DT, 8. * DT);
    let pitch = pitch + (y.atan2(x.hypot(z)) - pitch).clamp(-7. * DT, 7. * DT);
    let planar = pitch.cos() * FALCON_SPEED;
    shot.v = [yaw.sin() * planar, pitch.sin() * FALCON_SPEED, yaw.cos() * planar];
}
// One clipped segment drives the sight, pilot flash and main beam collision.
fn beam_end(map: usize, p: [f32; 3], q: [f32; 3], radius: f32, yaw: f32) -> [f32; 3] {
    let d = gap(p, q);
    let dir = if d > 0.01 {
        std::array::from_fn(|n| (q[n] - p[n]) / d)
    } else {
        [yaw.sin(), 0., yaw.cos()]
    };
    let mut end = p;
    for step in 1..=(radius * 16.).ceil() as u32 {
        let t = (step as f32 / 16.).min(radius);
        let v = std::array::from_fn(|n| p[n] + t * dir[n]);
        if v[1] <= 0. || arena::solid(map, v[0], v[1], v[2], 0.) { break; }
        end = v;
    }
    end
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
            end = beam_end(self.cover.layout(self.map), p, q, radius, yaw);
        } else if k == 3 {
            end = forward(p, q, (radius / d).min(1.));
            end[1] = arena::floor(self.cover.layout(self.map), end[0], end[2], end[1]) + 0.07;
            // Anchor cannot be deployed through cover. Trace back to a visible footprint.
            let target=end;
            for step in (0..=60).rev() {
                let spot=forward(p,target,step as f32/60.);
                end=[spot[0],arena::floor(self.cover.layout(self.map),spot[0],spot[2],spot[1])+0.07,spot[2]];
                if arena::clear(self.cover.layout(self.map),p,[end[0],end[1]+0.5,end[2]]) {break;}
            }
        } else if k == 4 {
            let map = self.cover.layout(self.map);
            let (x, z) = arena::move_axis(map, b.x, b.y, b.z, yaw.sin() * 1.55, yaw.cos() * 1.55);
            end = [x, arena::floor(map, x, z, b.y), z];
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
            charge_ticks: 0,
            tracking: k == 2 && b.skill_held,
            channel: k==1 && b.skill_held,
            ground:[p[0],arena::floor(self.cover.layout(self.map),p[0],p[2],b.y)+0.06,p[2]],
            field_clear:k!=3 || arena::clear(self.cover.layout(self.map),p,[end[0],end[1]+0.5,end[2]]),
            wall_hp: 0.,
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
    pub(super) fn field_bonus(&self,i:usize)->f32 {
        let b=&self.bots[i];
        if self.casts.iter().any(|c|c.kind==5 && c.team==b.team && c.age(self.tick)<c.final_age()+c.linger() && c.covers(self.cover.layout(self.map),b)) {1.25} else {1.}
    }
    pub(super) fn advance_casts(&mut self) {
        let mut n = 0;
        while n < self.casts.len() {
            let mut c = self.casts[n];
            let age = c.age(self.tick);
            if age >= c.final_age() + c.linger() {
                self.casts.remove(n);
                continue;
            }
            let caster = &self.bots[c.owner];
            if c.kind == 1 && caster.alive() && caster.act == Action::Skill
                && !c.interrupted && (!c.complete() || c.channel)
            {
                let target = &self.bots[caster.target];
                if target.alive() && target.team != c.team {
                    c.target = caster.target;
                    c.source = caster.pos();
                    c.end = target.pos();
                    c.yaw = (c.end[0] - c.source[0]).atan2(c.end[2] - c.source[2]);
                    self.casts[n] = c;
                }
            }
            if c.tracking && caster.alive() && caster.act == Action::Skill {
                let target = &self.bots[caster.target];
                if target.alive() {
                    c.target = caster.target;
                    c.source = caster.pos();
                    let mut aim = target.pos();
                    // Lead ordinary lateral movement across the pilot flash. A dodge
                    // or change of direction after lock still evades the main beam.
                    let lead = Cast::offsets(2)[1] as f32 * DT;
                    if arena::clear(self.cover.layout(self.map), c.source, aim) {
                        (aim[0], aim[2]) = arena::move_axis(self.cover.layout(self.map), target.x, target.y, target.z,
                            (target.vx * lead).clamp(-0.9,0.9), (target.vz * lead).clamp(-0.9,0.9));
                    }
                    c.yaw = (aim[0]-c.source[0]).atan2(aim[2]-c.source[2]);
                    c.end = beam_end(self.cover.layout(self.map), c.source, aim, c.radius, c.yaw);
                }
                c.tracking = caster.skill_held;
                self.casts[n] = c;
            }
            let bot=&mut self.bots[c.owner];
            if c.kind==2 && bot.act==Action::Skill && !c.interrupted {bot.yaw=c.yaw;}
            if c.channel && (!bot.skill_held || !bot.alive() || bot.act!=Action::Skill) {
                self.casts[n].channel=false;
                if c.complete() && bot.alive() && bot.act == Action::Skill {
                    bot.start_skill_recovery();
                }
            }
            if c.kind==2 && c.beats==0 && !c.interrupted && bot.alive() && bot.act==Action::Skill
                && c.tracking && age>=c.delay && c.charge_ticks<42 {
                self.casts[n].delay+=1; self.casts[n].charge_ticks+=1; bot.hold+=DT;
                if self.casts[n].charge_ticks==42 {self.casts[n].tracking=false;}
                n+=1; continue;
            }
            if c.complete() && self.casts[n].channel {
                let ticks=age-c.final_age();
                let cost=24.*DT;
                    if ticks<=216 && bot.fuel>=cost && !bot.hot {
                    bot.fuel-=cost; bot.hold=0.18;
                    if ticks%12==0 {
                        self.fire_falcon(c, 0.);
                    }
                } else {
                    self.casts[n].channel = false;
                    bot.start_skill_recovery();
                }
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
                    if c.kind == 4 && self.casts[n].complete() {
                        let d = &self.bots[c.owner].d;
                        self.casts[n].wall_hp = d.p(4).n("power") * d.shield_capacity_scale();
                    }
                    if c.kind == 2 && c.beats == 1 {
                        if let Some((wall, _, point)) = tactics::first_wall(&self.casts, self.tick, c.source, c.end) {
                            c.end = point;
                            self.casts[n].end = point;
                            let damage = self.bots[c.owner].d.p(4).n("power")
                                * (1. + 0.8 * c.charge_ticks as f32 / 42.);
                            self.casts[wall].damage_wall(damage * height_firepower(c.source[1] - point[1]));
                            self.impact(point, 2, ImpactKind::Block, [c.yaw.sin(), 0., c.yaw.cos()], None);
                        }
                    }
                    self.release(c, c.beats);
                    if self.casts[n].complete() && !self.casts[n].channel {
                        self.bots[c.owner].start_skill_recovery();
                    }
                }
            }
            let field=self.casts[n];
            if field.kind==3 && field.complete() {
                for bot in &mut self.bots {
                    if bot.alive() && bot.team!=field.team && field.covers(self.cover.layout(self.map),bot) {bot.apply_slow(0.50,0.4);}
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
                    let map = self.cover.layout(self.map);
                    let bots = &self.bots;
                    self.shots.retain(|s| {
                        !(bots[s.owner].team != c.team && fan(s.p) && arena::clear(map, p, s.p))
                    });
                    return;
                }
                // Pilot beam and anchor marker telegraph the damaging impact.
                if beat==0 {return;}
                let power=power*(1.+0.80*c.charge_ticks as f32/42.);
                let axis: [f32; 3] = std::array::from_fn(|k| c.end[k] - p[k]);
                let cover_before=self.cover;
                for j in 0..self.bots.len() {
                    let b = &self.bots[j];
                    if !b.alive() || b.team == c.team {
                        continue;
                    }
                    let q = b.pos();
                    let hit = match c.kind {
                        0 => fan(q) && arena::clear(self.cover.layout(self.map), p, q),
                        2 => {
                            let len = gap(p, c.end);
                            let t = (0..3).map(|k| (q[k] - p[k]) * axis[k]).sum::<f32>()
                                / (len * len).max(0.0001);
                            (0.0..=1.0).contains(&t)
                                && gap(q, forward(p, c.end, t)) < if beat == 0 { 0.33 } else { 0.5 }
                                && arena::clear(self.cover.layout(self.map), p, q)
                        }
                        _ => {
                            (q[0] - c.end[0]).hypot(q[2] - c.end[2]) <= if beat == 0 { 1.45 } else { 2.0 }
                                && q[1] >= c.end[1] - 0.1
                                && q[1] - c.end[1] <= 1.8
                                && arena::clear(self.cover.layout(self.map), [c.end[0], c.end[1] + 0.5, c.end[2]], q)
                                && arena::clear(self.cover.layout(self.map), p, [c.end[0], c.end[1] + 0.5, c.end[2]])
                        }
                    };
                    if hit {
                        let damage = power * height_firepower(p[1] - q[1]);
                        let landed = self.resolve_hit(c.owner, j, damage, id, q, std::array::from_fn(|n| {
                            q[n] - if c.kind == 3 { c.end[n] } else { p[n] }
                        }), beat != 0, None, true);
                        if landed {
                            self.launch(c.owner,j);
                        }
                    }
                }
                for (id,a) in arena::CRATES[self.map].iter().enumerate() {
                    let center=[a[0],a[4]*0.52,a[1]];
                    let hit=match c.kind {
                        2=>cover_before.at(self.map,c.end,0.09)==Some(id),
                        0=>fan(center) && cover_before.first_on_ray(self.map,p,center)==Some(id),
                        3=>gap(center,c.end)<2.1 && arena::clear(self.map,c.source,c.end)
                            && cover_before.first_on_ray(self.map,[c.end[0],c.end[1]+0.4,c.end[2]],center)==Some(id),
                        _=>false
                    };
                    if hit {
                        let surface_y = if c.kind == 2 { c.end[1] } else { center[1] };
                        self.cover.strike(id, power * height_firepower(p[1] - surface_y), self.tick);
                    }
                }
            }
            1 => {
                if beat == 0 {
                    self.bots[c.owner].aim_gen += 1;
                }
                self.fire_falcon(c, [-1., 0., 1.][beat as usize]);
            }
            4 => {}
            _ => {
                let b = &mut self.bots[c.owner];
                if beat == 0 {
                    b.hot = false;
                    b.fuel = (b.fuel + power).min(b.d.p(2).n("tank"));
                } else {
                    b.overdrive = OVERDRIVE_SECONDS;
                }
            }
        }
    }

    fn fire_falcon(&mut self, cast: Cast, side: f32) {
        let target = &self.bots[cast.target];
        if self.shots.len() >= 96 || !target.alive() || target.team == cast.team {
            return;
        }
        let p = cast.source;
        let q = target.pos();
        let offset = [
            p[0] + cast.yaw.cos() * side * 0.30,
            p[1] + side.abs() * 0.13,
            p[2] - cast.yaw.sin() * side * 0.30,
        ];
        let start = if arena::clear(self.cover.layout(self.map), p, offset) { offset } else { p };
        let home = arena::clear(self.cover.layout(self.map), start, q);
        let predicted = falcon_aim(start, target);
        let aim = if home && arena::clear(self.cover.layout(self.map), start, predicted) { predicted } else { q };
        let [x, y, z] = std::array::from_fn(|k| aim[k] - start[k]);
        let yaw = x.atan2(z) + side * 0.08;
        let pitch = y.atan2(x.hypot(z));
        let planar = pitch.cos() * FALCON_SPEED;
        self.shots.push(Shot {
            path: FlightPath::new(start),
            action_id: cast.born * 4 + cast.owner as u32,
            width: 0.37,
            p: start,
            v: [yaw.sin() * planar, pitch.sin() * FALCON_SPEED, yaw.cos() * planar],
            owner: cast.owner,
            target: cast.target,
            lock_epoch: target.aim_gen,
            damage: self.bots[cast.owner].d.p(4).n("power") / 3.,
            launch_y: start[1],
            ttl: cast.radius / FALCON_SPEED,
            wait: 0.,
            age: 0.,
            bounce: 0,
            cluster_carrier: false,
            cluster_hits: 0,
            kind: 6,
            alt: true,
            home,
            slow: 1.,
            slow_time: 0.,
        });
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
    fn falcon_tracks_strafing_and_altitude_but_respects_dodge_and_cover() {
        let measure = |distance: f32, vx: f32, jump: bool, dodge: bool, cover: bool| {
            let mut b = placed(1, false);
            b.training = true; // Count contacts without a hit changing the prescribed path.
            b.bots[1].z = distance;
            if cover {
                b.map = 1;
                b.bots[0].x = 3.5;
                b.bots[0].z = -4.9;
                b.bots[1].x = 3.5;
                b.bots[1].z = 3.5;
            }
            b.special(0);
            let last = b.casts[0].final_age();
            for tick in 1..=120 {
                b.tick = tick;
                let t = tick as f32 * DT;
                let step = dodge && tick > last;
                if dodge && tick == last + 1 {
                    b.bots[1].aim_gen += 1;
                }
                if !cover {
                    let target = &mut b.bots[1];
                    target.x = vx * t + if step { ((tick - last) as f32 * 0.24).min(2.4) } else { 0. };
                    target.vx = vx;
                    if jump {
                        target.y = if t < 0.5 { t * 4. } else { (4. - t * 4.).max(0.) };
                        target.vy = if t < 0.5 { 4. } else if t < 1. { -4. } else { 0. };
                    }
                }
                b.advance_casts();
                b.projectiles();
                if dodge && tick == last + 1 {
                    assert!(b.shots.iter().all(|s| !s.home));
                }
            }
            b.fx.iter().filter(|fx| fx.kind == ImpactKind::Hit && fx.pair == Some((0, 1))).count()
        };
        let steady = measure(5., 0., false, false, false);
        let strafe = measure(8., 5., false, false, false);
        let airborne = measure(8., -3., true, false, false);
        let dodge = measure(8., 0., false, true, false);
        let cover = measure(8., 0., false, false, true);
        println!("Falcon contacts out of 3: steady {steady}, strafe {strafe}, airborne {airborne}, dodge {dodge}, cover {cover}");
        assert_eq!([steady, strafe, airborne, dodge, cover], [3, 3, 3, 0, 0]);
    }
    #[test]
    fn falcon_volley_and_followup_land_without_knockdown() {
        let mut b = placed(1, false);
        b.bots[1].z = 6.;
        let hp = b.bots[1].hp;
        b.bots[0].skill_held = true;
        b.special(0);
        let mut contacts = 0;
        for tick in 1..=90 {
            b.tick = tick;
            b.advance_casts();
            b.projectiles();
            assert_ne!(b.bots[1].act, Action::Down);
            assert!(b.bots[1].recovery.is_none());
            contacts += b.fx.iter().filter(|fx| fx.born == tick && fx.kind == ImpactKind::Hit && fx.pair == Some((0, 1))).count();
            if contacts == 4 { break; }
        }
        println!("Falcon opening and first followup: {contacts} hits, {} damage, no knockdown", hp - b.bots[1].hp);
        assert_eq!(contacts, 4);
        assert_eq!(b.bots[1].combo, 3);
    }
    #[test]
    fn falcon_switches_only_unlaunched_drones_during_the_volley_and_channel() {
        let mut b = placed(1, true);
        b.bots[2].x = -2.;
        b.bots[3].x = 2.;
        b.bots[0].target = 2;
        b.bots[0].skill_held = true;
        b.special(0);
        let c = b.casts[0];
        for tick in 1..=c.final_age() + 12 {
            b.tick = tick;
            if tick == c.delay + 1 {
                b.bots[0].target = 3;
                b.bots[0].y = 0.4;
            }
            if tick == c.final_age() + 1 {
                b.bots[0].target = 2;
            }
            b.advance_casts();
        }
        assert_eq!(b.shots.iter().map(|s| s.target).collect::<Vec<_>>(), [2, 3, 3, 2]);
        assert_eq!(b.shots[1].p, b.bots[0].pos());
        assert!(b.shots[0].v[0] < 0. && b.shots[1].v[0] > 0. && b.shots[3].v[0] < 0.);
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
    fn offensive_technique_damage_and_contact_windows() {
        for k in 0..4 {
            for moving in [false, true] {
                let mut b = placed(k, false);
                b.bots[1].z = 2.8;
                let hp = b.bots[1].hp;
                b.special(0);
                let impact_tick = b.casts[0].final_age();
                for tick in 1..=100 {
                    b.tick = tick;
                    if moving {
                        b.bots[1].x += 5. * DT;
                        b.bots[1].vx = 5.;
                    }
                    b.advance_casts();
                    b.projectiles();
                }
                println!("technique {k}, moving {moving}: damage {}, impact tick {impact_tick}", hp - b.bots[1].hp);
                assert_eq!(b.bots[1].hp < hp, !moving || k < 2);
            }
        }
        let mut wall = placed(0, false);
        wall.bots[1].z = 4.;
        let hp = wall.bots[1].hp;
        wall.special(0);
        pop(&mut wall);
        assert_eq!(wall.bots[1].hp, hp, "Sea wall damage does not extend its range");
    }
    #[test]
    fn root_sets_up_anchor_against_the_same_sideways_input() {
        let mut damage=[0;2];
        for setup in [false,true] {
            let mut b=placed(3,false); b.drill=true;
            b.bots[1].d.parts[3]=0;
            if setup {
                b.fire(1,true);
                for _ in 0..60 {b.advance(Some(Cmd::default())); if b.bots[0].root>0. {break;}}
                assert!((b.bots[0].root - PULSE_ROOT * b.bots[0].d.control_duration_scale()).abs() < 0.001);
            }
            let hp=b.bots[0].hp;
            b.special(1);
            for _ in 0..53 {b.advance(Some(Cmd{x:1.,..Default::default()}));}
            damage[setup as usize]=hp-b.bots[0].hp;
        }
        println!("lateral target: anchor alone {}, with pulse root {}",damage[0],damage[1]);
        assert_eq!(damage[0],0);assert!(damage[1]>100);
    }
    #[test]
    fn punish_windows_help_slow_techniques_without_removing_defense() {
        let beam = |defense| {
            let mut b = placed(2, false);
            b.drill = true;
            b.bots[0].d.parts[1] = 1;
            b.bots[0].y = 0.08;
            b.bots[0].vy = -8.6;
            b.advance(Some(Cmd::default()));
            assert_eq!(b.bots[0].act, Action::Land);
            b.special(1);
            let hp = b.bots[0].hp;
            let mut stepped = false;
            let impact = b.casts[0].final_age();
            for t in 0..impact {
                let step = defense && !stepped && b.bots[0].recovery_can_cancel();
                b.advance(Some(Cmd { x: 1., step, ..Cmd::default() }));
                if step { stepped = b.bots[0].act == Action::Step; }
                if t + 1 < impact { assert_eq!(b.bots[0].hp, hp); }
            }
            assert_eq!(stepped, defense);
            hp - b.bots[0].hp
        };
        let anchor = |recovery: bool| {
            let mut b = placed(3, false);
            b.drill = true;
            b.bots[0].d.parts[4] = 5;
            b.bots[0].d.parts[1] = 0;
            b.advance(Some(Cmd { skill: true, ..Cmd::default() }));
            for _ in 0..20 { b.advance(Some(Cmd::default())); }
            b.special(1);
            let hp = b.bots[0].hp;
            for _ in 0..b.casts[1].final_age() {
                if !recovery && b.bots[0].act == Action::SkillRecover {
                    b.bots[0].hold = b.bots[0].hold.min(9. * DT);
                }
                b.advance(Some(Cmd { x: 1., ..Cmd::default() }));
            }
            hp - b.bots[0].hp
        };
        let (walking, step) = (beam(false), beam(true));
        let (short, committed) = (anchor(false), anchor(true));
        println!("Beam at hard landing: walk {walking}, late L2 {step}; anchor at R2: 9-frame tail {short}, full recovery {committed}");
        assert!(walking > 100 && step == 0);
        assert!(committed > 100 && short == 0);
    }
    #[test]
    fn falcon_starts_recovery_only_when_the_channel_ends() {
        let mut b = placed(1, false);
        b.drill = true;
        let ready = Cmd { skill_held: true, ..Default::default() };
        b.advance(Some(Cmd { skill: true, ..ready }));
        for _ in 0..36 { b.advance(Some(Cmd { guard: true, step: true, ..ready })); }
        assert!(b.casts[0].complete() && b.casts[0].channel);
        assert_eq!(b.bots[0].act, Action::Skill);
        assert!(!b.bots[0].guard);
        let guard = Cmd { guard: true, ..Default::default() };
        b.advance(Some(guard));
        assert_eq!(b.bots[0].act, Action::SkillRecover);
        assert!(!b.casts[0].channel && !b.bots[0].recovery_can_cancel());
        for _ in 0..40 {
            if b.bots[0].recovery_can_cancel() { break; }
            b.advance(Some(Cmd { shoot: true, dash: true, ..Default::default() }));
            assert_eq!(b.bots[0].act, Action::SkillRecover);
        }
        assert!(b.bots[0].recovery_can_cancel());
        b.advance(Some(guard));
        assert!(b.bots[0].guard && !b.bots[0].parry_window());
    }
    #[test]
    fn charge_and_channel_trade_time_and_fuel_for_output() {
        let fire=|hold:bool| {
            let mut b=placed(2,false); b.drill=true;
            for t in 0..92 {b.advance(Some(Cmd{skill:t==0,skill_held:hold,..Default::default()}));}
            b.bots[1].max-b.bots[1].hp
        };
        let (tap,full)=(fire(false),fire(true));
        println!("beam damage: tap {tap}, full {full}");
        assert!(tap>0 && full>tap*17/10);
        let mut b=placed(1,false);b.drill=true;
        let tank=b.bots[0].fuel;
        for t in 0..58 {b.advance(Some(Cmd{skill:t==0,skill_held:true,..Default::default()}));}
        assert!(b.casts[0].channel && tank-b.bots[0].fuel>9.);
        let fuel=b.bots[0].fuel;
        b.advance(Some(Cmd::default()));
        assert!(!b.casts[0].channel && b.bots[0].fuel==fuel);
        let mut dry=placed(1,false);dry.drill=true;dry.bots[0].fuel=1.;
        for t in 0..40 {dry.advance(Some(Cmd{skill:t==0,skill_held:true,..Default::default()}));}
        assert!(!dry.casts[0].channel && dry.bots[0].fuel>=0.);
    }
    #[test]
    fn charging_beam_tracks_strafing_until_release_or_full_charge() {
        for (hold,dodge,expected_hit) in [(0,false,false),(48,false,true),(90,false,true),(48,true,false)] {
            let mut b=placed(2,false);
            b.bots[1].z=5.;
            b.bots[0].skill_held=hold>0;
            b.special(0);
            let hp=b.bots[1].hp;
            let mut locked=None;
            for tick in 1..=100 {
                b.tick=tick;
                b.bots[0].skill_held=tick<hold;
                let vx=if dodge && locked.is_some() {-5.} else {5.};
                b.bots[1].vx=vx;
                b.bots[1].x+=vx*DT;
                b.advance_casts();
                let cast=b.casts[0];
                if let Some(segment)=locked {
                    assert_eq!(cast.end,segment);
                } else if cast.beats>0 {
                    locked=Some(cast.end);
                }
                if cast.complete() {break;}
            }
            assert_eq!(b.bots[1].hp<hp,expected_hit,"hold {hold} dodge {dodge}");
        }
    }
    #[test]
    fn held_beam_switches_lock_but_stops_at_cover() {
        let mut b=placed(2,true); b.map=1;
        b.bots[0].x=3.5; b.bots[0].z=-4.9; b.bots[0].skill_held=true;
        b.bots[0].target=2; b.special(0);
        b.bots[3].x=3.5;b.bots[3].z=3.5;b.bots[0].target=3;
        let hp=b.bots[3].hp;
        for tick in 1..90 {
            b.tick=tick;b.advance_casts();
            assert_eq!(b.casts[0].target,3);
            assert!(b.casts[0].end[2]<b.bots[3].z);
            if b.casts[0].complete(){break;}
        }
        assert_eq!(b.bots[3].hp,hp);
    }
    #[test]
    fn fields_obey_teams_radius_and_expiration() {
        let mut b=placed(5,true); b.special(0);pop(&mut b);
        assert_eq!(b.field_bonus(0),1.25);assert_eq!(b.field_bonus(1),1.25);
        assert_eq!(b.field_bonus(2),1.);
        b.bots[1].x=4.;assert_eq!(b.field_bonus(1),1.);
        b.tick+=b.casts[0].linger(); b.advance_casts();assert_eq!(b.field_bonus(0),1.);
        let mut b=placed(3,true);b.special(0);
        b.bots[2].x=5.;b.bots[3].x=5.;pop(&mut b);
        b.bots[2].x=0.;b.bots[1].z=b.bots[2].z;b.advance_casts();
        assert!(b.bots[2].control_scale()<0.5 && b.bots[1].control_scale()==1.);
        b.tick+=ANCHOR_TICKS;b.advance_casts();assert!(b.casts.is_empty());
    }
    #[test]
    fn intact_shield_blocks_launch_and_control_until_it_expires() {
        let mut b=placed(4,false);b.drill=true;
        b.bots[0].d.parts[0] = 2;
        b.bots[0].d.parts[2] = 0;
        b.bots[0].d.parts[3] = 4;
        b.fire(0, true);
        assert_eq!(b.bots[0].shield,64.);
        let hp=b.bots[0].hp;
        assert!(!b.hit(1,0,24.,42));
        assert_eq!(b.bots[0].hp,hp);
        assert_eq!(b.bots[0].shield,40.);
        assert!(b.bots[0].recovery.is_none());
        b.bots[0].apply_root(1.);
        assert_eq!(b.bots[0].root,0.);
        for _ in 0..300 {b.advance(Some(Cmd::default()));}
        assert_eq!(b.bots[0].shield,0.);
        b.bots[0].apply_root(1.);
        assert_eq!(b.bots[0].root,1.);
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
                    let per_drone = b.bots[0].d.p(4).n("power") / 3.;
                    assert!(b.shots.iter().all(|s| s.kind == 6 && s.damage == per_drone));
                    assert_eq!(b.bots[0].aim_gen, 1);
                }
                4 => {
                    assert_eq!(b.casts[0].wall_hp, 160.);
                    assert!(b.casts[0].wall(b.tick).is_some());
                }
                _ => {
                    assert_eq!(b.bots[0].fuel, 70.);
                    b.drill = true;
                    for _ in 0..255 {
                        b.advance(Some(Cmd::default()));
                    }
                    b.bots[0].cd = [2.; 4];
                    b.advance(Some(Cmd::default()));
                    assert!(b.bots[0].overdrive > 0.);
                    for (slot, remaining) in b.bots[0].cd.into_iter().enumerate() {
                        let rate = if slot < 2 { OVERDRIVE_SHOOT_RATE } else { 1. };
                        assert!((remaining - (2. - DT * rate)).abs() < 0.001);
                    }
                    for _ in 0..170 {
                        b.advance(Some(Cmd::default()));
                    }
                    b.bots[0].cd[0] = 2.;
                    b.advance(Some(Cmd::default()));
                    assert_eq!(b.bots[0].overdrive, 0.);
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
                2 | 3 => assert_eq!(b.bots[2].hp, hp),
                4 => {
                    assert!(b.casts[0].wall(b.tick).is_none());
                }
                _ => {
                    assert_eq!(b.bots[0].fuel, 70.);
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
