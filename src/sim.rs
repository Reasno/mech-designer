use crate::{
    arena,
    parts::{BurstKind, Design, Rng},
};
mod techniques;
mod recovery;
pub use recovery::Recovery;
mod equipment;
mod tactics;
mod seawall;
mod supply;
#[cfg(test)]
mod equipment_trials;
pub use seawall::{SHIELD_CONTACT, SHIELD_RECOVERY};
pub use tactics::{WALL_HALF_WIDTH, WALL_HEIGHT, WALL_TICKS};
pub use techniques::{Cast, Impact, ImpactKind};
pub use supply::{Supply, SupplyKind, SupplyPickup, SUPPLY_INTERVAL, SUPPLY_FEEDBACK_TICKS};
pub use crate::parts::BurstKind as AwakenType;

/// 觉醒通用层：伤害、受击减免与动作恢复。
const BURST_DAMAGE: f32 = 1.40;
const BURST_REDUCTION: f32 = 0.77;
const BURST_RAGING_REDUCTION: f32 = 0.58;
const BURST_RECOVERY_RATE: f32 = 1.60;
const BURST_MOBILITY_SCALE: f32 = 1.40;
const BURST_FUEL_SCALE: f32 = 0.55;
const BURST_SHOOT_RATE: f32 = 1.80;
const OVERDRIVE_SHOOT_RATE: f32 = 4.;
pub const BURST_DURATION: f32 = 8.;
const PULSE_ROOT: f32 = 1.55;
const BREACH_TIME: f32 = 3.6;
const BREACH_DAMAGE: f32 = 1.50;
pub const DT: f32 = 1. / 60.;
pub const MAX_TICKS: u32 = 10800;
/// Firepower changes with the launcher's height relative to the target at contact.
pub fn height_firepower(advantage: f32) -> f32 {
    let height = ((advantage.abs() - 0.35) / 1.65).clamp(0., 1.);
    1. + 0.25 * height * advantage.signum()
}
pub const LAST_STANDING_OVERTIME: u32 = 180 * 60;
const OVERTIME_DRAIN: i32 = 6;
const OPPONENT_AIM_TICKS: u32 = 18;
const OPPONENT_TEAM_GAP_TICKS: u32 = 36;
const GUARD_RECHARGE_DELAY: f32 = 0.32;
const GUARD_BREAK_TIME: f32 = 0.42;
const STEP_TIME: f32 = 0.16;
pub const TAKEOFF_TIME: f32 = 0.18;
const DEFENSE_TAIL: f32 = 0.40;
const COUNTER_WINDOW: f32 = 0.85;
const COUNTER_DAMAGE: f32 = 1.30;
/// Tapping guard just before impact opens a short parry window. Holding guard
/// keeps the ordinary chip-damage block; the edge is what makes parry skillful.
const PARRY_WINDOW: f32 = 0.20;
/// A ready shield counter auto-shoves only when the locked foe is this close
/// and visible; the committed bash still closes the gap during its wind-up.
const SHIELD_AUTO_RANGE: f32 = 2.15;

struct CombatStyle {
    step_cost: f32,
    dash_cost: f32,
    shoot_move: f32,
    guard_drain: f32,
    guard_move: f32,
    guard_load: f32,
    guard_chip: f32,
    melee_pressure: f32,
}
impl CombatStyle {
    fn for_core(kind: BurstKind) -> Self {
        match kind {
            BurstKind::Mobility => Self {
                step_cost: 15.,
                dash_cost: 19.,
                shoot_move: 0.74,
                guard_move: 0.35,
                guard_drain: 48.,
                guard_load: 1.12,
                guard_chip: 0.08,
                melee_pressure: 1.,
            },
            BurstKind::Shooting => Self {
                step_cost: 18.,
                dash_cost: 22.,
                shoot_move: 1.,
                guard_move: 0.35,
                guard_drain: 38.,
                guard_load: 1.,
                guard_chip: 0.05,
                melee_pressure: 1.,
            },
            BurstKind::Raging => Self {
                step_cost: 22.,
                dash_cost: 25.,
                shoot_move: 0.85,
                guard_move: 0.58,
                guard_drain: 30.,
                guard_load: 0.80,
                // Heavy cores take no chip damage while the guard holds.
                guard_chip: 0.,
                melee_pressure: 1.30,
            },
        }
    }
}
#[derive(Copy, Clone, Default, Debug)]
pub struct Cmd {
    pub x: f32,
    pub z: f32,
    pub shoot: bool,
    pub sub: bool,
    pub melee: bool,
    pub skill: bool,
    pub skill_held: bool,
    pub jump: bool,
    pub rise: bool,
    pub dash: bool,
    pub leap: bool,
    pub dive: bool,
    pub step: bool,
    pub step_held: bool,
    pub guard: bool,
    pub lock: bool,
    pub burst: bool,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action {
    Idle,
    ShieldBash,
    Main,
    Sub,
    Melee,
    Skill,
    SkillRecover,
    Step,
    Dash,
    Leap,
    Takeoff,
    Land,
    Stagger,
    GuardBreak,
    Down,
}
impl Action {
    fn committed(self) -> bool {
        matches!(self, Self::Takeoff | Self::Leap | Self::Land | Self::Sub | Self::Skill | Self::SkillRecover)
    }

    fn opponent_pause(self, duo: bool) -> Option<u32> {
        let ticks = match self {
            Self::Main => 70,
            Self::Sub => 86,
            Self::Melee | Self::ShieldBash => 92,
            Self::Skill => 114,
            _ => return None,
        };
        Some(ticks + if duo { 0 } else { 30 })
    }
}
#[derive(Clone, Copy)]
pub struct HitReaction {
    pub duration: f32,
    pub strength: f32,
    pub direction: [f32; 2],
}
pub const MELEE: [MeleeBeat; 4] = [
    MeleeBeat { hit: 5, link: 10, end: 15, reach: 1.65, damage: 45., drive: 1.1, knockback: 1.1, finisher:false },
    MeleeBeat { hit: 5, link: 10, end: 16, reach: 1.8, damage: 55., drive: 1.6, knockback: 1.6, finisher:false },
    MeleeBeat { hit: 8, link: 0, end: 21, reach: 2.05, damage: 85., drive: 3.5, knockback: 0., finisher:true },
    MeleeBeat { hit: 4, link: 9, end: 14, reach: 1.9, damage: 70., drive: 3., knockback: 1.0, finisher:false },
];
const SHOULDER_BEAT: u8 = 3;
const SHOULDER_CHARGE: MeleeBeat = MeleeBeat {
    hit: 0, link: 0, end: 0, reach: 0.72, damage: 95., drive: 3., knockback: 0., finisher: true,
};
pub const HOOK_SHOT: u8 = 7;
const HOOK_MAIN: u8 = 8;
const HOOK_SPEED: f32 = 26.;
pub struct MeleeBeat {
    pub hit: u32,
    link: u32,
    pub end: u32,
    pub reach: f32,
    damage: f32,
    drive: f32,
    knockback: f32,
    finisher: bool,
}
#[derive(Clone)]
pub struct Bot {
    equipment: equipment::Equipment,
    pub d: Design,
    pub team: usize,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub old: [f32; 3],
    pub yaw: f32,
    pub target: usize,
    pub hp: i32,
    /// Local-space location of the first exposed-metal patch on this life.
    pub scar: [f32;3],
    pub max: i32,
    pub fuel: f32,
    pub vy: f32,
    pub vx: f32,
    pub vz: f32,
    pub cd: [f32; 4],
    pub act: Action,
    pub hold: f32,
    land_span: f32,
    landing_overlap: f32,
    takeoff_leap: bool,
    pub dead: f32,
    pub respawn_hp: i32,
    pub protect: f32,
    pub recovery: Option<Recovery>,
    skill_held: bool,
    pub guard: bool,
    guard_recharge: f32,
    guard_needs_release: bool,
    pub counter: f32,
    pub hot: bool,
    pub flash: f32,
    pub shield: f32,
    pub shield_t: f32,
    pub rally: f32,
    pub breach: f32,
    breach_source: Option<(usize, u32)>,
    pub slow: f32,
    pub slow_factor: f32,
    pub slow_total: f32,
    pub root: f32,
    pub root_total: f32,
    pub overdrive: f32,
    pub shielding: Option<usize>,
    pub meter: f32,
    pub burst: f32,
    pub burst_origin: [f32; 3],
    pub supply_pickup: Option<SupplyPickup>,
    pub combo: u8,
    pub chain: f32,
    pub confirmed: bool,
    pub melee_step: u8,
    pub melee_born: u32,
    melee_target: usize,
    melee_buffered: bool,
    melee_held: bool,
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
    pub reaction: Option<HitReaction>,
    pub brain: Cmd,
    opponent_ready_at: u32,
    opponent_aim: Option<(usize, u32)>,
}
impl Bot {
    pub fn can_cast(&self) -> bool {
        self.alive()
            && !self.guard
            && self.cd[3] <= 0.
            && (self.act == Action::Idle || (self.act == Action::Main && self.burst > 0.))
    }
    fn new(d: Design, t: usize, x: f32, z: f32, target: usize) -> Self {
        let max = d.p(0).n("hp") as i32;
        let fuel = d.p(2).n("tank");
        Self {
            equipment: Default::default(),
            d,
            team: t,
            x,
            y: 0.,
            z,
            old: [x, 0., z],
            yaw: if t == 0 { 0. } else { std::f32::consts::PI },
            target,
            hp: max,
            scar: [0.,0.70,0.12],
            max,
            fuel,
            vy: 0.,
            vx: 0.,
            vz: 0.,
            cd: [0.; 4],
            act: Action::Idle,
            hold: 0.,
            land_span: 0.,
            landing_overlap: 0.,
            takeoff_leap: false,
            dead: 0.,
            respawn_hp: max,
            protect: 0.,
            guard: false,
            guard_recharge: 0.,
            guard_needs_release: false,
            counter: 0.,
            hot: false,
            flash: 0.,
            shield: 0.,
            shield_t: 0.,
            rally: 0.,
            breach: 0.,
            breach_source: None,
            recovery: None,
            skill_held: false,
            slow: 0.,
            slow_factor: 1.,
            slow_total: 0.,
            root: 0.,
            root_total: 0.,
            overdrive: 0.,
            shielding: None,
            meter: 0.,
            burst: 0.,
            burst_origin: [x, 0., z],
            supply_pickup: None,
            combo: 0,
            chain: 0.,
            confirmed: false,
            melee_step: 0,
            melee_born: 0,
            melee_target: target,
            melee_buffered: false,
            melee_held: false,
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
            reaction: None,
            brain: Cmd::default(),
            opponent_ready_at: 0,
            opponent_aim: None,
        }
    }
    pub fn pos(&self) -> [f32; 3] {
        [self.x, self.y + 0.62, self.z]
    }
    pub fn alive(&self) -> bool {
        self.hp > 0
    }
    pub fn burst_kind(&self) -> BurstKind {
        self.d.burst_kind()
    }
    pub fn shot_recovery(&self, alt: bool) -> f32 {
        if alt && self.d.parts[3] == 6 {
            return 0.26;
        }
        match (self.burst_kind(), alt) {
            (BurstKind::Shooting, false) => 0.11,
            (BurstKind::Shooting, true) => 0.42,
            (_, false) => 0.14,
            (_, true) => 0.52,
        }
    }
    fn shot_delay(&self, alt: bool, round: usize) -> f32 {
        match (self.d.parts[3], alt) {
            (0, true) => 0.32,
            (3, _) => self.d.p(3).n("windup") + round as f32 * 0.065,
            (1, false) => round as f32 * 0.065,
            (1, true) => round as f32 * 0.12,
            (5, true) => round as f32 * 0.26,
            (6, true) => 0.28,
            _ => 0.,
        }
    }
    pub fn sub_windup(&self) -> f32 {
        let last = match self.d.parts[3] { 1 | 5 => 1, 3 => 2, _ => 0 };
        self.shot_delay(true, last)
    }
    pub fn skill_recovery(&self) -> f32 {
        [0.66, 0.56, 0.72, 0.82, 0.54, 0.58][self.d.parts[4] as usize]
    }
    fn start_skill_recovery(&mut self) {
        self.act = Action::SkillRecover;
        self.hold = self.skill_recovery();
    }
    pub fn landing_duration(&self) -> f32 {
        self.land_span
    }
    fn touch_down(&mut self) {
        let landing = self.d.p(1).n("landing") + 0.14;
        self.land_span = if std::mem::take(&mut self.equipment.fast_landing) {
            landing * 0.45
        } else {
            landing + ((-self.vy - 2.) * 0.04).clamp(0., 0.24)
        } + if self.hot { 0.38 } else { 0. };
        self.equipment.diving = false;
        self.vx = 0.;
        self.vz = 0.;
        self.takeoff_leap = false;
        if matches!(self.act, Action::Sub | Action::Skill | Action::SkillRecover) {
            self.landing_overlap = self.land_span;
        } else {
            self.act = Action::Land;
            self.hold = self.land_span;
        }
    }
    fn take_off(&mut self) {
        self.equipment.fast_landing = false;
        self.act = Action::Takeoff;
        self.hold = TAKEOFF_TIME;
    }
    pub fn recovery_can_cancel(&self) -> bool {
        let span = match self.act {
            Action::Takeoff => TAKEOFF_TIME,
            Action::Land => self.land_span,
            Action::Sub => self.shot_recovery(true),
            Action::SkillRecover => self.skill_recovery(),
            _ => return false,
        };
        !self.hot && self.hold <= span * DEFENSE_TAIL
            && self.landing_overlap <= self.land_span * DEFENSE_TAIL
    }
    /// HUD label for committed movement staggers only. Weapon recovery tails
    /// (sub-weapon and burst) are intentionally not surfaced: the recovery
    /// itself still runs and gates actions via `recovery_can_cancel`.
    pub fn recovery_label(&self) -> Option<&'static str> {
        match self.act {
            Action::Takeoff => Some("起飞硬直"),
            Action::Land => Some("落地硬直"),
            _ => None,
        }
    }
    fn style(&self) -> CombatStyle {
        CombatStyle::for_core(self.burst_kind())
    }
    fn break_guard(&mut self, direction: [f32; 2], speed: f32) {
        self.guard = false;
        self.guard_needs_release = true;
        self.guard_recharge = GUARD_RECHARGE_DELAY;
        self.fuel = 0.;
        self.hot = true;
        self.recoil(HitReaction { duration: GUARD_BREAK_TIME, strength: 1., direction }, true, speed);
        self.act = Action::GuardBreak;
    }
    /// 能量护盾和倒地保护阻止控制；主干和动力决定持续时间。
    pub fn apply_slow(&mut self, duration: f32, factor: f32) {
        if self.shield > 0. || self.protect > 0. || self.act == Action::Down || duration <= 0. {
            return;
        }
        let duration = duration * self.d.control_duration_scale();
        if self.slow <= 0. || factor < self.slow_factor {
            self.slow_factor = factor;
        }
        if duration > self.slow {
            self.slow_total = duration;
        }
        self.slow = self.slow.max(duration);
    }
    pub fn apply_root(&mut self, duration: f32) {
        if self.shield > 0. || self.protect > 0. || self.act == Action::Down || duration <= 0. {
            return;
        }
        let duration = duration * self.d.control_duration_scale();
        if duration > self.root {
            self.root_total = duration;
        }
        self.root = self.root.max(duration);
    }
    pub fn control_scale(&self) -> f32 {
        if self.root > 0. {
            0.
        } else if self.slow > 0. {
            self.slow_factor
        } else {
            1.
        }
    }
    /// 霸体觉醒：攻击动作中不吃僵直、不打断蓄力。
    fn burst_super_armor(&self) -> bool {
        self.burst > 0.
            && self.burst_kind() == BurstKind::Raging
            && matches!(
                self.act,
                Action::Main | Action::Sub | Action::Melee | Action::Skill
            )
    }
    fn recover_action(&mut self) {
        // Speed up recovery without advancing a scheduled shot or cast beat.
        let rate = if self.burst > 0.
            && matches!(
                self.act,
                Action::Main | Action::Sub | Action::SkillRecover | Action::Land
            ) && (self.act != Action::Sub || self.hold <= self.shot_recovery(true)) {
            BURST_RECOVERY_RATE
        } else {
            1.
        };
        self.landing_overlap = (self.landing_overlap - DT * if self.burst > 0. { BURST_RECOVERY_RATE } else { 1. }).max(0.);
        self.hold = (self.hold - DT * rate).max(0.);
        if self.hold == 0. {
            self.equipment.diving = false;
            self.act = if self.landing_overlap > 0. { Action::Land } else { Action::Idle };
            self.hold = std::mem::take(&mut self.landing_overlap);
            self.reaction = None;
        }
    }
    fn recoil(&mut self, hit: HitReaction, translate: bool, speed: f32) {
        if self.reaction.is_some() && self.hold > hit.duration {
            return;
        }
        self.hold = hit.duration;
        self.reaction = Some(hit);
        if translate {
            self.act = Action::Stagger;
            self.landing_overlap = 0.;
            self.takeoff_leap = false;
            self.guard = false;
            self.counter = 0.;
            self.confirmed = false;
            [self.vx, self.vz] = hit.direction.map(|v| v * speed);
            self.vy = self.vy.min(0.);
        }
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
    launch_y: f32,
    pub ttl: f32,
    pub wait: f32,
    pub age: f32,
    pub bounce: u8,
    pub cluster_carrier: bool,
    target_hits: u8,
    pub kind: u8,
    pub alt: bool,
    pub home: bool,
    /// Movement control applied on a clean hit.
    pub slow: f32,
    pub slow_time: f32,
}

pub const CUTTER_HOLD_TIME: f32 = 0.35;
pub const CUTTER_RETURN_TIME: f32 = 0.95;
const CUTTER_RETURN_SPEED: f32 = 20.;
const CUTTER_RETURN_SHARE: f32 = 0.65;
const DISC_TURN_RATE: f32 = 2.4;

impl Shot {
    fn steer_disc(&mut self, target: &Bot, map: usize) {
        // The disc steers along the floor; elevation remains ballistic.
        if matches!(target.act, Action::Dash | Action::Takeoff | Action::Leap)
            || target.y > arena::floor(map, target.x, target.z, target.y) + 0.25
        {
            return;
        }
        let heading = self.v[0].atan2(self.v[2]);
        let desired = (target.x - self.p[0]).atan2(target.z - self.p[2]);
        let error = (desired - heading).sin().atan2((desired - heading).cos());
        let speed = self.v[0].hypot(self.v[2]);
        let (x, z) = (heading + error.clamp(-DISC_TURN_RATE * DT, DISC_TURN_RATE * DT)).sin_cos();
        self.v[0] = x * speed;
        self.v[2] = z * speed;
    }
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
    /// The closest point must lie inside a newly traversed segment. Lingering
    /// or receding projectiles must not retrigger the passing sound.
    pub fn passed_near(&self, ear: [f32; 3], recent: usize) -> bool {
        (1..=recent.min(self.len-1)).any(|i| {
            let a = self.back(i);
            let b = self.back(i-1);
            let d = [b[0]-a[0],b[1]-a[1],b[2]-a[2]];
            let len2 = d.iter().map(|x| x*x).sum::<f32>();
            if len2 < 1e-6 { return false; }
            let t = (0..3).map(|j| (ear[j]-a[j])*d[j]).sum::<f32>() / len2;
            (0.0..1.0).contains(&t) &&
                (0..3).map(|j| (a[j]+t*d[j]-ear[j]).powi(2)).sum::<f32>() < 2.4*2.4
        })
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
impl Release {
    pub fn weapon(&self) -> u8 {
        match self.kind {
            HOOK_SHOT | HOOK_MAIN => 6,
            kind => kind,
        }
    }
}
pub fn emitter(b: &Bot, kind: u8) -> [f32; 3] {
    let (x, h, z) = match kind {
        2 => (-0.32, 0.58, 0.13),
        3 => (-0.363, 0.566, 0.445),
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
    pub cover: arena::Cover,
    pub drill: bool,
    pub shield_drill: bool,
    /// 教学/训练：敌方机体静止、不受伤，战斗不结算、不限时。
    pub training: bool,
    /// 旁观：所有机体（含 0 号槽）都由 AI 驱动，玩家只控制镜头。
    pub spectate: bool,
    pub last_standing: bool,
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
    pub supplies: Vec<Supply>,
    supply_rng: Rng,
    pending_parry: Vec<(usize, [f32; 2])>,
    opponent_team_ready_at: u32,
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
    pub fn is_training(&self) -> bool {
        self.training
    }

    pub fn technique_preview(design: Design) -> Self {
        let kind = design.parts[4];
        let mut battle = Self::with_bots(
            0,
            vec![
                Bot::new(design, 0, 0., -1.2, 1),
                Bot::new(
                    Design::target(),
                    usize::from(kind != 4),
                    0.,
                    1.,
                    0,
                ),
            ],
            73,
        );
        battle.drill = true;
        if kind == 5 {
            battle.bots[0].fuel = 20.;
        }
        battle
    }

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
        Self::with_bots(map, bots, seed)
    }
    pub fn last_standing(map: usize, roster: [Design; 4], seed: u64) -> Self {
        let starts = [(-7.5, -8.4), (7.5, -8.4), (7.5, 8.4), (-7.5, 8.4)];
        let bots = roster.into_iter().enumerate().map(|(i, design)| {
            let (x, z) = starts[i];
            let target = (i + 1) % starts.len();
            let (tx, tz) = starts[target];
            let mut bot = Bot::new(design, i, x, z, target);
            bot.yaw = (tx - x).atan2(tz - z);
            bot
        }).collect();
        let mut battle = Self::with_bots(map, bots, seed);
        battle.last_standing = true;
        battle.bank = [0; 2];
        battle
    }

    pub fn watching(&self) -> bool {
        self.spectate || (self.last_standing && !self.bots[0].alive())
    }

    pub fn last_standing_rank(&self) -> Option<char> {
        let outcome = self.outcome?;
        if !self.last_standing || self.spectate {
            return None;
        }
        let won = outcome == Outcome::Winner(0);
        let kills = self.bots[0].kills;
        Some(if won && kills > 0 {
            'S'
        } else if won || kills >= 2 {
            'A'
        } else if kills == 1 {
            'B'
        } else {
            'C'
        })
    }

    pub(crate) fn training(map: usize, roster: [Design; 3], seed: u64) -> Self {
        let [player, first, second] = roster;
        let mut battle = Self::with_bots(
            map,
            vec![
                Bot::new(player, 0, 0., -2., 1),
                Bot::new(first, 1, 0., 3.4, 0),
                Bot::new(second, 1, 2.6, 4.8, 0),
            ],
            seed,
        );
        battle.training = true;
        battle
    }
    fn with_bots(map: usize, bots: Vec<Bot>, seed: u64) -> Self {
        Self {
            map,
            cover: arena::Cover::default(),
            drill: false,
            shield_drill: false,
            training: false,
            spectate: false,
            last_standing: false,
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
            supplies: Vec::new(),
            supply_rng: Rng(seed.wrapping_mul(0x9e3779b97f4a7c15) ^ 0xc09ade7ba7df29ec),
            pending_parry: Vec::new(),
            opponent_team_ready_at: 0,
        }
    }
    fn enemies(&self, i: usize) -> Vec<usize> {
        (0..self.bots.len())
            .filter(|&j| self.bots[j].team != self.bots[i].team && self.bots[j].alive())
            .collect()
    }
    fn ai(&mut self, i: usize) -> Cmd {
        let target_idx = self.bots[i].target;
        if !self.bots[target_idx].alive() {
            return Cmd::default();
        }
        let phase = (self
            .rng
            .0
            .wrapping_mul(0x9e3779b97f4a7c15)
            .rotate_right((i as u32 + 1) * 11)
            % 211) as u32;
        let clock = self.tick + i as u32 * 41 + phase;
        let (x, z) = {
            let target = self.bots[target_idx].pos();
            let (tx, tz) = (target[0], target[2]);
            let ally = self
                .bots
                .iter()
                .enumerate()
                .find(|(j, a)| *j != i && a.team == self.bots[i].team && a.alive() && a.hp < a.max / 2)
                .map(|(_, a)| (a.x, a.z));
            let map = self.cover.layout(self.map);
            let bot_count = self.bots.len();
            let b = &mut self.bots[i];
            let (bx, bz, by) = (b.x, b.z, b.y);
            let d = (tx - bx).hypot(tz - bz);
            let toward = norm(tx - bx, tz - bz);
            let sight = arena::clear(map, b.pos(), target);
            let wr = b.d.p(3).n("range");
            let archetype_band = match b.burst_kind() {
                BurstKind::Mobility => (wr * 0.40, wr * 0.90),
                BurstKind::Shooting => (wr * 0.55, wr * 0.96),
                BurstKind::Raging => (0., wr * 0.50),
            };
            // Weapon-specific engagement bands express each weapon's identity.
            let arm = b.d.parts[3];
            let (lo, hi) = match arm {
                0 => (7.0, 13.0),
                1 => (5.5, 10.5),
                2 => (5.5, 10.5),
                3 => (9.0, 16.0),
                4 => (2.2, 5.2),
                5 => (5.0, 8.0),
                6 => (3.5, 7.3),
                _ => archetype_band,
            };
            let tank = b.d.p(2).n("tank");
            let low_fuel = b.fuel < tank * if b.d.parts[2] == 1 { 0.30 } else { 0.22 }
                && !b.hot;
            let raging = b.burst_kind() == BurstKind::Raging;
            let archetype = b.burst_kind();
            let base = b.d.parts[1];

            let e = &mut b.equipment;
            if e.ai_side == 0. {
                e.ai_side = if i % 2 == 0 { 1. } else { -1. };
            }
            // Stuck detection per tick. The threshold sits below the slowest
            // chassis speed (3.4 u/s -> 0.057/tick) so tracked bases are not
            // falsely marked stuck while still moving.
            let moved = (bx - e.ai_prev[0]).hypot(bz - e.ai_prev[1]);
            let wants_move = b.act == Action::Idle && !b.guard && b.root <= 0.;
            if wants_move && moved < 0.045 && e.ai_mode != 4 {
                e.ai_stuck = e.ai_stuck.saturating_add(1);
            } else {
                e.ai_stuck = e.ai_stuck.saturating_sub(1);
            }
            let stuck = e.ai_stuck >= 2;
            let want_mode: u8 = if low_fuel {
                4
            } else if !sight || stuck {
                3
            } else if d > hi {
                0
            } else if d < lo && !raging {
                2
            } else {
                1
            };
            // Commit to a mode so the AI does not oscillate every frame.
            if self.tick >= e.ai_until || (e.ai_mode == 4) != (want_mode == 4) {
                e.ai_mode = want_mode;
                e.ai_until = self.tick
                    + match want_mode {
                        0 => 36,
                        1 => 72,
                        2 => 24,
                        3 => 42,
                        _ => 48,
                    };
            }
            let mut mode = if !sight { 3 } else { e.ai_mode };
            if sight { e.ai_waypoint = None; }
            if stuck && mode != 3 {
                e.ai_side *= -1.;
                mode = 3;
                e.ai_until = self.tick + 42;
                e.ai_stuck = 0;
            }
            // Break long circling loops: if strafing for 4 s without closing,
            // force a direct engagement.
            if mode == 1 {
                if e.ai_anchor_tick == 0 {
                    e.ai_anchor = [bx, bz];
                    e.ai_anchor_dist = d;
                    e.ai_anchor_tick = self.tick;
                } else if self.tick - e.ai_anchor_tick >= 240 {
                    if (d - e.ai_anchor_dist).abs() < 1.2 {
                        e.ai_side *= -1.;
                        mode = 0;
                        e.ai_until = self.tick + 48;
                    }
                    e.ai_anchor = [bx, bz];
                    e.ai_anchor_dist = d;
                    e.ai_anchor_tick = self.tick;
                }
            } else {
                e.ai_anchor_tick = 0;
            }

            // Periodically reverse orbit direction so the AI does not loop
            // around the target forever in one predictable arc.
            if mode == 1 {
                if e.ai_side_tick == 0 {
                    e.ai_side_tick = self.tick + 96 + (phase % 48);
                } else if self.tick >= e.ai_side_tick {
                    e.ai_side *= -1.;
                    e.ai_side_tick = self.tick + 96 + (phase % 48);
                }
            } else {
                e.ai_side_tick = 0;
            }
            let side = e.ai_side;
            let tangent = (-toward.1 * side, toward.0 * side);
            // Incoming fire biases movement sideways to dodge instead of
            // running straight through the shot line.
            let incoming = self.shots.iter().any(|s| {
                s.target == i
                    && s.wait <= 0.
                    && (s.p[0] - bx).hypot(s.p[2] - bz) < 3.
            });
            // Lateral share scales with chassis speed and archetype: fast
            // mobility/shooting builds orbit, slow tracked bodies commit
            // straighter so they still reach their engagement band.
            let speed_ratio = (b.d.p(1).n("speed") / 6.2).clamp(0.62, 1.);
            let lateral = if incoming {
                0.55 * speed_ratio + 0.2
            } else {
                speed_ratio
                    * match archetype {
                        BurstKind::Mobility => 0.42,
                        BurstKind::Shooting => 0.32,
                        BurstKind::Raging => 0.20,
                    }
            };
            let mut world = match mode {
                0 => norm(
                    toward.0 * (1. - lateral * 0.6) + tangent.0 * lateral,
                    toward.1 * (1. - lateral * 0.6) + tangent.1 * lateral,
                ),
                2 => norm(
                    -toward.0 * 0.75 + tangent.0 * 0.5 * speed_ratio,
                    -toward.1 * 0.75 + tangent.1 * 0.5 * speed_ratio,
                ),
                1 => {
                    // Hold the weapon's engagement band: tangent orbit plus
                    // radial correction toward the preferred mid-range.
                    let mid = (lo + hi) * 0.5;
                    let radial = ((d - mid) / (hi - lo).max(0.1)).clamp(-1., 1.) * 0.55;
                    norm(
                        tangent.0 + toward.0 * radial,
                        tangent.1 + toward.1 * radial,
                    )
                }
                4 => (-toward.0 * 0.7, -toward.1 * 0.7),
                _ => {
                    let at = [bx, bz];
                    e.ai_waypoint = e.ai_waypoint.filter(|(p, id, until)| {
                        *id == target_idx && self.tick < *until
                            && (p[0]-bx).hypot(p[1]-bz) > 0.38
                            && arena::walk_clear(map, at, *p, by)
                    });
                    if e.ai_waypoint.is_none() {
                        e.ai_waypoint = arena::flank_point(map, at, by, target, side, wr)
                            .map(|p| (p, target_idx, self.tick + 84));
                    }
                    e.ai_waypoint.map_or(tangent, |(p, _, _)| norm(p[0] - bx, p[1] - bz))
                }
            };
            // Tracked bases commit to straight lines; reduce rapid circling.
            if base == 4 && mode == 1 {
                world = norm(world.0 * 0.5 + toward.0 * 0.5, world.1 * 0.5 + toward.1 * 0.5);
            }
            // 2v2: briefly support a damaged, distant ally without abandoning target.
            if bot_count == 4 && sight {
                if let Some((ax, az)) = ally {
                    let gap = (ax - bx).hypot(az - bz);
                    if gap > 9. && d > 4. {
                        let v = norm(ax + side * 0.9 - bx, az - bz);
                        world = norm(world.0 * 0.45 + v.0 * 0.55, world.1 * 0.45 + v.1 * 0.55);
                    }
                }
            }
            // Rotate away from blocked geometry; never keep pushing a wall.
            let probe = [bx + world.0 * 1.6, bz + world.1 * 1.6];
            if !(mode == 3 && e.ai_waypoint.is_some()) && !arena::walk_clear(map, [bx,bz], probe, by) {
                let mut found = None;
                for rot in [0.6, -0.6, 1.2, -1.2, side * 1.57] {
                    let (s, c) = rot.sin_cos();
                    let v = (world.0 * c - world.1 * s, world.0 * s + world.1 * c);
                    let p2 = [bx + v.0 * 1.6, bz + v.1 * 1.6];
                    if arena::walk_clear(map, [bx,bz], p2, by) {
                        found = Some(v);
                        break;
                    }
                }
                if let Some(v) = found {
                    world = v;
                }
            }
            e.ai_prev = [bx, bz];
            // Convert world direction into camera-relative stick axes.
            let (wx, wz) = world;
            (wz * toward.0 - wx * toward.1, wx * toward.0 + wz * toward.1)
        };
        let b = &self.bots[i];
        let t = &self.bots[target_idx];
        let d = dist(b, t);
        let sight = arena::clear(self.cover.layout(self.map), b.pos(), t.pos());
        let threat = self
            .shots
            .iter()
            .any(|s| s.target == i && s.wait <= 0. && (s.p[0] - b.x).hypot(s.p[2] - b.z) < 3.);
        let style = b.style();
        let step = threat && clock % 32 < 12 && !b.hot && b.fuel >= style.step_cost + 7.;
        let answer_close = b.shield_counter_ready() && sight && d < SHIELD_AUTO_RANGE;
        let guard = answer_close || !step
            && threat
            && b.counter <= 0.
            && ((b.fuel >= style.step_cost + 17. && !b.hot) || (b.guard && b.fuel > 12.));
        let guard_ally = self
            .bots
            .iter()
            .enumerate()
            .any(|(j, a)| j != i && a.team == b.team && a.alive() && a.hp < a.max / 2 && dist(b, a) < 2.3);
        let change = self.bots.len() == 4
            && clock % 132 < 6
            && (!sight || self.bots.iter().any(|a| {
                a.team == b.team && a.alive() && a.target == b.target && d > 9.
            }));
        let twin_follow = b.d.parts[2] == 4 && b.equipment.pulse > 0. && b.act == Action::Idle && d > 4.;
        let pivot_boost = b.d.parts[2] == 2 && b.act == Action::Dash && b.equipment.steer && threat;
        let mut x = x;
        let mut z = z;
        let hook_follow = b.equipment.hook_follow.is_some_and(|(target, until)| {
            target == target_idx && self.tick < until && sight && d < 5. && !threat
        });
        if hook_follow {
            x = 0.;
            z = if d > 1.35 { 1. } else { 0. };
        }
        if pivot_boost {
            x = b.equipment.ai_side;
            z = 0.;
        }
        let melee_range = if b.burst_kind() == BurstKind::Raging { 2.1 } else { 1.75 };
        let setup = matches!(b.d.parts[4],2|3) && b.d.parts[3]==0 && b.cd[3]<=0. && b.cd[1]<=0.
            && sight && d<12. && t.root<=0. && t.vx.hypot(t.vz)>1.5;
        let sprint_lane = !sight && !threat && b.act == Action::Idle
            && b.fuel > b.d.p(2).n("tank")*0.70
            && b.equipment.ai_waypoint.is_some_and(|(p, id, until)| id == target_idx
                && self.tick < until && (p[0]-b.x).hypot(p[1]-b.z) > b.d.p(2).n("dash")*0.35 + 0.7);
        let arm = b.d.p(3);
        let paced = clock % 70 < 14;
        let evading = matches!(t.act, Action::Step | Action::Dash | Action::Takeoff | Action::Leap);
        let toward = norm(t.x - b.x, t.z - b.z);
        let strafing = (t.vx * toward.1 - t.vz * toward.0).abs() > 1.8;
        let recovering = matches!(t.act, Action::Land | Action::Sub | Action::SkillRecover);
        let sub = sight && d < arm.n("range") && match b.d.parts[3] {
            0 => !evading && t.root <= 0. && (setup || paced),
            1 => b.rally <= 0. && (paced || self.bots.iter().any(|ally| {
                ally.team == b.team && ally.act == Action::Skill && dist(ally, b) < 7.
            })),
            2 => !evading && t.slow <= 0. && (strafing || paced),
            3 => t.breach <= 0. && (recovering || paced),
            4 => d <= 6.8 && !threat,
            5 => d < 10. && (recovering || paced),
            6 => (3.4..=arm.n("hook_range")).contains(&d),
            _ => false,
        };
        Cmd {
            x,
            z,
            shoot: d < b.d.p(3).n("range") && (b.d.parts[3] != 5 || d > 4.7)
                && (sight || self.cover.first_on_ray(self.map,b.pos(),t.pos()).is_some()),
            sub,
            melee: answer_close || d < melee_range || (hook_follow && d < 2.02),
            skill: !(setup && sub) && match b.d.parts[4] {
                0 => sight && (d < 4.2 || threat),
                1 => sight && d < 12.,
                2 => sight && d < 14.5,
                3 => sight && d < 11.5 && (t.vx.hypot(t.vz) < 3. || clock % 90 < 18),
                4 => guard_ally || threat || (d < 6. && b.hp < b.max * 2 / 3),
                _ => (sight && d < 9.) || b.fuel < b.d.p(2).n("tank") * 0.47,
            },
            skill_held: match b.d.parts[4] {1 => sight && b.fuel > 25., 2 => t.root > 0.35, _ => false},
            jump: (!sight && b.equipment.ai_waypoint.is_none() && clock % 100 < 6)
                || b.equipment.ai_stuck >= 2
                || (b.d.parts[1] == 3 && b.equipment.rebound > 0. && threat),
            rise: (!sight && b.equipment.ai_waypoint.is_none() && clock % 100 < 28) || (b.d.parts[2] == 5 && b.act == Action::Dash && d > 8. && !threat),
            dive: false,
            leap: false,
            dash: sprint_lane || twin_follow
                || (b.d.parts[0] == 3 && sight && !threat && d > 1.65
                    && d < 1.05 + b.d.p(2).n("dash") * if matches!(b.d.parts[2], 0 | 4) { 0.17 } else { 0.35 }
                    && z > 0.5 && clock % 70 < 12)
                || (!threat && d > if b.burst_kind() == BurstKind::Raging { 12. } else { 10. } && clock % 100 < 6),
            step: step && !answer_close,
            step_held: false,
            guard,
            lock: change,
            burst: b.meter >= 100.,
        }
    }
    pub fn advance(&mut self, player: Option<Cmd>) {
        if self.outcome.is_some() {
            return;
        }
        self.tick += 1;
        if self.has_supplies() && self.tick % SUPPLY_INTERVAL == 0 {
            self.drop_supply();
        }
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
        let mut shoulder_paths = [None; 4];
        let paced = player.is_some() && !self.spectate && !self.training && !self.drill && !self.last_standing;
        for (i, shoulder_path) in shoulder_paths.iter_mut().enumerate().take(n) {
            if self.training && i != 0 {
                dec(&mut self.bots[i].flash);
                dec(&mut self.bots[i].breach);
                self.bots[i].recover_action();
                continue;
            }
            let mut c = if i == 0 && player.is_some() && !self.spectate {
                player.unwrap()
            } else if self.shield_drill && i == 1 {
                // A visible charge, a single real projectile, then time to experiment.
                Cmd { sub: self.tick % 138 == 48, ..Cmd::default() }
            } else if self.drill || self.training {
                Cmd::default()
            } else {
                if self.tick % 6 == 1 {
                    let combat = self.ai(i);
                    self.bots[i].brain = self.supply_ai(i, combat);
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
                if !self.last_standing {
                    self.revive(i);
                }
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
            let foe_yaw = self.bots[t].yaw;
            let target_alive = self.bots[t].alive();
            let opponent = paced && self.bots[i].team != self.bots[0].team;
            let b = &mut self.bots[i];
            b.old = [b.x, b.y, b.z];
            b.skill_held = c.skill_held;
            if opponent {
                let wants_attack = c.shoot || c.sub || c.melee || c.skill;
                if !wants_attack {
                    b.opponent_aim = None;
                } else if b.opponent_aim.is_none_or(|(target, _)| target != t) {
                    b.opponent_aim = Some((t, self.tick));
                }
                let aimed = b
                    .opponent_aim
                    .is_some_and(|(_, since)| self.tick - since >= OPPONENT_AIM_TICKS);
                let ready = aimed
                    && self.tick >= b.opponent_ready_at
                    && self.tick >= self.opponent_team_ready_at;
                if !ready {
                    c.shoot = false;
                    c.sub = false;
                    c.skill = false;
                    c.burst = false;
                    // Keep the remaining beats of a confirmed combo at their authored timing.
                    c.melee &= b.act == Action::Melee;
                }
            }
            let melee_pressed = c.melee && !b.melee_held;
            b.melee_held = c.melee;
            let (tx, tz) = (pt[0] - b.x, pt[2] - b.z);
            let (fx, fz) = if tx.hypot(tz) <= 0.001 {
                b.yaw.sin_cos()
            } else {
                norm(tx, tz)
            };
            let weapon_rate = if b.overdrive > 0. {
                OVERDRIVE_SHOOT_RATE
            } else if b.burst > 0. && b.burst_kind() == BurstKind::Shooting {
                BURST_SHOOT_RATE
            } else {
                1.
            };
            for (slot, cd) in b.cd.iter_mut().enumerate() {
                let rate = if slot < 2 { weapon_rate } else { 1. };
                *cd = (*cd - DT * rate).max(0.);
            }
            for v in [
                &mut b.protect,
                &mut b.flash,
                &mut b.chain,
                &mut b.burst,
                &mut b.shield_t,
                &mut b.rally,
                &mut b.breach,
                &mut b.slow,
                &mut b.root,
                &mut b.overdrive,
                &mut b.guard_recharge,
                &mut b.counter,
            ] {
                dec(v)
            }
            if b.slow <= 0. {
                b.slow_total = 0.;
                b.slow_factor = 1.;
            }
            if b.root <= 0. {
                b.root_total = 0.;
            }
            if b.shield_t == 0. {
                b.shield = 0.;
                b.shielding = None
            }
            if b.recovering(self.cover.layout(self.map)) { continue; }
            if b.chain == 0. {
                b.combo = 0
            }
            if !c.guard {
                b.guard_needs_release = false;
            }
            let was_stepping = b.act == Action::Step;
            let was_taking_off = b.act == Action::Takeoff;
            if was_taking_off {
                b.takeoff_leap |= c.leap;
            }
            b.recover_action();
            if was_taking_off && b.act == Action::Idle {
                c.leap |= std::mem::take(&mut b.takeoff_leap);
            }
            let mut reeling = matches!(b.act, Action::Stagger | Action::GuardBreak | Action::Down);
            if c.burst && b.meter >= 100. && b.burst <= 0. && b.protect == 0. && !reeling && b.act!=Action::ShieldBash {
                b.meter = 0.;
                b.burst = BURST_DURATION;
                b.burst_origin = [b.x, b.y, b.z];
                b.fuel = b.d.p(2).n("tank");
                b.hot = false;
                if !b.act.committed() {
                    b.hold = 0.;
                    b.act = Action::Idle;
                }
            }
            let h = arena::floor(self.cover.layout(self.map), b.x, b.z, b.y);
            let grounded = b.y <= h + 0.0001 && b.vy <= 0.;
            let side=(b.x-pt[0])*foe_yaw.cos()-(b.z-pt[2])*foe_yaw.sin();
            let flank_sight=b.d.parts[0]<=1 && (pt[0]-b.x).hypot(pt[2]-b.z)<12.
                && arena::clear(self.cover.layout(self.map),b.pos(),pt);
            b.profile_tick(c,grounded,side/(b.x-pt[0]).hypot(b.z-pt[2]).max(0.01),flank_sight);
            if b.d.parts[1]==3 && c.jump && b.equipment.rebound>0. && !b.equipment.rebounded && b.act==Action::Land {
                b.take_off();
                b.vy=7.6;
                b.equipment.rebounded=true;
            }
            let mut hard = reeling || b.act == Action::ShieldBash;
            if hard {
                c = Cmd::default()
            }
            let goal = fx.atan2(fz);
            let pivot=if b.d.parts[1]==4 {if c.x.hypot(c.z)<0.1 {1.7} else {0.58}} else {1.};
            let turn = b.d.p(0).n("turn").to_radians() * DT * pivot * if b.equipment.brake>0. {3.} else {1.};
            if !reeling && b.act != Action::ShieldBash {
                b.yaw += wrap(goal - b.yaw).clamp(-turn, turn);
            }
            let mov = c.x.hypot(c.z).max(1.);
            // Camera right is forward cross up: (-fz, 0, fx).
            let mut mx = (c.z * fx - c.x * fz) / mov;
            let mut mz = (c.z * fz + c.x * fx) / mov;
            let free = b.act == Action::Idle
                || (b.burst > 0. && !b.act.committed()
                    && !matches!(b.act, Action::Melee | Action::ShieldBash));
            let defense_cancel = b.recovery_can_cancel();
            let cancel = free
                || b.act == Action::Main
                || (defense_cancel && c.step)
                || (b.act == Action::Melee && b.confirmed && c.step);
            let mobility = b.burst > 0. && b.burst_kind() == BurstKind::Mobility;
            let fuel_scale = if mobility {
                BURST_FUEL_SCALE
            } else {
                1.
            };
            let style = b.style();
            let step_cost = style.step_cost * fuel_scale;
            let leap = c.leap && !c.dash && !c.step && !b.diving()
                && matches!(b.act, Action::Idle | Action::Main);
            let dive = c.dive && !c.leap && !c.dash && !c.step && !grounded && !b.diving()
                && matches!(b.act, Action::Idle | Action::Main | Action::Dash | Action::Leap);
            let second = b.d.parts[2] == 4 && b.equipment.pulse > 0.
                && !c.leap && !dive && !b.diving();
            if second && c.jump {
                c.dash = true;
            }
            let dash_cost = style.dash_cost * fuel_scale * if second {0.42} else {1.};
            let speed_scale = if mobility {
                BURST_MOBILITY_SCALE
            } else {
                1.
            };
            let control = b.control_scale();
            if leap && b.root <= 0. && !b.hot && b.fuel >= dash_cost {
                b.act = Action::Leap;
                b.hold = 2.;
                b.vy = 7.2;
                b.equipment.fast_landing = true;
                b.equipment.pulse = 0.;
                b.fuel -= dash_cost;
            } else if was_stepping && b.act == Action::Idle && c.step_held && !c.step && !c.dash
                && b.root <= 0. && !b.hot && b.fuel > 0.
            {
                // Extend the initial step without refreshing its dodge.
                if mx.hypot(mz) >= 0.05 {
                    (b.dx, b.dz) = norm(mx, mz);
                }
                b.act = Action::Step;
                b.hold = DT;
                b.fuel -= step_cost * DT / STEP_TIME;
            } else if (c.step || c.dash || dive)
                && b.root <= 0.
                && (cancel || dive || (c.dash && c.step_held && b.act == Action::Step)
                    || (second && c.dash && b.act == Action::Dash))
                && !b.hot
                && b.fuel >= if c.step { step_cost } else { dash_cost }
            {
                if mx.hypot(mz) < 0.05 {
                    mx = fx;
                    mz = fz
                }
                let (ax, az) = norm(mx, mz);
                b.dx = ax;
                b.dz = az;
                b.landing_overlap = 0.;
                b.takeoff_leap = false;
                b.act = if c.step { Action::Step } else { Action::Dash };
                b.hold = if c.step { STEP_TIME } else { 0.35 };
                b.start_boost(c.step);
                if second && !c.step {b.equipment.pulse=0.;b.hold=0.24;}
                if dive {
                    (b.dx, b.dz) = if fx.hypot(fz) < 0.5 { b.yaw.sin_cos() } else { (fx, fz) };
                    b.equipment.diving = true;
                    b.equipment.pulse = 0.;
                    b.hold = 0.40;
                    b.vy = -14.;
                }
                b.fuel -= if c.step { step_cost } else { dash_cost };
                if c.step {
                    b.aim_gen = b.aim_gen.wrapping_add(1)
                }
            }
            b.equipment.shoulder_rush = grounded && c.step_held && b.act == Action::Step
                && b.hold <= STEP_TIME * 0.55;
            let guard_cancel = b.act.committed() && defense_cancel && c.guard
                && !b.guard_needs_release && !b.hot && b.fuel > style.guard_drain * DT;
            if guard_cancel {
                b.act = Action::Idle;
                b.hold = 0.;
                b.landing_overlap = 0.;
                b.takeoff_leap = false;
            }
            b.guard = c.guard && !b.guard_needs_release && !b.hot && b.act == Action::Idle;
            let guard_edge = b.guard && !b.equipment.guard_engaged;
            b.equipment.guard_engaged = b.guard;
            if guard_edge {
                b.equipment.parry = if guard_cancel { 0. } else { PARRY_WINDOW };
            }
            if b.guard {
                b.guard_recharge = GUARD_RECHARGE_DELAY;
                b.fuel -= style.guard_drain * DT;
                if b.fuel <= 0. {
                    b.break_guard([-b.yaw.sin(), -b.yaw.cos()], 1.25);
                    reeling = true;
                    hard = true;
                }
            }
            let diving = b.diving();
            if !diving {
                b.sustain_boost(c,mx,mz);
            }
            let lift = !hard && !b.hot && !b.guard && b.root <= 0.;
            if c.jump && grounded && lift && matches!(b.act, Action::Idle | Action::Main)
                && !b.equipment.rebounded && !c.dash && !c.leap
            {
                b.take_off();
                b.vy = 5.8;
            }
            if c.rise && !c.step_held && !diving && lift && (!b.act.committed() || b.act == Action::Takeoff)
                && !(b.act==Action::Dash && b.d.parts[2]==5) && b.y < 4.8 && b.fuel > 0.
            {
                if grounded && b.vy <= 0. && matches!(b.act, Action::Idle | Action::Main) {
                    b.take_off();
                }
                b.vy = (b.vy + 20. * DT).min(4.1);
                b.fuel -= b.d.p(2).n("rise_cost") * DT * fuel_scale
            }
            let leaping = b.act == Action::Leap;
            let (wx, wz) = if leaping {
                let distance = (pt[0] - b.x).hypot(pt[2] - b.z);
                let speed = (b.d.p(2).n("dash") * 0.8 * speed_scale * control)
                    .min((distance - 1.15).max(0.) / DT);
                (fx * speed, fz * speed)
            } else if matches!(b.act, Action::Dash | Action::Step) {
                let speed = if b.act == Action::Step {
                    b.d.p(1).n("step") / STEP_TIME
                } else {
                    b.d.p(2).n("dash") * if b.d.parts[2]==5 {0.65+0.7*b.equipment.spool} else {1.}
                } * speed_scale * control;
                let speed = if diving && b.equipment.ram_hits & (1 << t) != 0 {
                    0.
                } else if diving {
                    // Keep descending over a close target instead of sailing past it.
                    let ahead = (pt[0] - b.x) * b.dx + (pt[2] - b.z) * b.dz;
                    speed.min(ahead.max(0.) / DT)
                } else {
                    speed
                };
                (b.dx * speed, b.dz * speed)
            } else if b.act == Action::ShieldBash {
                b.shield_step(self.tick)
            } else if b.act == Action::Melee {
                let beat = &MELEE[b.melee_step as usize];
                let delta = [pt[0] - b.x, pt[2] - b.z];
                let distance = delta[0].hypot(delta[1]);
                if b.windup.is_some() && b.target == b.melee_target && distance > 1.12
                    && self.tick - b.melee_born <= beat.hit
                {
                    let speed = ((distance - 1.12) / DT).min(5.4) * control;
                    (fx * speed, fz * speed)
                } else {
                    (0., 0.)
                }
            } else {
                // Takeoff locks attacks and cancels but keeps run momentum.
                let takeoff_mobile = b.act == Action::Takeoff;
                let speed = if hard || (b.act.committed() && !takeoff_mobile) {
                    0.
                } else {
                    b.d.p(1).n("speed")
                        * if b.guard {
                            style.guard_move
                        } else if b.act == Action::Main {
                            style.shoot_move
                        } else {
                            1.
                        }
                        * speed_scale
                        * control
                };
                (mx * speed, mz * speed)
            };
            let aa = if (b.act.committed() && b.act != Action::Takeoff)
                || matches!(b.act, Action::Dash | Action::Step | Action::Melee | Action::ShieldBash)
            {
                1000.
            } else if reeling {
                15.
            } else {
                b.d.p(1).n("accel")
            };
            let (wx,wz,aa)=b.equip_ground_motion(wx,wz,aa,grounded);
            b.vx += (wx - b.vx).clamp(-aa * DT, aa * DT);
            b.vz += (wz - b.vz).clamp(-aa * DT, aa * DT);
            (b.x, b.z) = arena::move_axis(self.cover.layout(self.map), b.x, b.y, b.z, b.vx * DT, b.vz * DT);
            b.vy -= 13. * DT;
            if !diving && !hard && !b.act.committed() && !c.rise && b.equipment.glide>0. && !b.hot {b.vy=0.;}
            if !leaping && !diving && b.d.parts[1]==5 && !hard && !b.hot && !b.guard && !grounded {b.vy=b.vy.max(-1.8);}
            if !leaping && !diving && b.equipment.glide>0. && !hard && !c.rise {
                b.vx*=0.62;b.vz*=0.62;
            }
            let ny = b.y + b.vy * DT;
            if b.vy > 0. && arena::solid(self.cover.layout(self.map), b.x, ny + 0.94, b.z, 0.09) {
                b.vy = 0.
            } else {
                b.y = ny
            }
            if b.shoulder_charging() {
                *shoulder_path = Some([b.dx, b.dz]);
            }
            let floor = arena::floor(self.cover.layout(self.map), b.x, b.z, b.old[1].max(b.y));
            if b.act == Action::Dash && (!grounded || b.y > floor) {
                b.equipment.fast_landing = true;
            }
            if b.y <= floor {
                if !reeling && !grounded && b.vy < -0.9 {
                    if b.d.parts[1]==3 {
                        if b.equipment.rebounded {b.equipment.rebounded=false;b.equipment.rebound=0.;}
                        else {b.equipment.rebound=0.18;}
                    }
                    b.touch_down();
                }
                b.y = floor;
                b.vy = 0.;
                if matches!(b.act, Action::Idle | Action::Stagger)
                    && !c.rise
                    && !b.guard
                    && b.guard_recharge <= 0.
                {
                    let rate=if b.d.parts[2]==1 {if b.equipment.rest>=0.20 {1.30} else {0.75}} else {1.};
                    b.fuel = (b.fuel + b.d.p(2).n("charge") * DT *rate).min(b.d.p(2).n("tank"));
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
            b.guard &= b.act == Action::Idle;
            // The two conversions spend the same counter. The player can cash
            // it with a melee press, or it auto-fires while still guarding a
            // close, visible foe; AI keeps its own decision input.
            let manual = i == 0 && player.is_some() && !self.spectate;
            let counter_close = (pt[0] - b.x).hypot(pt[2] - b.z) < SHIELD_AUTO_RANGE
                && arena::clear(self.cover.layout(self.map), b.pos(), pt);
            let shield_answer = b.guard && !guard_cancel && b.shield_counter_ready()
                && if manual {
                    melee_pressed || counter_close
                } else {
                    c.melee
                };
            if hard
                || b.act.committed()
                || (b.guard && !shield_answer)
                || matches!(b.act, Action::Step | Action::Dash | Action::Down)
            {
                continue;
            }
            let started = if shield_answer {
                b.push_off(self.tick);
                Some(Action::ShieldBash)
            } else if b.act == Action::Melee {
                b.melee_buffered |= melee_pressed;
                let beat = &MELEE[b.melee_step as usize];
                if beat.link > 0
                    && b.confirmed
                    && (c.melee || b.melee_buffered)
                    && self.tick - b.melee_born >= beat.link
                    && b.target == b.melee_target
                    && target_alive
                {
                    let next = match b.melee_step {
                        0 if b.d.parts[0] == 3 => SHOULDER_BEAT,
                        SHOULDER_BEAT => 2,
                        step => step + 1,
                    };
                    self.strike_step(i, next);
                }
                None
            } else if c.skill && b.can_cast() {
                self.special(i);
                Some(Action::Skill)
            } else if c.melee
                && b.cd[2] <= 0.
                && free
                && (melee_pressed
                    || ((pt[0] - b.x).hypot(pt[2] - b.z) <= MELEE[0].reach + 0.45
                        && (pt[1] - b.pos()[1]).abs() < 1.05
                        && arena::clear(self.cover.layout(self.map), b.pos(), pt)))
            {
                self.strike(i);
                Some(Action::Melee)
            } else if c.sub && b.cd[1] <= 0. && (free || b.act == Action::Main) {
                self.fire(i, true);
                Some(Action::Sub)
            } else if c.shoot && b.cd[0] <= 0. && free {
                self.fire(i, false);
                Some(Action::Main)
            } else {
                None
            };
            if opponent {
                if let Some(pause) = started.and_then(|action| action.opponent_pause(n == 4)) {
                    self.bots[i].opponent_ready_at = self.tick + pause;
                    self.opponent_team_ready_at = self.tick + OPPONENT_TEAM_GAP_TICKS;
                }
            }
        }
        if self.has_supplies() && !self.supplies.is_empty() {
            self.collect_supplies();
        }
        let mut shoulder_hits = [0u8; 4];
        for (i, path) in shoulder_paths.into_iter().enumerate().take(n) {
            if let Some(heading) = path {
                shoulder_hits[i] = self.shoulder_contacts(i, heading);
                self.bots[i].equipment.ram_hits |= shoulder_hits[i];
            }
        }
        for (i, hits) in shoulder_hits.into_iter().enumerate().take(n) {
            for j in (0..n).filter(|j| hits & (1 << j) != 0) {
                self.hit_direct(i, j, SHOULDER_CHARGE.damage, self.tick * 4 + i as u32, Some(&SHOULDER_CHARGE));
                if paced && self.bots[i].team != self.bots[0].team {
                    self.bots[i].opponent_ready_at = self.tick + 92;
                    self.opponent_team_ready_at = self.tick + OPPONENT_TEAM_GAP_TICKS;
                }
            }
        }
        self.advance_tethers();
        self.advance_casts();
        self.projectiles();
        self.shield_contacts();
        // Resolve swings that connect on the same tick together so either fighter can trade.
        let mut contacts = [None; 4];
        for (i, contact) in contacts.iter_mut().enumerate().take(n) {
            let b = &self.bots[i];
            let swing = &MELEE[b.melee_step as usize];
            if b.act == Action::Melee && self.tick - b.melee_born == swing.hit {
                let p=b.pos();
                let tip=[p[0]+swing.reach*b.yaw.sin(),p[1],p[2]+swing.reach*b.yaw.cos()];
                if let Some(id)=self.cover.first_on_ray(self.map,p,tip) {
                    let dir=[b.yaw.sin(),0.,b.yaw.cos()];
                    self.cover.strike(id,swing.damage,self.tick);
                    self.bots[i].windup=None;
                    self.impact(tip,2,ImpactKind::Chip,dir,None);
                    continue;
                }
            }
            if let Some((j, id)) = b.windup {
                let beat = &MELEE[b.melee_step as usize];
                if !b.alive() || b.act != Action::Melee || b.target != j {
                    self.bots[i].windup = None
                } else if self.tick - b.melee_born >= beat.hit {
                    if self.bots[j].alive()
                        && dist(b, &self.bots[j]) <= beat.reach
                        && (b.y - self.bots[j].y).abs() < 1.0
                        && arena::clear(self.cover.layout(self.map), b.pos(), self.bots[j].pos())
                    {
                        *contact = Some((i, j, id, beat));
                    }
                    self.bots[i].windup = None;
                }
            }
        }
        for (i, j, id, beat) in contacts.into_iter().flatten() {
            let confirmed = self.hit_direct(i, j, beat.damage, id, Some(beat));
            if self.bots[i].act == Action::Melee {
                self.bots[i].confirmed = confirmed;
            }
        }
        for (i, dir) in self.pending_parry.drain(..) {
            if self.bots[i].recovery.is_some() { continue; }
            self.bots[i].recoil(
                HitReaction {
                    duration: 0.30,
                    strength: 0.5,
                    direction: dir,
                },
                true,
                2.4,
            );
        }
        if self.training {
            return;
        }
        self.settle();
        if self.drill {
            return;
        }
        if self.last_standing && self.outcome.is_none()
            && self.tick > LAST_STANDING_OVERTIME
            && (self.tick - LAST_STANDING_OVERTIME) % 30 == 0
        {
            for bot in &mut self.bots {
                bot.hp = (bot.hp - OVERTIME_DRAIN).max(0);
            }
            self.settle();
        }
        if !self.last_standing && self.outcome.is_none() && self.tick >= MAX_TICKS {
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
        b.scar=[0.,0.70,0.12];
        b.equipment=Default::default();
        b.fuel = b.d.p(2).n("tank");
        b.vy = 0.;
        b.vx = 0.;
        b.vz = 0.;
        b.hot = false;
        b.guard = false;
        b.guard_recharge = 0.;
        b.guard_needs_release = false;
        b.counter = 0.;
        b.protect = 1.;
        b.recovery=None;
        b.shield = 0.;
        b.shield_t = 0.;
        b.rally=0.;
        b.breach=0.;
        b.breach_source=None;
        b.slow = 0.;
        b.slow_factor = 1.;
        b.slow_total = 0.;
        b.root = 0.;
        b.root_total = 0.;
        b.equipment.guard_engaged = false;
        b.equipment.parry = 0.;
        b.shielding = None;
        b.overdrive = 0.;
        b.supply_pickup = None;
        b.combo = 0;
        b.chain = 0.;
        b.reaction = None;
        b.windup = None;
        b.melee_buffered = false;
        b.hold = 0.;
        b.land_span = 0.;
        b.landing_overlap = 0.;
        b.takeoff_leap = false;
        b.equipment.ram_hits = 0;
        b.equipment.fast_landing = false;
        b.equipment.diving = false;
        b.act = Action::Idle;
        b.cd = [0.; 4];
        b.opponent_aim = None;
        b.aim_gen += 1;
    }
    fn strike(&mut self, i: usize) {
        self.strike_step(i, 0);
    }
    fn strike_step(&mut self, i: usize, step: u8) {
        let j = self.bots[i].target;
        let p = self.bots[j].pos();
        let beat = &MELEE[step as usize];
        let b = &mut self.bots[i];
        let d = (p[0] - b.x).hypot(p[2] - b.z);
        b.cd[2] = if beat.finisher { 0.48 } else { 0.37 };
        b.act = Action::Melee;
        b.hold = beat.end as f32 * DT;
        b.protect = 0.;
        b.guard = false;
        b.confirmed = false;
        b.melee_step = step;
        b.melee_born = self.tick;
        b.melee_target = j;
        b.melee_buffered = false;
        b.windup = (d <= beat.reach + 0.45
            && (b.y + 0.62 - p[1]).abs() < 1.05
            && arena::clear(self.cover.layout(self.map), b.pos(), p))
            .then_some((j, self.tick * 4 + i as u32));
    }
    fn fire(&mut self, i: usize, alt: bool) {
        let j = self.bots[i].target;
        let mut tgt = self.bots[j].pos();
        let hook = self.bots[i].d.parts[3] == 6 && alt;
        if !hook && (self.bots[i].survey_lock() || (self.bots[i].d.parts[3]==5 && !alt)) {
            let lead=(dist(&self.bots[i],&self.bots[j])/19.).min(0.28);
            tgt[0]+=self.bots[j].vx*lead;tgt[2]+=self.bots[j].vz*lead;
        }
        let genid = self.bots[j].aim_gen;
        let b = &mut self.bots[i];
        let a = b.d.p(3);
        let k = b.d.parts[3];
        let p = b.pos();
        let dmg = a.n(if alt { "sub_damage" } else { "damage" })
            * if b.counter > 0. { COUNTER_DAMAGE } else { 1. };
        b.counter = 0.;
        b.cd[alt as usize] = a.n(if alt { "sub_cd" } else { "cooldown" });
        if b.d.parts[0]==2 && b.equipment.last_gun==Some(!alt) {
            b.cd[(!alt) as usize]=(b.cd[(!alt) as usize]-0.18).max(0.);
        }
        b.equipment.last_gun=Some(alt);
        b.act = if alt { Action::Sub } else { Action::Main };
        b.hold = b.shot_recovery(alt) + if alt { b.sub_windup() } else { 0. };
        if alt {
            b.vx = 0.;
            b.vz = 0.;
        }
        b.protect = 0.;
        let count = match (k, alt) {
            (1, true) => 2,
            (1, false) | (3, true) => 3,
            (5, true) => 2,
            _ => 1,
        };
        let range = a.n(if hook { "hook_range" } else { "range" });
        let d = (p[0] - tgt[0]).hypot(p[2] - tgt[2]);
        let red = d < range && d > 0.01 && arena::clear(self.cover.layout(self.map), p, tgt);
        let yaw = if red && !(k==3 && alt) {
            (tgt[0] - p[0]).atan2(tgt[2] - p[2])
        } else {
            b.yaw
        };
        let sp = if hook { HOOK_SPEED } else {
            (if k == 3 { 38. } else { 19. })
                * if b.burst_kind() == BurstKind::Shooting { 1.08 } else { 1. }
        };
        let vy = if red {
            (tgt[1] - p[1]) / d.max(0.5) * sp
        } else {
            0.
        };
        // Kinetic/energy weapons briefly stall actuators on a clean hit.
        // Spread guns and volley pods keep their identity as damage patterns.
        let (slow_factor, slow_time) = if k == 2 && alt {
            (0.38, 2.6)
        } else {
            (1., 0.)
        };
        for n in 0..count {
            if self.shots.len() >= 96 {
                break;
            }
            let spread = if k == 3 && alt {
                (n as f32 - 1.) * 0.035
            } else if k==1 && alt {
                (n as f32*2.-1.)*0.12
            } else {
                0.
            };
            let delay = b.shot_delay(alt, n);
            self.shots.push(Shot {
                path: FlightPath::new(emitter(b, k)),
                action_id: self.tick * 4 + i as u32,
                width: if hook { 0.44 } else { a.n("contact_width") },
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
                launch_y: p[1],
                ttl: if hook { (range - 0.38) / sp + DT } else if k == 4 && alt {
                    2.5
                } else {
                    range / sp + if k == 4 { 0.65 } else { 0.1 }
                },
                wait: delay,
                age: 0.,
                bounce: u8::from(k == 2 && alt),
                cluster_carrier:k==5 && !alt,
                target_hits: 0,
                kind: if hook { HOOK_SHOT } else if k == 6 { HOOK_MAIN } else { k },
                alt,
                home: red && !(hook || k == 1 && alt || k == 5),
                slow: slow_factor,
                slow_time,
            })
        }
        if alt && k == 1 {
            let team=b.team;
            for ally in &mut self.bots {
                if !ally.alive() || ally.team!=team || ally.recovery.is_some() {continue;}
                let q=ally.pos();
                if (q[0]-p[0]).hypot(q[2]-p[2]).hypot(q[1]-p[1])>7. || !arena::clear(self.cover.layout(self.map),p,q) {continue;}
                ally.rally = 4.;
            }
        }
        self.cue = 1;
    }
    fn projectiles(&mut self) {
        let mut hits = Vec::new();
        let mut ric = Vec::new();
        let mut expanded=Vec::new();
        let mut cluster_contacts=Vec::new();
        let mut caught_cutters = [false; 4];
        let bots = &self.bots;
        let base_map = self.map;
        let cover = &mut self.cover;
        let releases = &mut self.releases;
        let traces = &mut self.traces;
        let casts = &mut self.casts;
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
            let map=cover.layout(base_map);
            if s.wait > 0. {
                s.wait -= DT;
                return true;
            }
            if s.kind == HOOK_SHOT && s.age == 0. {
                let owner = &bots[s.owner];
                let target = &bots[s.target];
                let p = owner.pos();
                let q = target.pos();
                let gap = (q[0] - p[0]).hypot(q[2] - p[2]);
                let yaw = if target.alive() && gap <= owner.d.p(3).n("hook_range")
                    && arena::clear(map, p, q)
                {
                    s.v[1] = (q[1] - p[1]) / gap.max(0.5) * HOOK_SPEED;
                    (q[0] - p[0]).atan2(q[2] - p[2])
                } else {
                    s.v[1] = 0.;
                    owner.yaw
                };
                s.p = [p[0] + yaw.sin() * 0.38, p[1], p[2] + yaw.cos() * 0.38];
                s.v[0] = yaw.sin() * HOOK_SPEED;
                s.v[2] = yaw.cos() * HOOK_SPEED;
                s.path = FlightPath::new(emitter(owner, 6));
            }
            // Only the queued second wave has counted down a release delay.
            if s.kind == 5 && s.alt && s.wait < 0. && s.age == 0. {
                let owner = &bots[s.owner];
                let target = &bots[s.target];
                let p = owner.pos();
                let q = target.pos();
                if target.alive() && arena::clear(map, p, q) {
                    let heading = s.v[0].atan2(s.v[2]);
                    let desired = (q[0] - p[0]).atan2(q[2] - p[2]);
                    let (sin, cos) = (desired - heading).sin_cos();
                    let yaw = heading + sin.atan2(cos).clamp(-0.38, 0.38);
                    let speed = s.v[0].hypot(s.v[2]);
                    s.v = [
                        yaw.sin() * speed,
                        (q[1] - p[1]) / (q[0] - p[0]).hypot(q[2] - p[2]).max(0.5) * speed,
                        yaw.cos() * speed,
                    ];
                    s.p = [p[0] + yaw.sin() * 0.38, p[1], p[2] + yaw.cos() * 0.38];
                    s.path = FlightPath::new(emitter(owner, 5));
                }
            }
            if s.age == 0.
                && s.kind != 6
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
            if s.age == 0. {
                s.launch_y = s.p[1];
            }
            let was_returning = s.age >= CUTTER_RETURN_TIME;
            s.age += DT;
            s.ttl -= DT;
            if s.ttl <= 0. {
                return false;
            }
            let carrier=s.cluster_carrier;
            if carrier && s.age>=0.22 {
                for angle in [-0.28_f32,0.,0.28] {
                    let mut child=s.clone();
                    let (sn,cs)=angle.sin_cos();
                    child.v[0]=s.v[0]*cs+s.v[2]*sn;child.v[2]=s.v[2]*cs-s.v[0]*sn;
                    child.cluster_carrier=false;expanded.push(child);
                }
                return false;
            }
            let t = &bots[s.target];
            let cutter = s.kind == 4 && s.alt;
            let owner = &bots[s.owner];
            if cutter && !owner.alive() {
                return false;
            }
            if t.aim_gen != s.lock_epoch {
                s.home = false
            }
            if s.kind == 2 {
                s.v[1] -= 5. * DT
            }
            let mut catch = None;
            if cutter && s.age >= CUTTER_RETURN_TIME {
                if !was_returning {
                    s.target_hits = 0;
                }
                let o = owner.pos();
                let delta: [f32; 3] = std::array::from_fn(|j| o[j] - s.p[j]);
                let distance = delta[0].hypot(delta[1]).hypot(delta[2]);
                if distance <= CUTTER_RETURN_SPEED * DT {
                    catch = Some(o);
                }
                s.v = delta.map(|d| d * CUTTER_RETURN_SPEED / distance.max(0.001));
            } else if cutter && s.age > CUTTER_HOLD_TIME {
                s.v = [0.; 3];
            } else if s.kind == 4 && s.age > CUTTER_HOLD_TIME {
                let o = owner.pos();
                let d = (o[0] - s.p[0]).hypot(o[2] - s.p[2]).max(0.1);
                s.v = std::array::from_fn(|j| (o[j] - s.p[j]) * 14. / d);
            } else if s.home && t.alive() && s.kind == 6 {
                techniques::steer_falcon(s, t);
            } else if s.kind == 2 && s.alt {
                if s.home && t.alive() && arena::clear(map, s.p, t.pos()) {
                    s.steer_disc(t, map);
                }
            } else if s.home && t.alive() && s.age < 0.30 && s.kind != 3 {
                let v = t.pos();
                let f = norm(v[0] - s.p[0], v[2] - s.p[2]);
                let speed = s.v[0].hypot(s.v[2]);
                s.v[0] += (f.0 * speed - s.v[0]) * 0.12;
                s.v[2] += (f.1 * speed - s.v[2]) * 0.12
            }
            let old = s.p;
            s.p = catch.unwrap_or_else(|| std::array::from_fn(|j| old[j] + s.v[j] * DT));
            let damage = s.damage * if !cutter {
                1.
            } else if s.age >= CUTTER_RETURN_TIME {
                CUTTER_RETURN_SHARE
            } else {
                1. - CUTTER_RETURN_SHARE
            };
            let barrier = tactics::first_wall(casts, tick, old, s.p)
                .filter(|&(_, _, point)| arena::clear(map, old, point));
            if let Some((_, _, point)) = barrier {
                s.p = point;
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
                if let Some(id)=cover.at(base_map,hi,0.025) {
                    cover.strike(id, damage * height_firepower(s.launch_y - lo[1]), tick);
                    finish(s,lo);
                    return false;
                }
                if s.kind==2 && s.bounce > 0 {
                    s.bounce = 0;
                    s.p = old;
                    s.path.push(lo);
                    // Identify the contacted face, preserving tangent velocity.
                    let mut normal=[0.,1.,0.];
                    if let Some(a)=arena::LAYOUTS[map].iter().find(|a| a[8]>0. && (hi[0]-a[0]).abs()<=a[2]*0.5 && (hi[2]-a[1]).abs()<=a[3]*0.5 && hi[1]>a[6] && hi[1]<arena::top(a,hi[0])-0.014) {
                        let top=arena::top(a,hi[0])-0.015;
                        let ds=[((hi[0]-a[0]).abs()-a[2]*0.5).abs(), (hi[1]-top).abs().min((hi[1]-a[6]).abs()), ((hi[2]-a[1]).abs()-a[3]*0.5).abs()];
                        let k=(0..3).min_by(|x,y|ds[*x].total_cmp(&ds[*y])).unwrap();
                        normal=[0.;3];normal[k]=1.;
                        if k==1 && a[7]!=0. && (hi[1]-top).abs()<(hi[1]-a[6]).abs() {
                            normal[0]=-a[7]*a[4]/a[2];let len=normal[0].hypot(1.);normal[0]/=len;normal[1]/=len;
                        }
                    }
                    let dot=(0..3).map(|k|normal[k]*s.v[k]).sum::<f32>();
                    for k in 0..3 {s.v[k]-=2.*dot*normal[k];}
                    s.home=false;
                    return true;
                }
                finish(s, lo);
                return false;
            }
            for (j, b) in bots.iter().enumerate() {
                if b.team == bots[s.owner].team || !b.alive() {
                    continue;
                }
                if let Some((index, _, point)) = barrier {
                    let (x, z) = casts[index].yaw.sin_cos();
                    let side = (old[0] - point[0]) * x + (old[2] - point[2]) * z;
                    let bot_side = (b.x - point[0]) * x + (b.z - point[2]) * z;
                    if side * bot_side < 0. {
                        continue;
                    }
                }
                let cluster=s.kind==5 && !s.alt;
                if ((cluster || cutter) && s.target_hits & (1 << j) != 0)
                    || cluster && cluster_contacts.contains(&(s.action_id, j))
                {
                    continue;
                }
                let p = b.pos();
                let dx = s.p[0] - old[0];
                let dz = s.p[2] - old[2];
                let u = (((p[0] - old[0]) * dx + (p[2] - old[2]) * dz)
                    / (dx * dx + dz * dz).max(0.00001))
                .clamp(0., 1.);
                let shield=b.d.parts[0]==4 && b.guard && -dx*b.yaw.sin()-dz*b.yaw.cos()>0.;
                if !carrier && (p[0] - old[0] - u * dx).hypot(p[2] - old[2] - u * dz) < s.width+if shield {0.72} else {0.}
                    && (p[1] - (old[1] + u * (s.p[1] - old[1]))).abs() < 0.5
                {
                    let point = techniques::forward(old, s.p, u);
                    let damage = damage * height_firepower(s.launch_y - p[1]);
                    hits.push((s.owner, j, damage, s.action_id, point, s.v, s.slow, s.slow_time,s.kind,s.alt));
                    if cutter {
                        s.target_hits |= 1 << j;
                        continue;
                    }
                    finish(s, point);
                    if cluster {cluster_contacts.push((s.action_id,j));}
                    return false;
                }
            }
            if let Some((index, _, point)) = barrier {
                let wall = &mut casts[index];
                ric.push((point, s.v));
                wall.damage_wall(damage * height_firepower(s.launch_y - point[1]));
                if s.bounce > 0 {
                    s.bounce = 0;
                    s.home = false;
                    s.p = old;
                    s.path.push(point);
                    let (x, z) = wall.yaw.sin_cos();
                    let dot = s.v[0] * x + s.v[2] * z;
                    s.v[0] -= 2. * dot * x;
                    s.v[2] -= 2. * dot * z;
                    return true;
                }
                finish(s, point);
                return false;
            }
            if let Some(point) = catch {
                caught_cutters[s.owner] = true;
                finish(s, point);
                return false;
            }
            s.path.push(s.p);
            true
        });
        self.shots.extend(expanded.into_iter().take(96-self.shots.len()));
        for (id,j) in cluster_contacts {
            for s in self.shots.iter_mut().filter(|s|s.action_id==id && s.kind==5 && !s.alt) {s.target_hits |= 1<<j;}
        }
        for (bot, caught) in self.bots.iter_mut().zip(caught_cutters) {
            if caught {
                bot.cd[1] = 0.;
            }
        }
        for (i, j, d, id, p, v, slow, slow_time,kind,alt) in hits {
            if self.resolve_hit(i, j, d, id, p, v, false, None, kind != 6) {
                if kind == HOOK_SHOT {
                    self.attach_tether(i, j);
                }
                if kind==0 && alt {self.bots[j].apply_root(PULSE_ROOT);}
                else if kind==3 && alt && self.bots[j].alive() && self.bots[j].act!=Action::Down {
                    let source=Some((self.bots[i].team,id));
                    if self.bots[j].breach_source!=source {
                        self.bots[j].breach=BREACH_TIME;
                        self.bots[j].breach_source=source;
                    }
                }
                else if slow_time>0. {self.bots[j].apply_slow(slow_time,slow);}
            }
        }
        for (p, v) in ric {
            self.impact(p, 2, ImpactKind::Chip, v, None)
        }
    }
    #[cfg(test)]
    fn hit(&mut self, i: usize, j: usize, d: f32, id: u32) -> bool {
        self.hit_direct(i, j, d, id, None)
    }
    fn hit_direct(&mut self, i: usize, j: usize, d: f32, id: u32, beat: Option<&MeleeBeat>) -> bool {
        let p = self.bots[j].pos();
        let from = self.bots[i].pos();
        let damage = d * height_firepower(from[1] - p[1]);
        let landed=self.resolve_hit(i, j, damage, id, p, std::array::from_fn(|n| p[n] - from[n]), true, beat, true);
        if landed && beat.is_some_and(|m| m.finisher) {self.launch(i,j);}
        landed
    }
    #[cfg(test)]
    fn hit_at(
        &mut self,
        i: usize,
        j: usize,
        d: f32,
        id: u32,
        p: [f32; 3],
        dir: [f32; 3],
        direct: bool,
    ) -> bool {
        self.resolve_hit(i, j, d, id, p, dir, direct, None, true)
    }
    fn resolve_hit(
        &mut self, i: usize, j: usize, mut d: f32, id: u32, p: [f32; 3],
        dir: [f32; 3], direct: bool, beat: Option<&MeleeBeat>, can_knock_down: bool,
    ) -> bool {
        if !self.bots[j].alive() || self.bots[j].protect > 0. || self.bots[j].act == Action::Down {
            return false;
        }
        if self.bots[i].burst > 0. {
            d *= BURST_DAMAGE;
        }
        if self.bots[i].rally > 0. {
            d *= 1.25;
        }
        let can_exploit = self.bots[j].breach>0. && self.bots[j].breach_source
            .is_some_and(|(team, shot)|team==self.bots[i].team && shot!=id);
        let victim_burst = self.bots[j].burst > 0.;
        let victim_kind = self.bots[j].burst_kind();
        let attacker = self.bots[i].pos();
        let victim = &self.bots[j];
        let (dx, dz) = if dir[0].hypot(dir[2]) > 0.01 {
            norm(dir[0], dir[2])
        } else {
            norm(victim.x - attacker[0], victim.z - attacker[2])
        };
        let (duration, strength) = if let Some(beat) = beat {
            (0.17 + beat.drive * 0.03, 0.40 + beat.drive * 0.17)
        } else if direct {
            (0.23, 1.)
        } else if d >= 75. {
            (0.18, 0.78)
        } else if d >= 40. {
            (0.15, 0.55)
        } else {
            (0.10, 0.25)
        };
        let stability = 1. - (victim.d.p(0).n("armor") - 2.) * 0.03;
        let reaction = HitReaction {
            duration: duration * stability,
            strength: strength * stability,
            direction: [dx, dz],
        };
        if self.training && j != 0 && d > 0. {
            self.bots[j].recoil(reaction, false, 0.);
            self.impact(p, self.bots[i].team, ImpactKind::Hit, dir, Some((i, j)));
            self.cue = self.cue.max(2);
            return true;
        }
        let b = &mut self.bots[j];
        if victim_burst {
            d *= if victim_kind == BurstKind::Raging {
                BURST_RAGING_REDUCTION
            } else {
                BURST_REDUCTION
            };
        }
        let front = -dx * b.yaw.sin() - dz * b.yaw.cos() > 1.40_f32.cos();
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
        let melee_pressure = beat.map_or(1., |m| {
            let swing = if m.drive >= 3. { 1.9 } else { 1.45 };
            swing * self.bots[i].style().melee_pressure
        });
        let b = &mut self.bots[j];
        if d <= 0. {
            let team = b.team;
            self.impact(p, team, ImpactKind::Block, dir, Some((i, j)));
            return false;
        }
        let style = b.style();
        let guard_load = (5. + d * 0.17) * style.guard_load * melee_pressure;
        let guard_contact = front && b.guard;
        let guard_broken = guard_contact && b.fuel <= guard_load;
        let guarded = guard_contact && !guard_broken;
        let parry_hit = guarded && b.equipment.parry > 0.001;
        if guarded {
            b.fuel -= guard_load;
            if victim_kind == BurstKind::Raging && d >= 18. {
                b.counter = COUNTER_WINDOW;
            }
            d *= style.guard_chip;
        }
        if parry_hit {
            b.equipment.parry = 0.;
            b.fuel = (b.fuel + 10.).min(b.d.p(2).n("tank"));
            b.counter = COUNTER_WINDOW;
            let team = b.team;
            self.pending_parry.push((i, [dx, dz]));
            self.impact(p, team, ImpactKind::Parry, dir, Some((i, j)));
            self.cue = self.cue.max(0);
            return false;
        }
        if !guarded && can_exploit {
            d *= BREACH_DAMAGE;
            b.breach=0.;
        }
        let dmg = (d
            * (1. - b.d.p(0).n("armor") / 100.)
            * [1., 0.8, 0.65, 0.50][b.combo.min(3) as usize])
            .round()
            .max(if guarded { 0. } else { 1. }) as i32;
        let paid = b.hp.min(dmg);
        if paid > 0 && b.hp == b.max {
            let (s,c)=b.yaw.sin_cos();
            b.scar=[(-dx*c+dz*s)*0.21,(p[1]-b.y).clamp(0.42,0.86),(-dx*s-dz*c)*0.15];
        }
        b.hp -= paid;
        b.flash = 0.12;
        // 觉醒期间不积攒觉醒槽，避免整段觉醒内回满后连续释放。
        if b.burst <= 0. {
            b.meter = (b.meter + paid as f32 * 0.14).min(100.);
        }
        let effect = paid as f32 / b.max as f32 * b.d.cost() as f32;
        let ko = b.hp == 0;
        if ko {
            // Death cancels the active awakening and overdrive; the spent meter
            // is not refunded, so respawn starts from zero charge.
            b.burst = 0.;
            b.overdrive = 0.;
            b.meter = 0.;
        }
        let armored = b.burst_super_armor();
        let rescue = if armored && !ko {
            // 霸体觉醒：掉血但不产生僵直，也不打断近战与大招。
            None
        } else if !guarded || ko {
            let speed = beat.map_or(1.05 + 2.45 * reaction.strength, |m| m.knockback * stability);
            if guard_broken {
                let push = if beat.is_some_and(|m| m.knockback == 0.) { 0. } else { speed.max(2.) };
                b.break_guard([dx, dz], push);
            } else {
                b.recoil(reaction, true, if b.equipment.braced {0.} else {speed});
            }
            b.chain = 0.55;
            // Falcon pressure still scales combo damage, but cannot trigger a knockdown.
            b.combo = (b.combo + 1).min(if can_knock_down { 4 } else { 3 });
            if b.combo >= 4 {
                b.act = Action::Down;
                b.hold = 0.58;
                b.reaction = None;
                b.combo = 0;
            }
            // Keep rounds already in flight; cancel rounds still waiting to leave the weapon.
            self.shots.retain(|s| s.owner != j || s.age > 0.);
            b.windup.take().filter(|(victim, _)| *victim != i)
        } else {
            None
        };
        self.impact(
            p,
            self.bots[if guarded && !ko { j } else { i }].team,
            if ko {
                ImpactKind::Break
            } else if guard_broken {
                ImpactKind::GuardBreak
            } else if guarded {
                ImpactKind::Block
            } else {
                ImpactKind::Hit
            },
            dir,
            Some((i, j)),
        );
        self.cue = self.cue.max(if ko { 4 } else if guarded { 0 } else { 2 });
        let a = &mut self.bots[i];
        a.contribution += effect;
        if a.burst <= 0. {
            a.meter = (a.meter + paid as f32 * 0.09).min(100.);
        }
        if let Some((_, attack)) = rescue {
            if a.support_events.insert(attack) {
                a.supports = a.supports.saturating_add(1);
            }
        }
        if ko {
            self.bots[i].kills += 1
        }
        !guarded
    }
    pub fn settle(&mut self) {
        if self.drill {
            for bot in &mut self.bots {
                if !bot.alive() && bot.dead == 0. {
                    bot.dead = 2.;
                    bot.respawn_hp = bot.max;
                }
            }
            return;
        }
        if self.last_standing {
            let mut lone = None;
            let mut survivors = 0;
            for bot in &mut self.bots {
                if bot.alive() {
                    survivors += 1;
                    lone = Some(bot.team);
                } else {
                    bot.deaths = 1;
                }
            }
            self.outcome = match survivors {
                0 => Some(Outcome::Draw),
                1 => lone.map(Outcome::Winner),
                _ => None,
            };
            return;
        }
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
    use crate::test_designs::combat_builds;
    #[test]
    fn human_opponents_leave_openings_and_do_not_start_in_unison() {
        for duo in [false, true] {
            let d = Design::target();
            let mut b = Battle::new(0, vec![d; if duo { 4 } else { 2 }], 81);
            let mut starts = [0; 4];
            let mut team_last = None;
            for _ in 0..600 {
                let before: Vec<_> = b.bots.iter().map(|u| u.opponent_ready_at).collect();
                b.advance(Some(Cmd { shoot: true, ..Cmd::default() }));
                for (i, u) in b.bots.iter().enumerate() {
                    if u.team == 0 {
                        assert_eq!(u.opponent_ready_at, 0);
                    } else if u.opponent_ready_at != before[i] {
                        assert!(b.tick >= before[i]);
                        assert!(b.tick >= 1 + OPPONENT_AIM_TICKS);
                        if let Some(last) = team_last {
                            assert!(b.tick - last >= OPPONENT_TEAM_GAP_TICKS);
                        }
                        starts[i] += 1;
                        team_last = Some(b.tick);
                    }
                }
            }
            assert!(starts.iter().sum::<usize>() >= 3, "the enemy must still take shots");
            if duo {
                assert!(starts[2] > 0 && starts[3] > 0);
            }
        }
    }
    #[test]
    fn ai_flanks_cover_instead_of_staring_at_a_pillar() {
        let roster = combat_builds();
        let mut b = Battle::new(1, vec![roster[0].clone(), roster[1].clone()], 91);
        // Opposite sides of the 2.8 x 2.75 central pillar on map 1.
        b.bots[0].x = -7.5;
        b.bots[0].z = 0.;
        b.bots[1].x = -0.5;
        b.bots[1].z = 0.;
        let mut saw_los = false;
        let mut min_d = f32::MAX;
        for t in 0..1500 {
            b.advance(None);
            if b.outcome.is_some() {
                break;
            }
            if t > 120 {
                let a = b.bots[0].pos();
                let c = b.bots[1].pos();
                if arena::clear(1, a, c) {
                    saw_los = true;
                }
                min_d = min_d.min((a[0] - c[0]).hypot(a[2] - c[2]));
            }
        }
        assert!(saw_los, "both bots must flank the pillar and regain sight");
        assert!(min_d < 9., "bots should close around the cover, got {min_d}");
    }
    #[test]
    fn harbor_bot_finds_a_firing_lane_around_two_rows_of_boxes() {
        for side in [-1.,1.] {
            let mut b = Battle::new(1,vec![Design::default();2],91);
            (b.bots[0].x,b.bots[0].z) = (9.*side,-3.);
            (b.bots[1].x,b.bots[1].z) = (-9.*side,3.);
            assert!(!arena::clear(b.cover.layout(1),b.bots[0].pos(),b.bots[1].pos()));
            assert!((0..180).any(|_| {
                b.advance(Some(Cmd::default()));
                arena::clear(b.cover.layout(1),b.bots[0].pos(),b.bots[1].pos())
            }));
        }
    }
    #[test]
    fn flyby_detects_only_new_segments_passing_close_to_the_listener() {
        let mut path = FlightPath::new([-2.,1.,0.]);
        path.push([-1.,1.,0.]);
        let ear = [0.,1.,0.75];
        assert!(!path.passed_near(ear,1));
        path.push([1.,1.,0.]);
        assert!(path.passed_near(ear,1));
        assert!(!path.passed_near([0.,1.,4.],1));
        path.push([2.,1.,0.]);
        assert!(!path.passed_near(ear,1));
        assert!(path.passed_near(ear,2));
    }
    #[test]
    fn spectator_camera_input_does_not_change_ai_combat() {
        let roster = combat_builds();
        let matchup = vec![roster[0].clone(), roster[1].clone()];
        let mut ordinary = Battle::new(0, matchup.clone(), 17);
        let mut watched = Battle::new(0, matchup, 17);
        watched.spectate = true;
        for _ in 0..900 {
            ordinary.advance(None);
            watched.advance(Some(Cmd { shoot: true, ..Cmd::default() }));
            assert_eq!(ordinary.bank, watched.bank);
            for (a, b) in ordinary.bots.iter().zip(&watched.bots) {
                assert_eq!((a.pos(), a.hp, a.act, a.cd), (b.pos(), b.hp, b.act, b.cd));
            }
        }
    }
    fn duel() -> Battle {
        let mut b = Battle::new(0, vec![Design::default(); 4], 7);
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
    fn rally_applies_to_self_and_visible_wingman_only() {
        let mut b = duel();
        b.bots[0].d.parts[3] = 1;
        b.fire(0, true);
        for (i, bot) in b.bots.iter().enumerate() {
            assert_eq!(bot.rally > 0., i < 2);
        }
        let hp = b.bots[2].hp;
        b.hit(1, 2, 100., 100);
        assert_eq!(hp - b.bots[2].hp, 123);
        for (map, x, z1, z2) in [(0, 0., -4., 4.), (1, -4., -2., 2.)] {
            let mut b = duel();
            b.map = map;
            b.bots[0].x = x;
            b.bots[0].z = z1;
            b.bots[1].x = x;
            b.bots[1].z = z2;
            b.bots[0].d.parts[3] = 1;
            b.fire(0, true);
            assert_eq!(b.bots[1].rally, 0.);
        }
    }
    #[test]
    fn breach_reserves_one_followup_for_the_marking_team() {
        let mut damage=[0;2];
        for exploit in [false,true] {
            let mut b=duel(); b.drill=true;
            b.bots[0].d.parts[3]=3; b.fire(0,true);
            for _ in 0..24 {b.advance(Some(Cmd::default()));}
            assert!(b.bots[2].breach>2.);
            assert_eq!(b.bots[2].slow,0.);
            if !exploit { b.bots[2].breach=0.; }
            let hp=b.bots[2].hp;
            assert!(b.hit(1,2,100.,300));
            damage[exploit as usize]=hp-b.bots[2].hp;
            assert_eq!(b.bots[2].breach,0.);
        }
        assert!(damage[1] as f32 >= damage[0] as f32 * 1.48);
    }
    #[test]
    fn guard_has_a_facing_and_downed_targets_ignore_damage() {
        let mut b = duel();
        b.bots[0].guard = true;
        let hp = b.bots[0].hp;
        b.bots[0].yaw = 0.;
        b.hit(2, 0, 70., 1);
        assert_eq!(b.fx.last().unwrap().kind, ImpactKind::Block);
        assert_eq!(b.bots[0].act, Action::Idle);
        assert!(b.bots[0].guard);
        let front = hp - b.bots[0].hp;
        let hp = b.bots[0].hp;
        b.bots[0].yaw = std::f32::consts::PI;
        b.bots[0].combo = 0;
        b.hit(2, 0, 70., 2);
        assert_eq!(b.fx.last().unwrap().kind, ImpactKind::Hit);
        assert_eq!(b.bots[0].act, Action::Stagger);
        assert!(hp - b.bots[0].hp > front * 5);
        b.bots[0].act = Action::Down;
        let old = b.bots[2].contribution;
        assert!(!b.hit(2, 0, 400., 3));
        assert_eq!(old, b.bots[2].contribution);
    }
    #[test]
    fn sustained_guard_spends_fuel_and_requires_release_after_a_break() {
        let guard = Cmd { guard: true, shoot: true, ..Cmd::default() };
        for (core, first, last) in [(0, 99, 101), (2, 125, 127), (5, 159, 161)] {
            let mut b = duel();
            b.drill = true;
            let u = &mut b.bots[0];
            u.d.parts[0] = core;
            u.fuel = 80.;
            let mut broke = None;
            for n in 1..=last {
                b.advance(Some(guard));
                if b.bots[0].act == Action::GuardBreak {
                    broke = Some(n);
                    break;
                }
                assert!(b.bots[0].guard);
            }
            assert!((first..=last).contains(&broke.unwrap()));
            assert!(b.shots.is_empty(), "guard and fire must not coexist");
            assert_eq!(b.bots[0].fuel, 0.);
            for _ in 0..150 {
                b.advance(Some(Cmd { shoot: false, ..guard }));
                assert!(!b.bots[0].guard);
            }
            assert_eq!(b.bots[0].fuel, b.bots[0].d.p(2).n("tank"));
            b.advance(Some(Cmd::default()));
            b.advance(Some(guard));
            assert!(b.bots[0].guard);
        }
    }
    #[test]
    fn guard_reserve_must_cover_the_entire_impact_and_recharge_waits_until_release() {
        let guard = Cmd { guard: true, ..Cmd::default() };
        let mut b = duel();
        b.drill = true;
        for _ in 0..15 {
            b.advance(Some(guard));
        }
        let remaining = b.bots[0].fuel;
        for _ in 0..18 {
            b.advance(Some(Cmd::default()));
            assert_eq!(b.bots[0].fuel, remaining);
        }
        b.advance(Some(Cmd::default()));
        b.advance(Some(Cmd::default()));
        assert!(b.bots[0].fuel > remaining);

        for _ in 0..13 {
            b.advance(Some(guard));
        }
        let fuel = b.bots[0].fuel;
        assert!(!b.hit(2, 0, 20., 1));
        assert!(b.bots[0].guard && b.bots[0].fuel < fuel);
        b.bots[0].fuel = 10.;
        let hp = b.bots[0].hp;
        assert!(b.hit_direct(2, 0, MELEE[2].damage, 2, Some(&MELEE[2])));
        assert!(hp - b.bots[0].hp > 60);
        assert_eq!(b.bots[0].act, Action::Down);
        assert_eq!(b.fx.last().unwrap().kind, ImpactKind::GuardBreak);
        b.advance(Some(Cmd { step: true, burst: true, shoot: true, ..guard }));
        assert_eq!(b.bots[0].act, Action::Down);
        assert!(!b.bots[0].can_cast());
    }
    #[test]
    fn core_roles_change_defense_mobility_and_fire_without_awakening() {
        let mut block = [0; 3];
        let mut block_cost = [0.; 3];
        let mut step = [0.; 3];
        let mut recovery = [0.; 3];
        for (i, core) in [0, 2, 5].into_iter().enumerate() {
            let mut b = duel();
            b.drill = true;
            b.bots[0].d.parts[0] = core;
            let hp = b.bots[0].hp;
            let fuel = b.bots[0].fuel;
            b.bots[0].guard = true;
            assert!(!b.hit(2, 0, 70., 1));
            block[i] = hp - b.bots[0].hp;
            block_cost[i] = fuel - b.bots[0].fuel;
            let fuel = b.bots[0].fuel;
            b.advance(Some(Cmd { x: 1., step: true, ..Cmd::default() }));
            step[i] = fuel - b.bots[0].fuel;
            b.fire(0, true);
            recovery[i] = b.bots[0].hold;
        }
        assert!(block[0] > block[1] && block[1] > 0 && block[2] == 0);
        assert!(block_cost[0] > block_cost[1] && block_cost[1] > block_cost[2]);
        assert_eq!(step, [15., 18., 22.]);
        assert!(recovery[1] < recovery[0] && recovery[1] < recovery[2]);
    }
    #[test]
    fn held_step_keeps_speed_and_spends_fuel_without_resetting_enemy_aim() {
        let mut tapped = duel();
        tapped.drill = true;
        let mut held = duel();
        held.drill = true;
        let start = held.bots[0].pos();
        let input = Cmd { x: 1., ..Cmd::default() };
        for battle in [&mut tapped, &mut held] {
            battle.advance(Some(Cmd { step: true, ..input }));
        }
        let initial_fuel = held.bots[0].fuel;
        let keep_held = Cmd { step_held: true, ..input };
        for _ in 1..24 {
            tapped.advance(Some(input));
            held.advance(Some(keep_held));
        }
        let distance = |b: &Battle| (b.bots[0].x - start[0]).hypot(b.bots[0].z - start[2]);
        assert_eq!(tapped.bots[0].act, Action::Idle);
        assert_eq!(held.bots[0].act, Action::Step);
        assert!(distance(&held) > distance(&tapped));
        assert!(held.bots[0].fuel < initial_fuel && tapped.bots[0].fuel >= initial_fuel);
        assert_eq!(held.bots[0].aim_gen, 1);
        eprintln!("tap: {:.2}H / {:.2} fuel; hold: {:.2}H / {:.2} fuel",
            distance(&tapped), tapped.bots[0].fuel, distance(&held), held.bots[0].fuel);

        held.advance(Some(input));
        assert_eq!(held.bots[0].act, Action::Idle);
        held.advance(Some(Cmd { step: true, ..input }));
        assert_eq!(held.bots[0].act, Action::Step);
        for _ in 0..120 {
            held.advance(Some(keep_held));
            if held.bots[0].hot {
                break;
            }
        }
        assert!(held.bots[0].hot);
        assert_eq!(held.bots[0].fuel, 0.);
        for _ in 0..120 {
            held.advance(Some(keep_held));
            assert_ne!(held.bots[0].act, Action::Step);
        }
        assert!(!held.bots[0].hot);
    }

    #[test]
    fn heavy_guard_sets_up_one_counter_volley() {
        let mut b = duel();
        b.drill = true;
        b.bots[0].d.parts[0] = 5;
        b.bots[0].guard = true;
        b.bots[0].fuel = 80.;
        assert!(!b.hit(2, 0, 55., 1));
        assert!((b.bots[0].counter - 0.85).abs() < 1e-3);
        let base = b.bots[0].d.p(3).n("damage");
        b.advance(Some(Cmd { shoot: true, ..Cmd::default() }));
        assert_eq!(b.bots[0].counter, 0.);
        assert!((b.shots.iter().map(|s| s.damage).sum::<f32>() - base * 1.3).abs() < 0.01);
        b.shots.clear();
        b.fire(0, false);
        assert!((b.shots.iter().map(|s| s.damage).sum::<f32>() - base).abs() < 0.01);
    }
    #[test]
    fn confirmed_melee_links_held_or_buffered_inputs_and_finishes_with_a_heavier_hit() {
        for held in [false, true] {
            let mut b = duel();
            b.drill = true;
            let mut hits = Vec::new();
            for frame in 1..=43 {
                let hp = b.bots[2].hp;
                b.advance(Some(Cmd {
                    melee: held || matches!(frame, 1 | 4 | 14),
                    ..Cmd::default()
                }));
                if b.bots[2].hp < hp {
                    assert_eq!(b.bots[2].act, if b.bots[0].melee_step==2 {Action::Down} else {Action::Stagger});
                    hits.push((b.bots[0].melee_step, hp - b.bots[2].hp, b.bots[2].vz));
                }
            }
            assert_eq!(hits.iter().map(|h| h.0).collect::<Vec<_>>(), [0, 1, 2]);
            assert!(hits[2].1 > hits[0].1 && hits[2].1 > hits[1].1);
            assert!(hits[1].2 > hits[0].2);
        }
    }
    #[test]
    fn finisher_launches_even_on_guard_break_and_denies_followups_until_escape() {
        for guard in [false, true] {
            let mut b = duel();
            b.drill = true;
            b.bots[0].z = -2.;
            b.bots[2].z = b.bots[0].z + MELEE[2].reach - 0.02;
            b.bots[2].yaw = std::f32::consts::PI;
            b.bots[2].guard = guard;
            b.bots[2].fuel = 10.;
            assert!(b.hit_direct(0, 2, MELEE[2].damage, 1, Some(&MELEE[2])));
            assert_eq!(b.bots[2].act, Action::Down);
            let hp=b.bots[2].hp;
            let mut jumped=false;
            for tick in 0..128 {
                if b.bots[2].protect<=0. && b.bots[2].recovery.is_none() {break;}
                assert!(!b.hit(0,2,90.,tick));
                b.advance(Some(Cmd::default()));
                jumped|=b.bots[2].recovery==Some(Recovery::Jumping) && b.bots[2].y>0.8;
            }
            let gap = dist(&b.bots[0], &b.bots[2]);
            assert!(jumped && gap>4., "guard={guard}: gap={gap:.3}");
            assert_eq!(b.bots[2].hp,hp);
            assert!(b.hit(0,2,20.,200));
        }
    }
    #[test]
    fn guard_whiff_and_incoming_hit_each_stop_melee_links() {
        let press = Cmd { melee: true, ..Cmd::default() };
        for whiff in [false, true] {
            let mut b = duel();
            b.drill = true;
            if whiff {
                b.bots[2].z = 4.;
            }
            for frame in 1..=22 {
                b.advance(Some(press));
                if !whiff && frame == 7 {
                    assert!(b.bots[0].confirmed);
                    assert!(b.hit(3, 0, 45., 301));
                }
                assert_eq!(b.bots[0].melee_step, 0);
            }
        }
        let mut b = duel();
        b.drill = true;
        b.bots[2].target = 0;
        b.strike(2);
        for _ in 0..MELEE[0].hit {
            b.advance(Some(Cmd { guard: true, ..Cmd::default() }));
        }
        assert_eq!(b.fx.last().unwrap().kind, ImpactKind::Parry);
        assert!(!b.bots[2].confirmed);
        // Holding guard past the tap window returns to ordinary chip block.
        for _ in 0..20 {
            b.advance(Some(Cmd { guard: true, ..Cmd::default() }));
        }
        b.strike(2);
        for _ in 0..MELEE[0].hit {
            b.advance(Some(Cmd { guard: true, ..Cmd::default() }));
        }
        assert_eq!(b.fx.last().unwrap().kind, ImpactKind::Block);
    }
    #[test]
    fn melee_breaks_boost_and_blocks_player_actions_until_recovery() {
        let mut b = duel();
        b.drill = true;
        let player = &mut b.bots[0];
        player.act = Action::Dash;
        player.hold = 0.30;
        player.vx = 8.;
        player.y = 0.02;
        player.vy = -2.;
        player.meter = 100.;
        assert!(b.hit(2, 0, 70., 1));

        let pressed = Cmd {
            x: 1.,
            jump: true,
            rise: true,
            step: true,
            guard: true,
            shoot: true,
            melee: true,
            skill: true,
            burst: true,
            ..Cmd::default()
        };
        let yaw = b.bots[0].yaw;
        for _ in 0..13 {
            b.advance(Some(pressed));
            let player = &b.bots[0];
            assert_eq!(player.act, Action::Stagger);
            assert_eq!(player.yaw, yaw);
            assert_eq!(player.meter, 100.);
            assert_eq!(player.aim_gen, 0);
            assert!(!player.guard && !player.can_cast());
            assert!(b.shots.is_empty() && b.casts.is_empty());
        }
        assert!(b.bots[0].z < -0.22);
        assert_eq!(b.bots[0].y, 0.);
        // Lighter armour extends stagger slightly; wait for recovery before stepping.
        for _ in 0..8 {
            b.advance(Some(Cmd::default()));
            if b.bots[0].act != Action::Stagger {
                break;
            }
        }
        b.advance(Some(pressed));
        assert_eq!(b.bots[0].act, Action::Step);
        assert!(b.bots[0].burst > 0.);
        assert!(b.bots[0].reaction.is_none());
    }
    fn mixed_duel() -> Battle {
        let p = combat_builds();
        let mut b = Battle::new(0, vec![p[0].clone(), p[2].clone(), p[1].clone(), p[0].clone()], 7);
        for (i, a) in b.bots.iter_mut().enumerate() {
            a.x = 0.;
            a.z = if i < 2 { 0. } else { 1.3 };
            a.y = 0.;
            a.target = if i < 2 { 2 } else { 1 };
        }
        b
    }
    #[test]
    fn burst_kind_follows_core_archetype() {
        use crate::parts::{BurstKind, Design};
        let expected = [
            BurstKind::Mobility,
            BurstKind::Mobility,
            BurstKind::Shooting,
            BurstKind::Shooting,
            BurstKind::Raging,
            BurstKind::Raging,
        ];
        for core in 0..6u8 {
            assert_eq!(
                Design::from_code(core as usize * 6usize.pow(4)).burst_kind(),
                expected[core as usize]
            );
        }
    }
    #[test]
    fn burst_deals_more_damage_and_stops_meter_gain_while_active() {
        let mut b = mixed_duel();
        b.drill = true;
        b.bots[2].burst = 6.;
        b.bots[0].burst = 6.;
        let hp = b.bots[0].hp;
        assert!(b.hit(2, 0, 100., 1));
        // 100 × 觉醒火力 × 机动型觉醒受击倍率 × 装甲减免。
        let armor = b.bots[0].d.p(0).n("armor");
        let expected = (100. * 1.40 * 0.77 * (1. - armor / 100.)).round() as i32;
        assert_eq!(hp - b.bots[0].hp, expected);
        assert_eq!(b.bots[0].meter, 0.);
        assert_eq!(b.bots[2].meter, 0.);
    }
    #[test]
    fn raging_burst_reduces_damage_and_keeps_the_attack_action() {
        let mut b = mixed_duel();
        b.drill = true;
        let victim = &mut b.bots[1];
        victim.d.parts[0] = 5;
        victim.burst = 6.;
        victim.act = Action::Main;
        victim.hold = 0.4;
        victim.windup = Some((77, 1));
        let hp = victim.hp;
        assert!(b.hit(2, 1, 100., 2));
        // 霸体觉醒减伤 42%，再叠重型舱装甲。
        let armor = b.bots[1].d.p(0).n("armor");
        let expected = (100. * 0.58 * (1. - armor / 100.)).round() as i32;
        assert_eq!(hp - b.bots[1].hp, expected);
        assert_eq!(b.bots[1].act, Action::Main);
        assert!(b.bots[1].reaction.is_none());
        assert_eq!(b.bots[1].windup, Some((77, 1)));
        // 未开觉醒的同装甲机体吃满僵直。
        let mut plain = mixed_duel();
        plain.drill = true;
        plain.bots[1].d.parts[0] = 5;
        plain.bots[1].act = Action::Main;
        plain.bots[1].hold = 0.4;
        assert!(plain.hit(2, 1, 100., 3));
        assert_eq!(plain.bots[1].act, Action::Stagger);
    }
    #[test]
    fn shooting_burst_recharges_main_and_sub_cooldowns_faster() {
        let mut b = mixed_duel();
        b.drill = true;
        b.bots[2].burst = 6.;
        b.bots[2].cd = [1.; 4];
        b.advance(Some(Cmd::default()));
        assert!((b.bots[2].cd[0] - (1. - 1.80 * DT)).abs() < 1e-5);
        assert!((b.bots[2].cd[1] - (1. - 1.80 * DT)).abs() < 1e-5);
        // 近战与大招冷却不吃射击觉醒。
        assert!((b.bots[2].cd[2] - (1. - DT)).abs() < 1e-5);
        assert!((b.bots[2].cd[3] - (1. - DT)).abs() < 1e-5);
    }
    #[test]
    fn mobility_burst_makes_steps_cheaper_and_faster() {
        let run = |burst: bool| {
            let mut b = mixed_duel();
            b.drill = true;
            if burst {
                b.bots[0].burst = 6.;
            }
            let fuel = b.bots[0].fuel;
            let x = b.bots[0].x;
            b.advance(Some(Cmd {
                x: 1.,
                step: true,
                ..Cmd::default()
            }));
            for _ in 0..8 {
                b.advance(Some(Cmd::default()));
            }
            (fuel - b.bots[0].fuel, (b.bots[0].x - x).abs())
        };
        let (cost, moved) = run(false);
        let (fast_cost, fast_moved) = run(true);
        assert!((cost - 15.).abs() < 1e-3);
        assert!((fast_cost / cost - 0.55).abs() < 1e-3);
        assert!((1.30..=1.42).contains(&(fast_moved / moved)), "{moved} → {fast_moved}");
    }
    #[test]
    fn incoming_hits_cancel_windups_but_leave_fired_rounds() {
        let mut b = duel();
        b.bots[0].z = -5.;
        b.bots[0].d.parts[3] = 0;
        b.fire(0, false);
        b.projectiles();
        b.fire(0, true);
        b.special(0);
        assert_eq!(b.shots.len(), 2);
        assert_eq!(b.casts.len(), 1);

        let pos = b.bots[0].pos();
        assert!(b.hit_at(2, 0, 25., 1, pos, [0., 0., -1.], false));
        b.advance_casts();
        assert!(b.casts.is_empty());
        assert_eq!(b.shots.len(), 1);
        assert!(b.shots[0].age > 0. && !b.shots[0].alt);
        for id in 2..=4 {
            assert!(b.hit_at(2, 0, 25., id, pos, [0., 0., -1.], false));
        }
        assert_eq!(b.bots[0].act, Action::Down);
        assert!(!b.hit(2, 0, 70., 5));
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
        for k in 0..7 {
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
    #[test]
    fn practice_targets_stand_still_and_ignore_damage_and_time_limit() {
        let roster = combat_builds();
        let mut b = Battle::training(0, roster, 7);
        let spots: Vec<[f32; 3]> = b.bots[1..].iter().map(|bot| bot.pos()).collect();
        let hp: Vec<i32> = b.bots[1..].iter().map(|bot| bot.hp).collect();
        for _ in 0..MAX_TICKS + 1 {
            b.advance(Some(Cmd::default()));
        }
        assert_eq!(b.tick, MAX_TICKS + 1);
        assert_eq!(b.outcome, None);
        for (i, bot) in b.bots[1..].iter().enumerate() {
            assert_eq!(bot.pos(), spots[i]);
            assert_eq!(bot.hp, hp[i]);
        }
        // Hits play feedback but never damage or destroy the targets.
        assert!(b.hit(0, 1, 999., 1));
        assert!(b.hit(0, 2, 999., 2));
        assert_eq!(b.bots[1].hp, hp[0]);
        assert_eq!(b.bots[2].hp, hp[1]);
        assert_eq!(b.outcome, None);
    }
}
