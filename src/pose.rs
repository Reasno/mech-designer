use mech_designer::sim::{Bot, MELEE};
use std::{collections::BTreeMap, sync::LazyLock};

#[derive(serde::Deserialize)]
pub struct JointSockets {
    pub cores: [[[f32; 3]; 2]; 6],
    pub bases: [[[f32; 3]; 3]; 6],
}
pub static SOCKETS: LazyLock<JointSockets> =
    LazyLock::new(|| serde_json::from_str(include_str!("../assets/data/joints.json")).unwrap());

pub fn leg_sockets(base: usize, side: usize) -> [[f32; 3]; 3] {
    let sign = if side == 0 { -1. } else { 1. };
    SOCKETS.bases[base].map(|[x, y, z]| {
        let stagger = if base == 3 {
            sign * 0.056 * (1. - z / 0.46).max(0.)
        } else {
            0.
        };
        [sign * x, z, -y - stagger]
    })
}

#[derive(Clone, Copy, Default)]
pub struct Pose {
    pub pitch: f32,
    pub twist: f32,
    pub lift: f32,
    pub hips: [f32; 2],
    pub knees: [f32; 2],
    pub ankles: [f32; 2],
    pub shoulders: [f32; 2],
    pub elbows: [f32; 2],
    pub pod: f32,
    pub fall: f32,
}

impl Pose {
    fn reach(&mut self, side: usize, angle: f32, elbow: f32) {
        self.shoulders[side] = angle - elbow;
        self.elbows[side] = elbow;
    }

    /// Solve the position of the ankle in the plane of the authored knee hinge.
    /// Return angles relative to the model's rest pose, including the digitigrade legs.
    fn foot(&mut self, base: usize, side: usize, travel: f32, clearance: f32, toe: f32) {
        let [hip, knee, ankle] = leg_sockets(base, side);
        let (uy, uz) = (knee[1] - hip[1], knee[2] - hip[2]);
        let (ly, lz) = (ankle[1] - knee[1], ankle[2] - knee[2]);
        let a = uy.hypot(uz);
        let b = ly.hypot(lz);
        let rest_upper = (-uz).atan2(-uy);
        let rest_lower = (-lz).atan2(-ly);
        let y = ankle[1] - hip[1] + clearance - self.lift;
        let z = ankle[2] - hip[2] + travel;
        let d = y.hypot(z).clamp((a - b).abs() + 0.00001, a + b);
        let bend = ((d * d - a * a - b * b) / (2. * a * b))
            .clamp(-1., 1.)
            .acos();
        let upper = (-z).atan2(-y) - (b * bend.sin()).atan2(a + b * bend.cos());
        self.hips[side] = upper - rest_upper;
        self.knees[side] = bend - (rest_lower - rest_upper);
        self.ankles[side] = toe - self.hips[side] - self.knees[side];
    }
}

static CLIPS: LazyLock<BTreeMap<String, Vec<[f32; 6]>>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../assets/data/motion.json")).unwrap());

#[derive(Clone, Copy)]
pub enum Victory {
    Light,
    Line,
    Heavy,
    Hover,
}

impl Victory {
    pub fn for_bot(bot: &Bot) -> Self {
        match (bot.d.parts[0], bot.d.parts[1]) {
            (_, 5) => Self::Hover,
            (5, _) | (_, 4) => Self::Heavy,
            (0 | 1, _) => Self::Light,
            _ => Self::Line,
        }
    }

    pub fn pose(self, base: usize, t: f32) -> Pose {
        // tick, chest pitch and turn, compression, both forearm angles and
        // elbow angles, then shoulder pod elevation.
        let keys: [[f32; 9]; 5] = match self {
            Self::Light => [
                [0., 0.21, -0.42, -0.075, 0.13, -0.28, -0.58, -0.41, 0.],
                [18., 0.29, -0.60, -0.12, 0.32, -0.40, -0.85, -0.59, 0.],
                [38., -0.20, 0.18, -0.018, -2.60, -0.39, 0.28, -0.34, -0.20],
                [62., -0.10, 0.35, -0.039, -2.33, -0.68, 0.13, -0.27, -0.10],
                [94., -0.08, 0.25, -0.04, -2.26, -0.58, 0.09, -0.24, -0.06],
            ],
            Self::Line => [
                [0., 0.19, 0.28, -0.055, -0.63, -0.56, 0.26, -0.29, 0.],
                [23., 0.32, -0.39, -0.10, -0.74, -0.51, 0.35, -0.21, 0.],
                [45., -0.14, 0.29, -0.045, -1.79, -0.76, -2.15, -1.11, -0.20],
                [64., -0.06, 0.35, -0.058, -1.40, -0.67, -1.86, -1.10, -0.16],
                [95., -0.08, 0.30, -0.060, -1.20, -0.56, -1.71, -1.02, -0.13],
            ],
            Self::Heavy => [
                [0., 0.16, -0.32, -0.039, 0.05, -0.25, 0.06, -0.20, 0.],
                [24., 0.26, -0.47, -0.086, 0.26, -0.42, 0.15, -0.34, 0.13],
                [50., -0.26, 0.19, -0.025, -2.70, -0.84, -1.12, -0.51, -0.69],
                [68., -0.14, 0.32, -0.049, -2.25, -0.75, -0.92, -0.47, -0.47],
                [98., -0.14, 0.33, -0.052, -2.17, -0.68, -0.84, -0.44, -0.43],
            ],
            Self::Hover => [
                [0., 0.19, -0.38, -0.016, -0.25, -0.38, 0.16, -0.25, 0.],
                [20., 0.23, -0.66, -0.041, 0.10, -0.40, 0.18, -0.36, 0.],
                [52., -0.20, 0.39, 0.24, -1.68, -0.68, -2.17, -0.50, -0.30],
                [72., -0.08, 0.29, 0.17, -1.10, -0.70, -1.66, -0.54, -0.22],
                [99., -0.11, 0.18, 0.18, -1.02, -0.62, -1.48, -0.50, -0.20],
            ],
        };
        let i = keys.partition_point(|k| k[0] < t).clamp(1, keys.len() - 1);
        let (a, b) = (keys[i - 1], keys[i]);
        let u = smooth((t - a[0]) / (b[0] - a[0]));
        let [_, pitch, twist, lift, left, left_elbow, right, right_elbow, pod] =
            std::array::from_fn(|k| a[k] + u * (b[k] - a[k]));
        let mut p = Pose { pitch, twist, lift, pod, ..Pose::default() };
        p.reach(0, left, left_elbow);
        p.reach(1, right, right_elbow);
        if base < 4 {
            let step = smooth((t - 4.) / 16.);
            let front = if matches!(self, Self::Line) { 1 } else { 0 };
            let stride = if matches!(self, Self::Heavy) { 0.10 } else { 0.155 };
            p.foot(base, front, 0.02 + stride * step, 0.075 * (std::f32::consts::PI * step).sin(), 0.);
            p.foot(base, front ^ 1, -0.08, 0., 0.);
        }
        p
    }
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
fn sample(name: &str, phase: f32) -> [f32; 5] {
    let clip = &CLIPS[name];
    let t = phase.clamp(0., 1.);
    let i = clip.partition_point(|p| p[0] < t).clamp(1, clip.len() - 1);
    let a = clip[i - 1];
    let b = clip[i];
    let u = (t - a[0]) / (b[0] - a[0]);
    std::array::from_fn(|k| a[k + 1] + (b[k + 1] - a[k + 1]) * u)
}

fn react(keys: [f32; 5]) -> Pose {
    let [pitch, lift, left, right, arm] = keys;
    let mut p = Pose {
        pitch,
        lift,
        hips: [left, right],
        pod: arm * 0.16,
        ..Pose::default()
    };
    p.reach(0, arm, -arm.abs() * 0.33);
    p.reach(1, -arm * 0.34, -arm.abs() * 0.26);
    p
}

pub fn recoil(base: usize, keys: [f32; 5]) -> Pose {
    let mut p = react(keys);
    if base < 4 {
        for side in 0..2 {
            p.foot(base, side, -0.24 * keys[2 + side], 0., 0.);
        }
    }
    p
}

pub fn battle(u: &Bot, clip: &str, t: f32, alpha: f32) -> Pose {
    let t = t.clamp(0., 1.);
    let mut p = react(sample(if matches!(clip, "shoulder" | "shoulder_charge") { "dash" } else { clip }, t));
    let base = u.d.parts[1] as usize;
    let biped = base < 4;
    match clip {
        "walk" => {
            let speed = u.vx.hypot(u.vz);
            let strength = ((speed - 0.1) / 2.4).clamp(0., 1.);
            let heading = (u.vx * u.yaw.sin() + u.vz * u.yaw.cos()) / speed.max(0.1);
            let phase =
                (u.phase + speed * mech_designer::sim::DT * 4. * alpha) / std::f32::consts::TAU;
            if base<=1 {
                p=Pose::default();
                p.pitch=heading*strength*if base==1 {0.14} else {0.075};
                p.lift=-0.018*strength;
                for side in 0..2 {
                    let sign=if side==0 {1.} else {-1.};
                    p.foot(base,side,sign*0.042*strength,0.,0.);
                }
            } else if biped {
                let wave = (phase * std::f32::consts::TAU).sin();
                p.lift = (-0.035 + 0.010 * wave.abs()) * strength;
                p.pitch = 0.095 * heading * strength;
                p.twist = 0.075 * wave * strength;
                for side in 0..2 {
                    let step = (phase + side as f32 * 0.5).fract();
                    // Longer stance: slide the ankle back as the chassis moves forward.
                    let swing = step > 0.58;
                    let s = if swing {
                        (step - 0.58) / 0.42
                    } else {
                        step / 0.58
                    };
                    let progress = if swing {
                        -1. + 2. * s * s * (3. - 2. * s)
                    } else {
                        1. - 2. * s
                    };
                    let clearance = if swing {
                        (s * std::f32::consts::PI).sin()
                    } else {
                        0.
                    };
                    let travel = (0.15 * heading * progress
                        + 0.054 * (1. - heading.abs()) * progress)
                        * strength;
                    p.foot(
                        base,
                        side,
                        travel,
                        0.087 * clearance * strength,
                        0.13 * clearance * progress * strength,
                    );
                    p.reach(
                        side,
                        0.21 * progress * heading * strength,
                        -0.19 * clearance * strength,
                    );
                }
            } else {
                p = Pose {
                    pitch: 0.06 * heading * strength,
                    ..Pose::default()
                };
            }
        }
        "land" => {
            let load = (1. - t).powi(2);
            p.lift = if biped { -0.078 } else { -0.018 } * load;
            p.reach(0, 0.18 * load, -0.18 * load);
            p.reach(1, 0.23 * load, -0.24 * load);
            if biped {
                p.foot(base, 0, 0.065 * load, 0., 0.);
                p.foot(base, 1, -0.047 * load, 0., 0.);
            }
        }
        "guard" => {
            p.reach(0, -0.52 * t, -0.38 * t);
            p.reach(1, -0.72 * t, -0.52 * t);
            if biped {
                p.foot(base, 0, 0.07 * t, 0., 0.);
                p.foot(base, 1, -0.07 * t, 0., 0.);
            }
        }
        "fire" => {
            let kick = (1. - t).powi(3);
            p.reach(0, -0.48 * (1. - t) - 0.14 * kick, -0.38 * (1. - t));
            p.reach(1, -0.23 * (1. - t), -0.24 * kick);
            p.pod = -0.14 * kick;
        }
        "shoulder" | "shoulder_charge" => {
            let strike = if clip == "shoulder_charge" {
                p.pitch += if u.diving() { 0.45 } else { 0.18 };
                0.85
            } else {
                let impact = MELEE[u.melee_step as usize].hit as f32 / MELEE[u.melee_step as usize].end as f32;
                if t < impact { t / impact } else { ((1. - t) / (1. - impact)).powi(2) }
            };
            p.twist = 0.72 * strike;
            p.reach(1, -0.93 * strike, -0.72 * strike);
            p.reach(0, 0.30 * strike, -0.43 * strike);
        }
        "melee" | "melee_return" | "melee_finish" => {
            let step = u.melee_step as usize;
            let impact = MELEE[step].hit as f32 / MELEE[step].end as f32;
            let contact = if t < impact {
                (t / impact).powi(3)
            } else {
                ((1. - t) / (1. - impact)).powi(2)
            };
            let wind = if t < impact {
                1. - (t / impact).powi(3)
            } else {
                0.
            };
            let sign = if step == 1 { -1. } else { 1. };
            p.twist = sign * (0.40 * contact - 0.18 * wind);
            p.reach(
                0,
                p.shoulders[0] + p.elbows[0] - 0.18 * contact,
                -0.48 * wind - 0.09 * contact,
            );
            p.reach(
                1,
                0.25 * contact - 0.32 * wind,
                -0.40 * wind - 0.27 * contact,
            );
            if biped {
                let lead = usize::from(step == 1);
                p.lift = -0.035 * wind - 0.049 * contact;
                p.foot(base, lead, 0.14 * contact + 0.03 * wind, 0.036 * wind, 0.);
                p.foot(
                    base,
                    1 - lead,
                    -0.11 * contact - 0.04 * wind,
                    0.017 * contact,
                    0.10 * contact,
                );
            }
        }
        "jump" | "dash" | "return" | "down" => {
            if clip == "dash" && u.diving() {
                p.pitch += 0.45;
            }
            for side in 0..2 {
                p.knees[side] = 0.72 * (-p.hips[side]).max(0.) + 0.18 * p.hips[side].abs();
                p.ankles[side] = -0.3 * p.hips[side];
            }
            if clip == "down" {
                p.fall = p.pitch;
            }
        }
        _ => (),
    }
    p
}

pub fn shield_press(base: usize, age: f32) -> Pose {
    use mech_designer::sim::{SHIELD_CONTACT, SHIELD_RECOVERY};
    let at=SHIELD_CONTACT as f32;
    let reach=if age<at {(age/at).powi(2)} else {
        (1.-(age-at)/(SHIELD_RECOVERY as f32-at)).clamp(0.,1.).powi(2)
    };
    let mut p=Pose {pitch:0.08+0.19*reach,lift:-0.025, ..Pose::default()};
    for side in 0..2 {
        p.reach(side,-0.58-0.43*reach,-0.49+0.34*reach);
        if base<4 {p.foot(base,side,if side==0 {0.085+0.06*reach} else {-0.07},0.,0.);}
    }
    p
}

pub fn technique(cast: &mech_designer::sim::Cast, tick: u32, alpha: f32) -> Pose {
    let mut age = cast.age(tick) as f32 + alpha;
    if cast.channel && cast.complete() && age>=cast.final_age() as f32 {
        age=cast.final_age() as f32 + (age-cast.final_age() as f32)%12.;
    }
    let warm = (age / cast.delay as f32).clamp(0., 1.);
    let settle = (1. - (age - cast.final_age() as f32).max(0.) / 9.).clamp(0., 1.);
    let mut pose = sample("guard", warm).map(|x| x * settle);
    for (i, at) in mech_designer::sim::Cast::offsets(cast.kind)
        .iter()
        .enumerate()
    {
        let offset = age - (cast.delay + at) as f32;
        let weight = if offset < 0. {
            0.
        } else {
            (1. - offset / 8.).max(0.)
        };
        let key = match (cast.kind, i) {
            (0, 0) => [-0.10, -0.03, 0.15, 0.12, -0.35],
            (0, _) => [0.32, 0.04, 0.30, -0.22, -0.65],
            (1, 0) => [-0.09, 0.025, 0.32, -0.20, 0.14],
            (1, 1) => [0.12, 0.035, -0.15, -0.15, 0.34],
            (1, _) => [-0.16, 0.025, -0.20, 0.32, 0.14],
            (2, 0) => [-0.14, 0., 0.17, -0.15, 0.25],
            (2, _) => [-0.26, -0.04, 0.35, -0.08, 0.42],
            (3, 0) => [0.28, -0.065, 0.34, -0.04, -0.55],
            (3, _) => [0.40, -0.09, 0.38, 0.34, -0.62],
            (4, 0) => [-0.12, -0.025, 0.28, 0.18, -0.20],
            (4, _) => [-0.16, 0.035, -0.18, -0.16, 0.78],
            (5, 0) => [0.19, -0.075, 0.32, 0.18, -0.26],
            _ => [-0.20, 0.035, -0.15, -0.20, 0.45],
        };
        for (value, delta) in pose.iter_mut().zip(key) {
            *value += delta * weight;
        }
    }
    let mut p = react(pose);
    p.twist = -0.23 * pose[4];
    p.knees = [(-pose[1]).max(0.) * 4.; 2];
    p.ankles = p.knees.map(|a| -a * 0.65);
    p
}
