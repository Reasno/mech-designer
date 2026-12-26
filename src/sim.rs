use crate::{
    arena,
    parts::{Design, Rng},
};
mod techniques;
pub use techniques::{Cast, Impact, ImpactKind};
pub const DT: f32 = 1. / 60.;
pub const MAX_TICKS: u32 = 10800;
#[derive(Copy, Clone, Default, Debug)]
pub struct Cmd {
    pub x: f32,
    pub z: f32,
    pub shoot: bool,
    pub sub: bool,
    pub melee: bool,
    pub skill: bool,
    pub jump: bool,
    pub rise: bool,
    pub dash: bool,
    pub step: bool,
    pub guard: bool,
    pub lock: bool,
    pub burst: bool,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action {
    Idle,
    Main,
    Sub,
    Melee,
    Skill,
    Step,
    Dash,
    Land,
    Down,
}
#[derive(Clone)]
pub struct Bot {
    pub d: Design,
    pub team: usize,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub old: [f32; 3],
    pub yaw: f32,
    pub target: usize,
    pub hp: i32,
    pub max: i32,
    pub fuel: f32,
    pub vy: f32,
    pub vx: f32,
    pub vz: f32,
    pub cd: [f32; 4],
    pub act: Action,
    pub hold: f32,
    pub dead: f32,
    pub respawn_hp: i32,
    pub protect: f32,
    pub guard: bool,
    pub hot: bool,
    pub flash: f32,
    pub shield: f32,
    pub shield_t: f32,
    pub overdrive: f32,
    pub shielding: Option<usize>,
    pub meter: f32,
    pub burst: f32,
    pub combo: u8,
    pub chain: f32,
    pub confirmed: bool,
    pub aim_gen: u32,
    pub dx: f32,
    pub dz: f32,
    pub phase: f32,
    pub spent: i32,
    pub contribution: f32,
    pub supports: u8,
    support_events: std::collections::HashSet<u32>,
    windup: Option<(usize, u32)>,
    pub kills: u16,
    pub deaths: u16,
    pub stagger: f32,
    pub brain: Cmd,
}
impl Bot {
    pub fn can_cast(&self) -> bool {
        self.alive()
            && self.cd[3] <= 0.
            && self.stagger <= 0.
            && !matches!(
                self.act,
                Action::Down | Action::Land | Action::Dash | Action::Step | Action::Skill
            )
            && (self.act == Action::Idle || self.act == Action::Sub || self.burst > 0.)
    }
    fn new(d: Design, t: usize, x: f32, z: f32, target: usize) -> Self {
        let max = d.p(0).n("hp") as i32;
        let fuel = d.p(2).n("tank");
        Self {
            d,
            team: t,
            x,
            y: 0.,
            z,
            old: [x, 0., z],
            yaw: if t == 0 { 0. } else { std::f32::consts::PI },
            target,
            hp: max,
            max,
            fuel,
            vy: 0.,
            vx: 0.,
            vz: 0.,
            cd: [0.; 4],
            act: Action::Idle,
            hold: 0.,
            dead: 0.,
            respawn_hp: max,
            protect: 0.,
            guard: false,
            hot: false,
            flash: 0.,
            shield: 0.,
            shield_t: 0.,
            overdrive: 0.,
            shielding: None,
            meter: 0.,
            burst: 0.,
            combo: 0,
            chain: 0.,
            confirmed: false,
            aim_gen: 0,
            dx: 0.,
            dz: 0.,
            phase: 0.,
            spent: 0,
            contribution: 0.,
            supports: 0,
            support_events: Default::default(),
            windup: None,
            kills: 0,
            deaths: 0,
            stagger: 0.,
            brain: Cmd::default(),
        }
    }
    pub fn pos(&self) -> [f32; 3] {
        [self.x, self.y + 0.62, self.z]
    }
    pub fn alive(&self) -> bool {
        self.hp > 0
    }
}
#[derive(Clone)]
pub struct Shot {
    pub path: FlightPath,
    pub action_id: u32,
    pub width: f32,
    pub p: [f32; 3],
    pub v: [f32; 3],
    pub owner: usize,
    pub target: usize,
    pub lock_epoch: u32,
    pub damage: f32,
    pub ttl: f32,
    pub wait: f32,
    pub age: f32,
    pub bounce: u8,
    pub kind: u8,
    pub alt: bool,
    pub home: bool,
}
// Last ten simulation samples, including the posed emitter at launch. The
// renderer reads these; no collision or guidance code reads the painted path.
#[derive(Clone, Copy)]
pub struct FlightPath {
    samples: [[f32; 3]; 10],
    head: usize,
    pub len: usize,
}
impl FlightPath {
    pub fn new(p: [f32; 3]) -> Self {
        Self {
            samples: [p; 10],
            head: 0,
            len: 1,
        }
    }
    pub fn back(&self, n: usize) -> [f32; 3] {
        self.samples[(self.head + 10 - n.min(self.len - 1)) % 10]
    }
    fn push(&mut self, p: [f32; 3]) {
        self.head = (self.head + 1) % 10;
        self.samples[self.head] = p;
        self.len = (self.len + 1).min(10);
    }
}
#[derive(Clone, Copy)]
pub struct Release {
    pub owner: usize,
    pub kind: u8,
    pub alt: bool,
    pub p: [f32; 3],
    pub v: [f32; 3],
    pub born: u32,
}
#[derive(Clone, Copy)]
pub struct Trace {
    pub path: FlightPath,
    pub kind: u8,
    pub alt: bool,
    pub team: usize,
    pub born: u32,
}
pub fn emitter(b: &Bot, kind: u8) -> [f32; 3] {
    let (x, h, z) = match kind {
        2 => (-0.32, 0.58, 0.13),
        3 => (-0.37, 0.38, 0.13),
        4 => (-0.32, 0.59, 0.22),
        5 => (-0.30, 0.78, 0.13),
        _ => (-0.316, 0.6, 0.32),
    };
    let (s, c) = b.yaw.sin_cos();
    [
        b.x + x * c + z * s,
        b.y + h - if b.d.parts[1] == 4 { 0.12 } else { 0. },
        b.z - x * s + z * c,
    ]
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Outcome {
    Winner(usize),
    Draw,
}
#[derive(Debug)]
pub struct Score {
    pub result: u32,
    pub impact: u32,
    pub economy: u32,
    pub total: u32,
    pub rank: char,
}
pub fn score(
    outcome: Outcome,
    team: usize,
    effect: f32,
    support: u8,
    spent: i32,
    duo: bool,
) -> Score {
    let r = match outcome {
        Outcome::Winner(t) if t == team => 35,
        Outcome::Draw => 20,
        _ => 15,
    };
    let a = 45.
        * ((effect + support.min(3) as f32 * 250.) / if duo { 1250. } else { 2500. }).clamp(0., 1.);
    let b = 20. * (1. - spent.clamp(0, 6000) as f32 / 6000.);
    let total = (r as f32 + a + b).round() as u32;
    Score {
        result: r,
        impact: a.round() as u32,
        economy: total - r - a.round() as u32,
        total,
        rank: if total >= 85 {
            'S'
        } else if total >= 70 {
            'A'
        } else if total >= 45 {
            'B'
        } else {
            'C'
        },
    }
}
pub fn restore(max: i32, bank: i32, cost: i32) -> i32 {
    (max * bank.clamp(0, cost) + cost - 1) / cost
}
pub struct Battle {
    pub drill: bool,
    pub bots: Vec<Bot>,
    pub shots: Vec<Shot>,
    pub releases: Vec<Release>,
    pub traces: Vec<Trace>,
    pub bank: [i32; 2],
    pub tick: u32,
    pub map: usize,
    pub outcome: Option<Outcome>,
    pub rng: Rng,
    pub fx: Vec<Impact>,
    pub casts: Vec<Cast>,
    pub cue: u8,
}
fn wrap(v: f32) -> f32 {
    (v + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
}
fn norm(x: f32, z: f32) -> (f32, f32) {
    let d = x.hypot(z).max(0.001);
    (x / d, z / d)
}
fn dist(a: &Bot, b: &Bot) -> f32 {
    (a.x - b.x).hypot(a.z - b.z)
}
fn dec(v: &mut f32) {
    *v = (*v - DT).max(0.)
}
impl Battle {
    pub fn new(map: usize, roster: Vec<Design>, seed: u64) -> Self {
        assert!(map < 3 && (roster.len() == 2 || roster.len() == 4));
        let half = roster.len() / 2;
        let bots = roster
            .into_iter()
            .enumerate()
            .map(|(i, d)| {
                let t = i / half;
                Bot::new(
                    d,
                    t,
                    if half == 1 {
                        0.
                    } else {
                        if i % 2 == 0 { -3.0 } else { 3.0 }
                    },
                    if t == 0 { -8.4 } else { 8.4 },
                    (i + half) % (2 * half),
                )
            })
            .collect();
        Self {
            map,
            drill: false,
            bots,
            shots: Vec::with_capacity(96),
            releases: Vec::with_capacity(24),
            traces: Vec::with_capacity(16),
            bank: [6000; 2],
            tick: 0,
            outcome: None,
            rng: Rng(seed),
            fx: Vec::with_capacity(32),
            casts: Vec::with_capacity(4),
            cue: 0,
        }
    }
    fn enemies(&self, i: usize) -> Vec<usize> {
        (0..self.bots.len())
            .filter(|&j| self.bots[j].team != self.bots[i].team && self.bots[j].alive())
            .collect()
    }
    fn ai(&self, i: usize) -> Cmd {
        let b = &self.bots[i];
        let t = &self.bots[b.target];
        if !t.alive() {
            return Cmd::default();
        }
        let d = dist(b, t);
        let toward = norm(t.x - b.x, t.z - b.z);
        let sight = arena::clear(self.map, b.pos(), t.pos());
        let phase = (self
            .rng
            .0
            .wrapping_mul(0x9e3779b97f4a7c15)
            .rotate_right((i as u32 + 1) * 11)
            % 211) as u32;
        let clock = self.tick + i as u32 * 41 + phase;
        let side = if (clock / 125 + i as u32) % 2 == 0 {
            1.
        } else {
            -1.
        };
        let mut z = if d > 8.0 {
            0.95
        } else if d < 3. {
            -0.18
        } else {
            0.18
        };
        let mut x = if d > 9. { -0.16 * side } else { -0.82 * side };
        if !sight {
            let flank = if b.x.abs() > 1. {
                b.x.signum()
            } else if i % 2 == 0 {
                -1.
            } else {
                1.
            };
            let waypoint = if self.map == 1 {
                [flank * 8., if b.x.abs() < 6. { b.z } else { t.z }]
            } else {
                [t.x + side * 3., t.z]
            };
            let v = norm(waypoint[0] - b.x, waypoint[1] - b.z);
            x = v.1 * toward.0 - v.0 * toward.1;
            z = v.0 * toward.0 + v.1 * toward.1;
        }
        let threat = self
            .shots
            .iter()
            .any(|s| s.target == i && s.wait <= 0. && (s.p[0] - b.x).hypot(s.p[2] - b.z) < 3.);
        let ally = self
            .bots
            .iter()
            .enumerate()
            .find(|(j, a)| *j != i && a.team == b.team && a.alive())
            .map(|(_, a)| a);
        let guard_ally = ally.is_some_and(|a| a.hp < a.max / 2 && dist(b, a) < 2.3);
        if let Some(a) = ally {
            let gap = dist(b, a);
            if sight
                && ((gap > 9. && d > 4.)
                    || (a.act == Action::Land && a.hp < a.max / 2 && gap > 1.15 && gap < 5.))
            {
                let v = norm(a.x + side * 0.9 - b.x, a.z - b.z);
                x = v.1 * toward.0 - v.0 * toward.1;
                z = v.0 * toward.0 + v.1 * toward.1;
            }
        }
        let change = self.bots.len() == 4
            && clock % 132 < 6
            && (!sight || ally.is_some_and(|a| a.target == b.target && d > 9.));
        Cmd {
            x,
            z,
            shoot: sight && d < b.d.p(3).n("range"),
            sub: sight && d < 14. && clock % 70 < 14,
            melee: d < 1.7,
            skill: match b.d.parts[4] {
                0 => sight && (d < 3.4 || threat),
                1 => sight && d < 12.,
                2 => sight && d < 14.5,
                3 => sight && d < 11.5 && (t.vx.hypot(t.vz) < 3. || clock % 90 < 18),
                4 => guard_ally || threat || (d < 6. && b.hp < b.max * 2 / 3),
                _ => (sight && d < 9.) || b.fuel < b.d.p(2).n("tank") * 0.47,
            },
            jump: (!sight && clock % 100 < 6) || clock % 210 < 6,
            rise: !sight && clock % 100 < 28,
            dash: d > 11. && clock % 100 < 6,
            step: threat && clock % 32 < 12,
            guard: threat && clock % 32 >= 12,
            lock: change,
            burst: b.meter >= 100.,
        }
    }
    pub fn advance(&mut self, player: Option<Cmd>) {
        if self.outcome.is_some() {
            return;
        }
        self.tick += 1;
        self.cue = 0;
        self.fx.retain(|e| self.tick - e.born < e.life());
        self.releases.retain(|e| self.tick - e.born < 14);
        self.traces.retain(|e| self.tick - e.born < 9);
        for i in 0..self.bots.len() {
            if !self.bots[self.bots[i].target].alive() {
                if let Some(j) = self
                    .bots
                    .iter()
                    .position(|e| e.team != self.bots[i].team && e.alive())
                {
                    self.bots[i].target = j
                }
            }
        }
        let n = self.bots.len();
        for i in 0..n {
            let mut c = if i == 0 && player.is_some() {
                player.unwrap()
            } else if self.drill {
                Cmd::default()
            } else {
                if self.tick % 6 == 1 {
                    self.bots[i].brain = self.ai(i)
                }
                let mut a = self.bots[i].brain;
                if self.tick % 6 != 1 {
                    a.step = false;
                    a.jump = false;
                    a.lock = false;
                    a.dash = false
                }
                a
            };
            if !self.bots[i].alive() {
                self.revive(i);
                continue;
            }
            if c.lock {
                let ids = self.enemies(i);
                if !ids.is_empty() {
                    let cur = ids
                        .iter()
                        .position(|v| *v == self.bots[i].target)
                        .unwrap_or(0);
                    self.bots[i].target = ids[(cur + 1) % ids.len()]
                }
            }
            let t = self.bots[i].target;
            let pt = self.bots[t].pos();
            let b = &mut self.bots[i];
            b.old = [b.x, b.y, b.z];
            let (fx, fz) = norm(pt[0] - b.x, pt[2] - b.z);
            for (slot, cd) in b.cd.iter_mut().enumerate() {
                *cd = (*cd
                    - DT * if slot < 2 && b.overdrive > 0. {
                        1.8
                    } else {
                        1.
                    })
                .max(0.);
            }
            for v in [
                &mut b.protect,
                &mut b.flash,
                &mut b.chain,
                &mut b.burst,
                &mut b.shield_t,
                &mut b.overdrive,
                &mut b.stagger,
            ] {
                dec(v)
            }
            if b.shield_t == 0. {
                b.shield = 0.;
                b.shielding = None
            }
            if b.chain == 0. {
                b.combo = 0
            }
            dec(&mut b.hold);
            if b.hold == 0. {
                b.act = Action::Idle
            }
            if c.burst && b.meter >= 100. && b.protect == 0. && b.act != Action::Down {
                b.meter = 0.;
                b.burst = 6.;
                b.fuel = (b.fuel + b.d.p(2).n("tank") * 0.5).min(b.d.p(2).n("tank"));
                b.hot = false;
                b.hold = 0.;
                b.act = Action::Idle
            }
            let h = arena::floor(self.map, b.x, b.z, b.y);
            let grounded = b.y <= h + 0.025 && b.vy <= 0.;
            let hard = matches!(b.act, Action::Land | Action::Down) || b.stagger > 0.;
            if hard {
                c = Cmd::default()
            }
            let goal = fx.atan2(fz);
            let turn = b.d.p(0).n("turn").to_radians() * DT;
            b.yaw += wrap(goal - b.yaw).clamp(-turn, turn);
            let mov = c.x.hypot(c.z).max(1.);
            // Camera right is forward cross up: (-fz, 0, fx).
            let mut mx = (c.z * fx - c.x * fz) / mov;
            let mut mz = (c.z * fz + c.x * fx) / mov;
            let free = b.act == Action::Idle || (b.burst > 0. && b.act != Action::Skill);
            let cancel = free
                || matches!(b.act, Action::Main | Action::Sub)
                || (b.act == Action::Melee && b.confirmed && c.step);
            if (c.step || c.dash) && cancel && !b.hot && b.fuel >= if c.step { 18. } else { 22. } {
                if mx.hypot(mz) < 0.05 {
                    mx = fx;
                    mz = fz
                }
                let (ax, az) = norm(mx, mz);
                b.dx = ax;
                b.dz = az;
                b.act = if c.step { Action::Step } else { Action::Dash };
                b.hold = if c.step { 0.16 } else { 0.35 };
                b.fuel -= if c.step { 18. } else { 22. };
                if c.step {
                    b.aim_gen = b.aim_gen.wrapping_add(1)
                }
            }
            if c.jump && grounded && !hard && !b.hot {
                b.vy = 5.8
            }
            if c.rise && b.y < 4.8 && !b.hot && !hard && b.fuel > 0. {
                b.vy = (b.vy + 20. * DT).min(4.1);
                b.fuel -= b.d.p(2).n("rise_cost") * DT
            }
            let (wx, wz) = if matches!(b.act, Action::Dash | Action::Step) {
                let speed = if b.act == Action::Step {
                    b.d.p(1).n("step") / 0.16
                } else {
                    b.d.p(2).n("dash")
                };
                (b.dx * speed, b.dz * speed)
            } else {
                let speed = if hard || b.act == Action::Skill {
                    0.
                } else {
                    b.d.p(1).n("speed") * if c.guard { 0.35 } else { 1. }
                };
                (mx * speed, mz * speed)
            };
            let aa = if matches!(b.act, Action::Dash | Action::Step) {
                1000.
            } else {
                b.d.p(1).n("accel")
            };
            b.vx += (wx - b.vx).clamp(-aa * DT, aa * DT);
            b.vz += (wz - b.vz).clamp(-aa * DT, aa * DT);
            (b.x, b.z) = arena::move_axis(self.map, b.x, b.y, b.z, b.vx * DT, b.vz * DT);
            b.vy -= 13. * DT;
            let ny = b.y + b.vy * DT;
            if b.vy > 0. && arena::solid(self.map, b.x, ny + 0.94, b.z, 0.09) {
                b.vy = 0.
            } else {
                b.y = ny
            }
            let floor = arena::floor(self.map, b.x, b.z, b.old[1].max(b.y));
            if b.y <= floor {
                if !grounded && b.vy < -0.9 {
                    b.act = Action::Land;
                    b.hold = b.d.p(1).n("landing") + if b.hot { 0.38 } else { 0. }
                }
                b.y = floor;
                b.vy = 0.;
                if b.act == Action::Idle && !c.rise {
                    b.fuel = (b.fuel + b.d.p(2).n("charge") * DT).min(b.d.p(2).n("tank"));
                    if b.fuel >= 22. {
                        b.hot = false
                    }
                }
            }
            if b.fuel <= 0. {
                b.hot = true;
                b.fuel = 0.
            }
            b.phase += b.vx.hypot(b.vz) * DT * 4.;
            b.guard = c.guard && !hard && matches!(b.act, Action::Idle);
            if hard
                || matches!(
                    b.act,
                    Action::Step | Action::Dash | Action::Down | Action::Land
                )
            {
                continue;
            }
            if c.skill && b.can_cast() {
                self.special(i)
            } else if c.melee && b.cd[2] <= 0. && free {
                self.strike(i)
            } else if c.sub && b.cd[1] <= 0. && (free || b.act == Action::Main) {
                self.fire(i, true)
            } else if c.shoot && b.cd[0] <= 0. && free {
                self.fire(i, false)
            }
        }
        self.advance_casts();
        self.projectiles();
        for i in 0..n {
            if let Some((j, id)) = self.bots[i].windup {
                if !self.bots[i].alive() || self.bots[i].act != Action::Melee {
                    self.bots[i].windup = None
                } else if self.tick * 4 >= id + 20 {
                    self.bots[i].windup = None;
                    if self.bots[j].alive()
                        && dist(&self.bots[i], &self.bots[j]) <= 1.8
                        && (self.bots[i].y - self.bots[j].y).abs() < 1.0
                        && arena::clear(self.map, self.bots[i].pos(), self.bots[j].pos())
                    {
                        self.bots[i].confirmed = self.hit(i, j, 70., id);
                    }
                }
            }
        }
        self.settle();
        if self.outcome.is_none() && self.tick >= MAX_TICKS {
            let vitality = |t| {
                self.bots
                    .iter()
                    .filter(|b| b.team == t)
                    .map(|b| (b.hp.max(0) as i64 * 1000000) / b.max as i64)
                    .sum::<i64>()
            };
            let a = (self.bank[0], vitality(0));
            let b = (self.bank[1], vitality(1));
            self.outcome = Some(if a == b {
                Outcome::Draw
            } else {
                Outcome::Winner(usize::from(b > a))
            })
        }
    }
    fn revive(&mut self, i: usize) {
        let b = &mut self.bots[i];
        if b.dead <= 0. {
            return;
        }
        dec(&mut b.dead);
        if b.dead > 0. {
            return;
        }
        let t = b.team;
        let mut best = (f32::NEG_INFINITY, 0., 0.);
        for x in [-8., 0., 8.] {
            for z in [-8., 8.] {
                let score = self
                    .bots
                    .iter()
                    .filter(|p| p.team != t && p.alive())
                    .map(|p| f32::hypot(p.x - x, p.z - z))
                    .fold(60., f32::min)
                    - (self
                        .shots
                        .iter()
                        .filter(|s| (s.p[0] - x).hypot(s.p[2] - z) < 3.)
                        .count() as f32)
                        * 8.;
                if score > best.0 {
                    best = (score, x, z)
                }
            }
        }
        let b = &mut self.bots[i];
        b.x = best.1;
        b.z = best.2;
        b.y = 0.;
        b.old = [b.x, b.y, b.z];
        b.hp = b.respawn_hp;
        b.fuel = b.d.p(2).n("tank");
        b.vy = 0.;
        b.vx = 0.;
        b.vz = 0.;
        b.hot = false;
        b.protect = 1.;
        b.shield = 0.;
        b.shield_t = 0.;
        b.shielding = None;
        b.overdrive = 0.;
        b.combo = 0;
        b.chain = 0.;
        b.stagger = 0.;
        b.hold = 0.;
        b.act = Action::Idle;
        b.cd = [0.; 4];
        b.aim_gen += 1;
    }
    fn strike(&mut self, i: usize) {
        let j = self.bots[i].target;
        let p = self.bots[j].pos();
        let b = &mut self.bots[i];
        let d = (p[0] - b.x).hypot(p[2] - b.z);
        b.cd[2] = 0.37;
        b.act = Action::Melee;
        b.hold = 0.25;
        b.protect = 0.;
        b.confirmed = false;
        if d < 2.25 && (b.y + 0.62 - p[1]).abs() < 1.05 && arena::clear(self.map, b.pos(), p) {
            let (dx, dz) = norm(p[0] - b.x, p[2] - b.z);
            let l = (d - 1.12).clamp(0., 0.45);
            (b.x, b.z) = arena::move_axis(self.map, b.x, b.y, b.z, dx * l, dz * l);
            if (p[0] - b.x).hypot(p[2] - b.z) <= 1.8 {
                self.bots[i].windup = Some((j, self.tick * 4 + i as u32));
            }
        }
    }
    fn fire(&mut self, i: usize, alt: bool) {
        let j = self.bots[i].target;
        let tgt = self.bots[j].pos();
        let genid = self.bots[j].aim_gen;
        let b = &mut self.bots[i];
        let a = b.d.p(3);
        let k = b.d.parts[3];
        let p = b.pos();
        let dmg = a.n(if alt { "sub_damage" } else { "damage" });
        b.cd[alt as usize] = a.n(if alt { "sub_cd" } else { "cooldown" });
        b.act = if alt { Action::Sub } else { Action::Main };
        b.hold = if alt { 0.23 } else { 0.14 };
        b.protect = 0.;
        let count = match (k, alt) {
            (1, _) | (3, true) | (5, false) => 3,
            (5, true) => 2,
            _ => 1,
        };
        let range = a.n("range");
        let d = (p[0] - tgt[0]).hypot(p[2] - tgt[2]);
        let red = d < range && d > 0.01 && arena::clear(self.map, p, tgt);
        let yaw = if red {
            (tgt[0] - p[0]).atan2(tgt[2] - p[2])
        } else {
            b.yaw
        };
        let sp = if k == 3 { 38. } else { 19. };
        let vy = if red {
            (tgt[1] - p[1]) / d.max(0.5) * sp
        } else {
            0.
        };
        for n in 0..count {
            if self.shots.len() >= 96 {
                break;
            }
            let spread = if k == 3 && alt {
                (n as f32 - 1.) * 0.035
            } else if (k == 1 && alt) || (k == 5 && !alt) {
                (n as f32 - 1.) * 0.064
            } else {
                0.
            };
            let delay = match (k, alt) {
                (0, true) => 0.32,
                (3, false) => a.n("windup"),
                (3, true) => a.n("windup") + n as f32 * 0.065,
                (1, false) => n as f32 * 0.065,
                (5, true) => n as f32 * 0.26,
                _ => 0.,
            };
            self.shots.push(Shot {
                path: FlightPath::new(emitter(b, k)),
                action_id: self.tick * 4 + i as u32,
                width: a.n("contact_width"),
                p: [p[0] + yaw.sin() * 0.38, p[1], p[2] + yaw.cos() * 0.38],
                v: [
                    (yaw + spread).sin() * sp,
                    vy + if k == 2 { 1.8 } else { 0. },
                    (yaw + spread).cos() * sp,
                ],
                owner: i,
                target: j,
                lock_epoch: genid,
                damage: dmg / count as f32,
                ttl: range / sp + if k == 4 { 0.65 } else { 0.1 },
                wait: delay,
                age: 0.,
                bounce: u8::from(k == 2 && alt),
                kind: k,
                alt,
                home: red,
            })
        }
        self.cue = 1;
    }
    fn projectiles(&mut self) {
        let mut hits = Vec::new();
        let mut ric = Vec::new();
        let bots = &self.bots;
        let map = self.map;
        let releases = &mut self.releases;
        let traces = &mut self.traces;
        let mut finish = |s: &Shot, end: [f32; 3]| {
            if traces.len() >= 16 || !matches!(s.kind, 0 | 2 | 3 | 4) {
                return;
            }
            let mut path = s.path;
            path.push(end);
            traces.push(Trace {
                path,
                kind: s.kind,
                alt: s.alt,
                team: bots[s.owner].team,
                born: self.tick,
            });
        };
        let tick = self.tick;
        self.shots.retain_mut(|s| {
            if s.wait > 0. {
                s.wait -= DT;
                return true;
            }
            if s.age == 0.
                && s.kind < 6
                && releases.len() < 24
                && !releases
                    .iter()
                    .rev()
                    .take_while(|e| e.born == tick)
                    .any(|e| e.owner == s.owner && e.alt == s.alt)
            {
                releases.push(Release {
                    owner: s.owner,
                    kind: s.kind,
                    alt: s.alt,
                    p: s.path.back(0),
                    v: s.v,
                    born: tick,
                });
            }
            s.age += DT;
            s.ttl -= DT;
            if s.ttl <= 0. {
                return false;
            }
            let t = &bots[s.target];
            if t.aim_gen != s.lock_epoch {
                s.home = false
            }
            if s.kind == 2 {
                s.v[1] -= 5. * DT
            }
            if s.kind == 4 && s.age > 0.35 {
                if s.alt && s.age < 0.95 {
                    s.v = [0., 0., 0.]
                } else {
                    let o = bots[s.owner].pos();
                    let d = (o[0] - s.p[0]).hypot(o[2] - s.p[2]).max(0.1);
                    s.v = [
                        (o[0] - s.p[0]) * 14. / d,
                        (o[1] - s.p[1]) * 14. / d,
                        (o[2] - s.p[2]) * 14. / d,
                    ]
                }
            } else if s.home && t.alive() && s.age < 0.30 && s.kind != 3 {
                let v = t.pos();
                let f = norm(v[0] - s.p[0], v[2] - s.p[2]);
                let speed = s.v[0].hypot(s.v[2]);
                s.v[0] += (f.0 * speed - s.v[0]) * 0.12;
                s.v[2] += (f.1 * speed - s.v[2]) * 0.12
            }
            let old = s.p;
            for j in 0..3 {
                s.p[j] += s.v[j] * DT
            }
            if !arena::clear(map, old, s.p) || s.p[1] < 0. {
                let (mut lo, mut hi) = (old, s.p);
                for _ in 0..5 {
                    let m = techniques::forward(lo, hi, 0.5);
                    if m[1] >= 0. && arena::clear(map, old, m) {
                        lo = m
                    } else {
                        hi = m
                    }
                }
                ric.push((lo, s.v));
                if s.bounce > 0 {
                    s.bounce = 0;
                    s.p = old;
                    s.path.push(lo);
                    s.v[0] *= -1.;
                    s.v[1] = s.v[1].abs();
                    s.v[2] *= -1.;
                    return true;
                }
                finish(s, lo);
                return false;
            }
            for (j, b) in bots.iter().enumerate() {
                if b.team == bots[s.owner].team || !b.alive() {
                    continue;
                }
                let p = b.pos();
                let dx = s.p[0] - old[0];
                let dz = s.p[2] - old[2];
                let u = (((p[0] - old[0]) * dx + (p[2] - old[2]) * dz)
                    / (dx * dx + dz * dz).max(0.00001))
                .clamp(0., 1.);
                if (p[0] - old[0] - u * dx).hypot(p[2] - old[2] - u * dz) < s.width
                    && (p[1] - (old[1] + u * (s.p[1] - old[1]))).abs() < 0.5
                {
                    let point = techniques::forward(old, s.p, u);
                    finish(s, point);
                    hits.push((s.owner, j, s.damage, s.action_id, point, s.v));
                    return false;
                }
            }
            s.path.push(s.p);
            true
        });
        for (i, j, d, id, p, v) in hits {
            self.hit_at(i, j, d, id, p, v);
        }
        for (p, v) in ric {
            self.impact(p, 2, ImpactKind::Chip, v, None)
        }
    }
    fn hit(&mut self, i: usize, j: usize, d: f32, id: u32) -> bool {
        let p = self.bots[j].pos();
        let from = self.bots[i].pos();
        self.hit_at(i, j, d, id, p, std::array::from_fn(|n| p[n] - from[n]))
    }
    fn hit_at(
        &mut self,
        i: usize,
        j: usize,
        mut d: f32,
        id: u32,
        p: [f32; 3],
        dir: [f32; 3],
    ) -> bool {
        if !self.bots[j].alive() || self.bots[j].protect > 0. || self.bots[j].act == Action::Down {
            return false;
        }
        let attacker = self.bots[i].pos();
        let b = &mut self.bots[j];
        let front = wrap((attacker[0] - b.x).atan2(attacker[2] - b.z) - b.yaw).abs() < 1.40;
        let owner = b.shielding;
        if b.shield > 0. {
            let s = b.shield.min(d);
            b.shield -= s;
            d -= s;
            if let Some(k) = owner.filter(|k| *k != j) {
                if self.bots[k].support_events.insert(id) {
                    self.bots[k].supports = self.bots[k].supports.saturating_add(1)
                }
            }
        }
        let b = &mut self.bots[j];
        let guarded = front && b.guard && b.fuel >= 6.;
        if guarded {
            b.fuel -= 6.;
            d *= 0.12
        }
        if d <= 0. {
            let team = b.team;
            self.impact(p, team, ImpactKind::Block, dir, Some((i, j)));
            return false;
        }
        let dmg = (d
            * (1. - b.d.p(0).n("armor") / 100.)
            * [1., 0.8, 0.65, 0.50][b.combo.min(3) as usize])
            .round()
            .max(1.) as i32;
        let paid = b.hp.min(dmg);
        b.hp -= paid;
        b.flash = 0.12;
        b.chain = 0.55;
        b.combo += 1;
        b.stagger = 0.045;
        b.meter = (b.meter + paid as f32 * 0.14).min(100.);
        if b.combo >= 4 {
            b.act = Action::Down;
            b.hold = 0.58;
            b.combo = 0
        }
        let effect = paid as f32 / b.max as f32 * b.d.cost() as f32;
        let ko = b.hp == 0;
        let rescue = b.windup.filter(|(victim, _)| *victim != i);
        self.impact(
            p,
            self.bots[if guarded && !ko { j } else { i }].team,
            if ko {
                ImpactKind::Break
            } else if guarded {
                ImpactKind::Block
            } else {
                ImpactKind::Hit
            },
            dir,
            Some((i, j)),
        );
        self.cue = if ko { 4 } else { 2 };
        let a = &mut self.bots[i];
        a.contribution += effect;
        a.meter = (a.meter + paid as f32 * 0.09).min(100.);
        if let Some((_, attack)) = rescue {
            if a.support_events.insert(attack) {
                a.supports = a.supports.saturating_add(1);
            }
            self.bots[j].windup = None;
            self.bots[j].act = Action::Idle;
            self.bots[j].hold = 0.
        }
        if ko {
            self.bots[i].kills += 1
        }
        true
    }
    pub fn settle(&mut self) {
        for team in 0..2 {
            let ids: Vec<usize> = (0..self.bots.len())
                .filter(|&i| {
                    let b = &self.bots[i];
                    b.team == team && b.hp <= 0 && b.dead == 0.
                })
                .collect();
            if ids.is_empty() {
                continue;
            }
            let cost: i32 = ids.iter().map(|&i| self.bots[i].d.cost()).sum();
            let take = cost.min(self.bank[team]);
            self.bank[team] -= take;
            let mut left = take;
            for &i in &ids {
                let b = &mut self.bots[i];
                let q = take * b.d.cost() / cost;
                b.spent += q;
                left -= q;
                b.deaths += 1;
                b.dead = 2.;
                b.respawn_hp = restore(b.max, self.bank[team], b.d.cost())
            }
            for &i in ids.iter().take(left as usize) {
                self.bots[i].spent += 1
            }
        }
        self.outcome = match self.bank {
            [0, 0] => Some(Outcome::Draw),
            [0, _] => Some(Outcome::Winner(1)),
            [_, 0] => Some(Outcome::Winner(0)),
            _ => self.outcome,
        };
    }
}

#[cfg(test)]
mod contact_tests {
    use super::*;
    use crate::parts::DB;
    fn duel() -> Battle {
        let mut b = Battle::new(0, vec![DB.presets[0].clone(); 4], 7);
        for (i, a) in b.bots.iter_mut().enumerate() {
            a.x = 0.;
            a.z = if i < 2 { 0. } else { 1.3 };
            a.y = 0.;
            a.target = if i < 2 { 2 } else { 1 };
        }
        b
    }
    #[test]
    fn shield_and_interrupt_credit_one_attack_only() {
        let mut b = duel();
        b.bots[0].shield = 135.;
        b.bots[0].shield_t = 3.;
        b.bots[0].shielding = Some(1);
        let full = b.bots[0].hp;
        assert!(!b.hit(2, 0, 30., 30));
        assert!(!b.hit(2, 0, 30., 30));
        assert_eq!(b.bots[1].supports, 1);
        assert_eq!(b.bots[0].hp, full);
        b.strike(2);
        assert!(b.bots[2].windup.is_some());
        let hp = b.bots[1].hp;
        assert!(b.hit(0, 2, 5., 31));
        assert!(b.bots[2].windup.is_none());
        assert_eq!(b.bots[0].supports, 1);
        assert_eq!(b.bots[1].hp, hp);
    }
    #[test]
    fn guard_has_a_facing_and_downed_targets_ignore_damage() {
        let mut b = duel();
        b.bots[0].guard = true;
        let hp = b.bots[0].hp;
        b.bots[0].yaw = 0.;
        b.hit(2, 0, 70., 1);
        assert_eq!(b.fx.last().unwrap().kind, ImpactKind::Block);
        let front = hp - b.bots[0].hp;
        let hp = b.bots[0].hp;
        b.bots[0].yaw = std::f32::consts::PI;
        b.bots[0].combo = 0;
        b.hit(2, 0, 70., 2);
        assert_eq!(b.fx.last().unwrap().kind, ImpactKind::Hit);
        assert!(hp - b.bots[0].hp > front * 5);
        b.bots[0].act = Action::Down;
        let old = b.bots[2].contribution;
        assert!(!b.hit(2, 0, 400., 3));
        assert_eq!(old, b.bots[2].contribution);
    }
    #[test]
    fn old_projectiles_lose_guidance_after_step_but_remain_collidable() {
        let mut b = duel();
        b.bots[0].z = -5.;
        b.fire(0, false);
        assert!(b.shots[0].home);
        b.bots[2].aim_gen += 1;
        b.projectiles();
        assert!(!b.shots[0].home);
        b.bots[2].act = Action::Step;
        let hp = b.bots[2].hp;
        assert!(b.hit(0, 2, 12., 2));
        assert!(b.bots[2].hp < hp);
    }
    #[test]
    fn every_arm_exposes_two_distinct_actions_and_finite_projectiles() {
        for k in 0..6 {
            let mut b = duel();
            b.bots[0].d.parts[3] = k;
            b.fire(0, false);
            assert!(b.shots.iter().all(|x| !x.alt && x.ttl > 0.));
            let main = b.shots.iter().map(|s| s.damage).sum::<f32>();
            b.shots.clear();
            b.fire(0, true);
            assert!(b.shots.iter().all(|s| s.alt && s.width > 0.));
            assert!((main - b.bots[0].d.p(3).n("damage")).abs() < 0.01);
            assert_ne!(b.bots[0].cd[0], b.bots[0].cd[1]);
        }
    }
    #[test]
    fn rebounding_disc_marks_wall_and_keeps_both_legs_of_flight() {
        let mut b = duel();
        b.bots[0].x = -5.;
        b.bots[0].z = -3.;
        b.bots[0].yaw = 0.;
        b.bots[0].d.parts[3] = 2;
        b.fire(0, true);
        b.shots[0].home = false;
        b.shots[0].v = [0., 0., 19.];
        for _ in 0..7 {
            b.tick += 1;
            b.projectiles();
        }
        let s = &b.shots[0];
        let edge = b.fx.iter().find(|e| e.kind == ImpactKind::Chip).unwrap();
        assert!(edge.p[2] >= -1.32 && edge.p[2] <= -1.30);
        assert!(s.v[2] < 0. && s.path.back(0)[2] < s.path.back(1)[2]);
        assert!((1..s.path.len).any(|n| s.path.back(n)[2] < s.path.back(n - 1)[2]));
        assert_eq!(b.releases.len(), 1);
    }
    #[test]
    fn charged_emitter_flashes_only_at_release() {
        let mut b = duel();
        b.bots[0].z = -6.;
        b.bots[0].d.parts[3] = 0;
        b.fire(0, true);
        for _ in 0..17 {
            b.tick += 1;
            b.projectiles();
        }
        assert!(b.releases.is_empty() && b.shots[0].path.len == 1);
        for _ in 0..6 {
            b.tick += 1;
            b.projectiles();
        }
        let e = &b.releases[0];
        assert!(e.born >= 20 && e.alt && e.kind == 0);
        assert_eq!(e.p, emitter(&b.bots[0], 0));
    }
}
