//! Short-lived ink, enamel and brass shapes. All timing comes from battle ticks.
use mech_designer::{
    flow::replay::ReplayFrame,
    sim::{Action, Battle, Bot, Cast, Impact, ImpactKind, Release, Shot, Trace},
};
use raylib_sys as r;
use std::f32::consts::{PI, TAU};
mod ordinary;
pub(crate) mod awakening;
type P = [f32; 3];
const IV: u32 = 0xffedc9;
const BR: u32 = 0xe0a166;
const INK: u32 = 0x294540;
fn team(t: usize) -> u32 {
    if t == 0 { 0x69e1c6 } else { 0xf79b81 }
}
fn pigment(k: u8, t: usize) -> u32 {
    if t == 0 {
        [0x8ff6dc, 0x96e4ff, 0x61dce9, 0xffa26d, 0x82e7b9, 0xcbb3ff][k as usize]
    } else {
        [0xffa385, 0xffb794, 0xff866f, 0xffb35f, 0xffad99, 0xf79abb][k as usize]
    }
}
fn add(a: P, b: P) -> P {
    std::array::from_fn(|i| a[i] + b[i])
}
fn sub(a: P, b: P) -> P {
    std::array::from_fn(|i| a[i] - b[i])
}
fn mul(a: P, k: f32) -> P {
    a.map(|x| x * k)
}
fn mix(a: P, b: P, k: f32) -> P {
    add(a, mul(sub(b, a), k))
}
fn cross(a: P, b: P) -> P {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn unit(a: P) -> P {
    mul(
        a,
        1. / a.iter().map(|x| x * x).sum::<f32>().sqrt().max(0.0001),
    )
}
fn polar(p: P, r: f32, a: f32, h: f32) -> P {
    add(p, [r * a.sin(), h, r * a.cos()])
}
struct Brush {
    eye: P,
    left: usize,
}
impl Brush {
    fn tri(&mut self, a: P, b: P, c: P, ink: u32, opacity: f32) {
        if self.left == 0 || opacity <= 0.006 {
            return;
        }
        self.left -= 1;
        unsafe {
            r::rlColor4ub(
                (ink >> 16) as u8,
                (ink >> 8) as u8,
                ink as u8,
                (255. * opacity.clamp(0., 1.)) as u8,
            );
            for p in [a, b, c] {
                r::rlTexCoord2f(0., 0.);
                r::rlVertex3f(p[0], p[1], p[2]);
            }
        }
    }
    fn ribbon(&mut self, a: P, b: P, wa: f32, wb: f32, c: u32, o: f32) {
        let n = unit(cross(sub(b, a), sub(self.eye, mix(a, b, 0.5))));
        let (l, m) = (mul(n, wa), mul(n, wb));
        self.tri(add(a, l), sub(a, l), add(b, m), c, o);
        self.tri(sub(a, l), sub(b, m), add(b, m), c, o);
    }
    fn arc(
        &mut self,
        p: P,
        radius: f32,
        width: f32,
        start: f32,
        span: f32,
        steps: usize,
        c: u32,
        o: f32,
    ) {
        for i in 0..steps {
            let t = i as f32 / steps as f32;
            let u = (i + 1) as f32 / steps as f32;
            let a = start + span * t;
            let b = start + span * u;
            self.tri(
                polar(p, radius, a, 0.),
                polar(p, radius - width, a, 0.),
                polar(p, radius, b, 0.),
                c,
                o,
            );
            self.tri(
                polar(p, radius, b, 0.),
                polar(p, radius - width, a, 0.),
                polar(p, radius - width, b, 0.),
                c,
                o,
            );
        }
    }
    fn seal(&mut self, p: P, size: f32, angle: f32, c: u32, o: f32) {
        let top = add(p, [0., size * 0.62, 0.]);
        for i in 0..4 {
            let a = angle + PI * 0.5 * i as f32;
            let b = a + PI * 0.5;
            self.tri(
                top,
                polar(p, size, a, 0.),
                polar(p, size, b, 0.),
                if i % 2 == 0 { c } else { IV },
                o,
            );
            self.tri(
                add(p, [0., -size * 0.55, 0.]),
                polar(p, size, b, 0.),
                polar(p, size, a, 0.),
                if i % 2 == 0 { BR } else { INK },
                o,
            );
        }
    }
    fn swallow(&mut self, p: P, s: f32, yaw: f32, c: u32, o: f32) {
        let tip = polar(p, s * 0.96, yaw, 0.);
        let body = polar(p, s * 0.27, yaw + PI, -s * 0.2);
        for side in [-1., 1.] {
            let wing = polar(p, s, yaw + side * 1.98, s * 0.26);
            let fold = polar(p, s * 0.52, yaw + side * 2.55, 0.);
            self.tri(tip, wing, fold, if side < 0. { IV } else { c }, o);
            self.tri(tip, fold, body, if side < 0. { c } else { BR }, o);
        }
    }
    fn cast(&mut self, c: &Cast, b: &Visuals<'_>, f: f32) {
        let age = (c.age(b.tick) as f32 + f).max(0.);
        let warm = (age / c.delay as f32).clamp(0., 1.);
        let t = ((age - c.final_age() as f32) / c.linger() as f32).clamp(0., 1.);
        let o = if c.complete() {
            (1. - t).sqrt()
        } else {
            0.38 + 0.54 * warm
        };
        let p = c.source;
        let col = pigment(c.kind, c.team);
        let yaw = c.yaw;
        let base = add(p, [0., -0.52, 0.]);
        if let Some((center,r))=c.field() {
            self.arc(center,r,0.07,0.,TAU,36,col,0.85);
            let beacon=add(center,[0.,0.34,0.]);
            self.seal(beacon,0.32,age*0.04,col,0.95);
            for i in 0..3 {
                self.arc(center,r-0.14,0.045,age*0.022+i as f32*TAU/3.,1.2,12,IV,0.75);
            }
        }
        if c.kind==2 && c.charge_ticks>0 && c.beats==0 {
            self.arc(p,0.25+0.48*c.charge_ticks as f32/42.,0.06,age*0.12,TAU,24,IV,0.92);
        }
        for at in c.beats_at().take(Cast::offsets(c.kind).len() - 1) {
            let u = ((b.tick - at) as f32 + f) / 11.;
            if u >= 1. {
                continue;
            }
            let flash = (1. - u).sqrt();
            match c.kind {
                0 => {
                    for j in 0..2 {
                        self.arc(add(base, [0., 0.34 + j as f32 * 0.19, 0.]),
                            c.radius * (0.76 + 0.24 * u) - j as f32 * 0.30,
                            0.08, yaw - 1.24, 2.48, 22, [IV, col][j], flash);
                    }
                }
                2 => {
                    self.ribbon(mix(p, c.end, 0.03), c.end, 0.055 * flash, 0.025 * flash, col, flash);
                    self.ribbon(mix(p, c.end, 0.03), c.end, 0.016, 0.008, IV, flash);
                }
                3 => {
                    let r = 0.27 + 1.18 * u;
                    self.arc(c.end, r, 0.10, yaw, TAU, 24, IV, flash);
                    self.seal(add(c.end, [0., 0.12, 0.]), 0.32 * flash, yaw, col, flash);
                }
                4 | 5 => {
                    let direction = if c.kind == 4 { 1. } else { -1. };
                    for j in 0..3 {
                        self.arc(add(base, [0., 0.13 + j as f32 * 0.20, 0.]),
                            0.6 + direction * (u - 0.5) * 0.54, 0.052, yaw + u,
                            TAU, 16, [col, IV, BR][j], flash);
                    }
                }
                1 if at==c.born+c.delay => {
                    for side in [-1.,1.] {
                        self.arc(p,0.55+u*0.65,0.045,yaw+side*1.35+u,0.85,9,IV,flash);
                    }
                }
                _ => {}
            }
        }
        if c.interrupted {
            return;
        }
        match c.kind {
            0 => {
                for j in 0..3 {
                    let r = if c.complete() {
                        c.radius * (0.64 + 0.36 * t) - j as f32 * 0.21
                    } else {
                        0.35 + warm * 0.38 + j as f32 * 0.09
                    };
                    let h = if c.complete() {
                        0.16 + j as f32 * 0.14
                    } else {
                        0.10 + j as f32 * 0.08
                    };
                    self.arc(
                        add(base, [0., h, 0.]),
                        r,
                        0.03 + 0.10 * o,
                        yaw - 1.24 + t * 0.18,
                        2.47 * (0.45 + 0.55 * warm),
                        23,
                        [col, IV, BR][j],
                        o,
                    );
                }
                for j in 0..7 {
                    let a = yaw - 1.2 + j as f32 * 0.40;
                    self.ribbon(
                        polar(base, 0.25, a, 0.15),
                        polar(base, if c.complete() { c.radius } else { 0.7 }, a, 0.36),
                        0.038 * o,
                        0.006,
                        BR,
                        0.65 * o,
                    );
                }
            }
            1 => {
                for j in c.beats..3 {
                    let side = j as f32 - 1.;
                    let a = yaw + side * (0.45 + 0.28 * warm);
                    let pos = polar(
                        p,
                        0.3 + 0.38 * warm,
                        a,
                        0.12 + side.abs() * 0.18,
                    );
                    self.swallow(pos, 0.23 + 0.07 * warm, a, col, o);
                    self.ribbon(polar(pos, 0.72, a + PI, -0.13), pos, 0.0, 0.035, col, o);
                }
                self.arc(
                    base,
                    0.62 + 0.35 * t,
                    0.05,
                    yaw + age * 0.025,
                    PI * 1.65,
                    18,
                    BR,
                    o,
                );
            }
            2 => {
                let dir = unit(sub(c.end, p));
                let side = unit(cross(dir, [0., 1., 0.]));
                let up = unit(cross(side, dir));
                let muzzle = add(p, mul(dir, 0.43));
                let end = c.end;
                if c.complete() {
                    let core=1.+0.8*c.charge_ticks as f32/42.;
                    self.ribbon(muzzle, end, 0.145 * o * core, 0.085 * o * core, col, 0.83 * o);
                    self.ribbon(muzzle, end, 0.045 * o, 0.028 * o, IV, o);
                    for strand in 0..2 {
                        for i in 0..28 {
                            let at = |i: usize| {
                                let u = i as f32 / 28.;
                                let a = u * TAU * 2.5 + t * 2. + strand as f32 * PI;
                                let r = 0.18 * (1. - 0.55 * u) * o;
                                add(
                                    mix(muzzle, end, u),
                                    add(mul(up, r * a.cos()), mul(side, r * a.sin())),
                                )
                            };
                            self.ribbon(
                                at(i),
                                at(i + 1),
                                0.014,
                                0.014,
                                if strand == 0 { BR } else { col },
                                o,
                            );
                        }
                    }
                } else {
                    self.ribbon(muzzle, end, 0.014, 0.010, col, o * 0.8);
                }
                for j in 0..3 {
                    let mid = add(muzzle, mul(dir, 0.15 + j as f32 * 0.23));
                    let r = (0.13 + 0.20 * warm) * (1. + t * 0.62);
                    for k in 0..14 {
                        let a = TAU * k as f32 / 14.;
                        let e = a + TAU / 14.;
                        let at =
                            |a: f32| add(mid, add(mul(side, r * a.cos()), mul(up, r * a.sin())));
                        self.ribbon(at(a), at(e), 0.018, 0.018, if j == 1 { IV } else { BR }, o);
                    }
                }
                if c.complete() {
                    for j in 1..13 {
                        let at = mix(muzzle, end, j as f32 / 13.);
                        self.ribbon(
                            at,
                            add(at, mul(up, if j % 3 == 0 { 0.30 } else { 0.14 })),
                            0.014,
                            0.008,
                            BR,
                            o,
                        );
                    }
                }
            }
            3 => {
                let q = c.end;
                let a = yaw + PI * 0.25;
                if c.beats==0 {
                    for side in [-1.,1.] {
                        let foot=polar(q,1.95,a+side*PI*0.5,0.);
                        self.ribbon(foot,add(foot,[0.,1.8,0.]),0.018,0.009,col,0.55*o);
                    }
                }
                self.arc(q, 2., 0.07, a, TAU, 36, col, o);
                self.arc(
                    add(q, [0., 0.013, 0.]),
                    if c.complete() {
                        0.35 + 1.6 * t
                    } else {
                        1.8 - 1.4 * warm
                    },
                    0.09,
                    a,
                    TAU,
                    24,
                    IV,
                    o,
                );
                for j in 0..4 {
                    let a = a + j as f32 * PI * 0.5;
                    self.ribbon(
                        polar(q, 1.75, a, 0.04),
                        polar(q, 2.22, a, 0.04),
                        0.045,
                        0.02,
                        BR,
                        o,
                    );
                }
                if c.beats == 0 {
                    let h = 2.7 * (1. - warm * warm) + 0.24;
                    self.seal(add(q, [0., h, 0.]), 0.37 + 0.12 * warm, a, col, o);
                } else if c.complete() {
                    for j in 0..8 {
                        let a = a + j as f32 * TAU / 8.;
                        let pos = polar(q, 0.35 + 1.5 * t, a, 0.12 + 0.8 * (PI * t).sin());
                        self.seal(pos, 0.16 * (1. - t) + 0.04, a, col, o);
                    }
                }
            }
            4 => {
                if !c.complete() {self.arc(base,c.radius,0.035,yaw,TAU,36,col,0.72);}
                if c.complete() {
                    for (i, ally) in b.bots.iter().enumerate() {
                        if i != c.owner && ally.shielding == Some(c.owner) {
                            self.ribbon(p, ally.pos(), 0.065 * o, 0.035 * o, col, o * 0.8);
                        }
                    }
                }
                let rad = if c.complete() {
                    1.05 + 0.9 * t
                } else {
                    0.40 + 0.6 * warm
                };
                self.arc(base, rad, 0.07, yaw, TAU, 28, col, o);
                for j in 0..6 {
                    let a = yaw + j as f32 * TAU / 6.;
                    for k in 0..7 {
                        let at = |k: usize| {
                            let u = k as f32 / 7. * PI * 0.5;
                            polar(base, rad * u.cos(), a, rad * u.sin())
                        };
                        self.ribbon(
                            at(k),
                            at(k + 1),
                            0.023,
                            0.024,
                            if j % 2 == 0 { col } else { BR },
                            o,
                        );
                    }
                }
                for j in 0..12 {
                    let a = yaw + j as f32 * TAU / 12.;
                    let b = a + TAU / 12.;
                    let m = (a + b) * 0.5;
                    let bottom = polar(base, rad, m, 0.06);
                    let l = polar(base, rad * 0.9, a, rad * 0.34);
                    let r = polar(base, rad * 0.9, b, rad * 0.34);
                    let top = polar(base, rad * 0.72, m, rad * 0.65);
                    self.tri(bottom, l, r, col, 0.16 * o);
                    self.tri(l, r, top, IV, 0.10 * o);
                }
                self.arc(
                    add(base, [0., rad * 0.59, 0.]),
                    rad * 0.81,
                    0.038,
                    yaw,
                    TAU,
                    24,
                    IV,
                    o,
                );
            }
            _ => {
                let center = b.bots[c.owner].pos();
                for j in 0..3 {
                    let a = age * 0.084 + j as f32 * TAU / 3.;
                    for k in 0..12 {
                        let at = |k: usize| {
                            let u = k as f32 / 12.;
                            polar(
                                center,
                                0.46 + 0.22 * (1. - u),
                                a + u * 2.6,
                                -0.53 + u * 1.33,
                            )
                        };
                        self.ribbon(at(k), at(k + 1), 0.028, 0.038, [col, BR, IV][j], o);
                    }
                }
                for k in 0..9 {
                    let a = yaw + age * 0.055 + k as f32 * TAU / 9.;
                    self.arc(base, 0.81, 0.14, a, 0.38, 4, BR, o);
                }
            }
        }
    }
}
struct Visuals<'a> {
    tick: u32,
    bots: &'a [Bot],
    casts: &'a [Cast],
    fx: &'a [Impact],
    releases: &'a [Release],
    shots: &'a [Shot],
    traces: &'a [Trace],
}

pub fn draw(b: &Battle, cam: r::Camera3D, alpha: f32, atlas: r::Texture2D, glow: r::Texture2D) {
    render(Visuals { tick: b.tick, bots: &b.bots, casts: &b.casts, fx: &b.fx,
        releases: &b.releases, shots: &b.shots, traces: &b.traces }, cam, alpha, atlas, glow);
}

pub fn replay(b: &ReplayFrame, cam: r::Camera3D, alpha: f32, after: bool, atlas: r::Texture2D, glow: r::Texture2D) {
    render(Visuals { tick: b.tick, bots: &b.bots, casts: &b.casts, fx: &b.fx,
        releases: if after { &[] } else { &b.releases },
        shots: if after { &[] } else { &b.shots }, traces: &b.traces }, cam, alpha, atlas, glow);
}

fn render(b: Visuals<'_>, cam: r::Camera3D, alpha: f32, atlas: r::Texture2D, glow: r::Texture2D) {
    let mut pen = Brush {
        eye: [cam.position.x, cam.position.y, cam.position.z],
        left: 6500,
    };
    unsafe {
        r::rlDrawRenderBatchActive();
        r::rlDisableDepthMask();
        r::rlDisableBackfaceCulling();
        r::rlBegin(4);
    }
    for c in b.casts {
        pen.cast(c, &b, alpha);
    }
    for bot in b.bots {
        awakening::geometry(&mut pen, bot, alpha.min(1.));
        if bot.alive() && bot.hp*3 < bot.max {
            let t=(b.tick as f32+alpha)/60.;
            for j in 0..3 {
                let age=(t*1.2+j as f32/3.).fract();
                let origin=add(bot.pos(),[-0.12*bot.yaw.sin(),0.24,-0.12*bot.yaw.cos()]);
                let p=add(origin,[(age*4.+j as f32).sin()*age*0.12,age*0.72,age*0.12]);
                pen.ribbon(p,add(p,[0.03,0.12+age*0.15,0.02]),0.045+age*0.12,0.12+age*0.13,
                    0x453e3b,(1.-age)*0.36);
            }
        }
    }
    for e in b.fx {
        let t = (((b.tick - e.born) as f32 + alpha) / e.life() as f32).clamp(0., 1.);
        pen.contact_ink(e, t);
    }
    for e in b.releases {
        pen.release_ink(
            e,
            ((b.tick - e.born) as f32 + alpha) / 14.,
            b.bots[e.owner].team,
        );
    }
    for s in b.shots {
        if s.kind==4 && s.alt && (0.52..0.95).contains(&s.age) {
            let to=b.bots[s.owner].pos();
            for j in 0..5 {
                let t=j as f32*0.18;
                pen.ribbon(mix(s.p,to,t),mix(s.p,to,t+0.08),0.012,0.008,IV,0.48);
            }
        }
        pen.projectile(s, alpha, b.tick, b.bots[s.owner].team);
    }
    for e in b.traces {
        let t = (((b.tick - e.born) as f32 + alpha) / 9.).clamp(0., 1.);
        let c = ordinary::hue(e.kind, e.team);
        let width = if e.kind == 3 { 0.126 } else { 0.067 } * if e.alt { 1.18 } else { 1. };
        let len = e.path.len - 1;
        for n in 1..=len {
            let strength = 1. - (n - 1) as f32 / len as f32;
            if strength < t {
                continue;
            }
            let a = e.path.back(n);
            let h = e.path.back(n - 1);
            let w = width * (1. - t) * strength;
            pen.ribbon(a, h, w, w, c, (1. - t) * 0.78);
            pen.ribbon(a, h, w * 0.28, w * 0.35, IV, (1. - t) * 0.93);
        }
    }
    let tick=b.tick;
    for b in b.bots {
        if !b.alive() {
            continue;
        }
        let p = b.pos();
        let c = team(b.team);
        if b.act==Action::ShieldBash {
            let age=b.shield_age(tick) as f32+alpha;
            let t=(age / mech_designer::sim::SHIELD_CONTACT as f32).min(1.);
            let fade=(1.-(age-mech_designer::sim::SHIELD_CONTACT as f32).max(0.)/8.).max(0.);
            if fade>0. {
                for side in [-1.,1.] {
                    let root=polar(p,0.32,b.yaw+side*1.57,-0.1);
                    pen.arc(root,0.33+0.58*t,0.045,b.yaw-0.48,0.96,10,IV,fade);
                }
            }
        }
        if b.survey_lock() {
            let q=b.pos();
            pen.arc(add(q,[0.,0.49,0.]),0.23,0.035,b.yaw,PI*1.7,12,IV,0.9);
        }
        if b.anchored() {
            pen.arc(add(p,[0.,-0.58,0.]),0.54,0.06,b.yaw,TAU,14,BR,0.85);
        }
        if b.root > 0. {
            // Golden cage marks roots; other tactical cues use distinct silhouettes.
            // Root: a bright golden containment cage — full base ring,
            // rotating lock arcs and two elevated hoops.
            let foot = add(p, [0., -0.60, 0.]);
            pen.arc(foot, 0.54, 0.055, b.phase, TAU, 22, 0xffc857, 1.0);
            pen.arc(
                add(p, [0., -0.20, 0.]),
                0.47,
                0.042,
                b.phase * 1.3,
                TAU * 0.7,
                14,
                0xffd98a,
                0.95,
            );
            pen.arc(
                add(p, [0., 0.28, 0.]),
                0.41,
                0.036,
                -b.phase * 1.1,
                TAU * 0.6,
                12,
                0xffc857,
                0.85,
            );
            for k in 0..4 {
                pen.arc(
                    foot,
                    0.47,
                    0.05,
                    b.phase * 2. + k as f32 * PI * 0.5,
                    0.72,
                    6,
                    0xffe9b0,
                    1.0,
                );
            }
        } else if b.slow > 0. {
            // Slow: cyan twin rings and a counter-rotating frost band.
            let foot = add(p, [0., -0.60, 0.]);
            pen.arc(foot, 0.52, 0.048, b.phase, TAU, 22, 0x62d8ff, 0.95);
            pen.arc(
                foot,
                0.34,
                0.032,
                -b.phase * 1.6,
                TAU * 0.75,
                16,
                0xbfefff,
                0.9,
            );
            pen.arc(
                add(p, [0., 0.12, 0.]),
                0.45,
                0.03,
                b.phase * 0.8,
                TAU * 0.55,
                14,
                0x62d8ff,
                0.7,
            );
        }
        if b.rally>0. {
            for side in [-1.,1.] {
                let a=b.yaw+side*PI*0.5;
                pen.ribbon(polar(p,0.44,a,0.08),polar(p,0.35,a,0.39),0.055,0.018,0x85ffab,0.95);
            }
        }
        if b.breach>0. {
            for j in 0..3 {
                let a=j as f32*TAU/3.;
                pen.arc(add(p,[0.,0.60,0.]),0.34,0.08,a,1.05,8,0xff805e,0.95);
            }
        }
        if b.parry_window() {
            pen.arc(add(p, [0., 0.10, 0.]), 0.72, 0.05, b.phase, TAU, 18, 0xfff0a8, 0.95);
        }
        if b.act == Action::Melee {
            pen.cut(b);
        }
        if matches!(b.act, Action::Dash | Action::Step) || b.vy > 1. {
            pen.jets(b);
        }
        if b.shield > 0. || b.guard || b.protect > 0. {
            for k in 0..3 {
                pen.arc(
                    add(p, [0., -0.18 + 0.18 * k as f32, 0.]),
                    if b.guard && b.d.parts[0]==4 {1.08} else {0.54},
                    0.035,
                    b.yaw - 0.95,
                    if b.shield > 0. { TAU } else { 1.9 },
                    22,
                    c,
                    0.62,
                );
            }
        }
        if b.overdrive > 0. {
            pen.arc(
                p,
                0.52,
                0.055,
                b.phase + b.overdrive * 3.,
                PI * 1.6,
                18,
                BR,
                0.8,
            );
        }
    }
    unsafe {
        r::rlEnd();
        r::rlDrawRenderBatchActive();
    }
    // A few local ink impressions give the geometric trails an irregular edge.
    // Fade continuously; never flash the background or the HUD.
    let stamp = |id: usize, p: P, w: f32, h: f32, rot: f32, col: u32, a: f32| {
        let mut tint = crate::model::color(col);
        tint.a = (a.clamp(0., 1.) * 255.) as u8;
        if tint.a > 0 {
            unsafe {
                r::DrawBillboardPro(
                    cam,
                    atlas,
                    r::Rectangle {
                        x: (id % 2 * 256 + 2) as f32,
                        y: (id / 2 * 256 + 2) as f32,
                        width: 252.,
                        height: 252.,
                    },
                    crate::model::v(p[0], p[1], p[2]),
                    cam.up,
                    r::Vector2 { x: w, y: h },
                    r::Vector2 {
                        x: w * 0.5,
                        y: h * 0.5,
                    },
                    rot,
                    tint,
                );
            }
        }
    };
    for c in b.casts {
        if c.interrupted {
            continue;
        }
        let a = c.age(b.tick) as f32 + alpha;
        let t = ((a - c.final_age() as f32) / c.linger() as f32).clamp(0., 1.);
        let warm = (a / c.delay as f32).min(1.);
        let col = pigment(c.kind, c.team);
        let o = if c.complete() {
            (1. - t).sqrt()
        } else {
            warm * 0.46
        };
        match c.kind {
            0 => {
                let p = polar(c.source, if c.complete() { 1.6 } else { 0.5 }, c.yaw, 0.16);
                stamp(
                    0,
                    p,
                    if c.complete() { 3.7 } else { 1.2 },
                    1.6,
                    13. + 24. * t,
                    col,
                    o * 0.93,
                );
                if c.complete() {
                    stamp(
                        0,
                        add(p, [0., 0.10, 0.]),
                        3.1,
                        1.30,
                        5. + 24. * t,
                        IV,
                        o * 0.88,
                    );
                }
            }
            1 => stamp(
                3,
                polar(c.source, 0.85 + t, c.yaw, 0.18),
                1.7,
                1.1,
                18.,
                col,
                o * 0.58,
            ),
            2 => {
                stamp(
                    2,
                    polar(c.source, 0.82, c.yaw, 0.1),
                    0.92,
                    0.92,
                    35. * warm,
                    BR,
                    o * 0.81,
                );
                if c.complete() {
                    stamp(1, c.end, 1.48, 1.48, 22., IV, o * 0.83);
                }
            }
            3 => {
                if c.complete() {
                    stamp(
                        1,
                        add(c.end, [0., 0.50, 0.]),
                        2.2 + t,
                        1.9 + t,
                        9.,
                        BR,
                        o * 0.89,
                    )
                }
            }
            4 => stamp(
                2,
                add(c.source, [0., 0.12, 0.]),
                1.7 + 0.8 * t,
                1.32 + 0.60 * t,
                12.,
                col,
                o * 0.49,
            ),
            _ => stamp(
                3,
                add(b.bots[c.owner].pos(), [0., 0.08, 0.]),
                1.65,
                1.90,
                18. * t,
                BR,
                o * 0.72,
            ),
        }
    }
    for e in b.fx.iter().rev().take(16) {
        let t = ((b.tick - e.born) as f32 + alpha) / e.life() as f32;
        let size = (if e.kind == ImpactKind::Break {
            2.4
        } else if e.kind == ImpactKind::Chip {
            0.4
        } else {
            0.93
        }) * (0.48 + 0.82 * t.min(1.));
        stamp(
            if e.kind == ImpactKind::Block { 2 } else { 1 },
            e.p,
            size,
            size,
            (e.seed % 75) as f32,
            if e.kind == ImpactKind::Break { BR } else { IV },
            (1. - t) * 0.88,
        );
    }
    unsafe {
        r::rlDrawRenderBatchActive();
        r::BeginBlendMode(r::BlendMode::BLEND_ADDITIVE as i32);
    }
    let halo = |p: P, size: f32, col: u32, intensity: f32| {
        let mut tint = crate::model::color(col);
        tint.a = (intensity.clamp(0., 1.) * 255.) as u8;
        unsafe {
            r::DrawBillboardRec(
                cam,
                glow,
                r::Rectangle {
                    x: 0.,
                    y: 0.,
                    width: 128.,
                    height: 128.,
                },
                crate::model::v(p[0], p[1], p[2]),
                r::Vector2 { x: size, y: size },
                tint,
            );
        }
    };
    for bot in b.bots {
        if let Some((p, size, col, intensity)) = awakening::flash(bot, alpha) {
            halo(p, size, col, intensity);
        }
    }
    for c in b.casts {
        if c.interrupted {
            continue;
        }
        let age = c.age(b.tick) as f32 + alpha;
        let warm = (age / c.delay as f32).min(1.);
        let after = ((age - c.final_age() as f32) / c.linger() as f32).clamp(0., 1.);
        let amp = if c.complete() {
            (1. - after).powi(2)
        } else {
            warm * warm * 0.72
        };
        let col = pigment(c.kind, c.team);
        let p = if c.kind == 3 {
            add(c.end, [0., 0.33, 0.])
        } else {
            polar(c.source, 0.63, c.yaw, 0.13)
        };
        halo(p, if c.kind == 3 { 3.4 } else { 1.9 }, col, amp * 0.87);
        if c.kind == 2 && c.complete() {
            for j in 1..9 {
                halo(mix(p, c.end, j as f32 / 9.), 0.94, col, amp * 0.47);
            }
        }
    }
    for e in b.fx.iter().rev().take(12) {
        let t = (b.tick - e.born) as f32 / e.life() as f32;
        halo(
            e.p,
            if e.kind == ImpactKind::Break {
                2.8
            } else {
                0.97
            },
            if e.kind == ImpactKind::Block {
                team(e.team)
            } else {
                0xffbb75
            },
            0.82 * (1. - t).powi(2),
        );
    }
    for s in b.shots.iter().rev().filter(|s| s.wait <= 0.).take(22) {
        let p = mix(s.path.back(1), s.path.back(0), alpha);
        halo(
            p,
            if s.alt { 0.91 } else { 0.72 },
            ordinary::hue(s.kind, b.bots[s.owner].team),
            0.86,
        );
    }
    for e in b.releases {
        let o = (1. - ((b.tick - e.born) as f32 + alpha) / 14.).max(0.);
        halo(
            e.p,
            if e.alt { 1.6 } else { 1.14 },
            ordinary::hue(e.kind, b.bots[e.owner].team),
            o * 0.92,
        );
    }
    unsafe {
        r::EndBlendMode();
        r::rlDrawRenderBatchActive();
        r::rlEnableBackfaceCulling();
        r::rlEnableDepthMask();
    }
}
