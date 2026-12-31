use super::*;
use mech_designer::sim::{Bot, Impact, Release, Shot};

pub(super) fn hue(kind: u8, t: usize) -> u32 {
    if t == 0 {
        [
            0x40eaff, 0xffcf68, 0x79ffe2, 0x66b4ff, 0xb694ff, 0xff9975, 0x88e2ce, 0x65fbd9, 0x69e4c9,
        ][kind as usize]
    } else {
        [
            0xff826a, 0xffb54f, 0xf98a92, 0xff79ac, 0xef83c8, 0xff9264, 0xffaf93, 0xffad74, 0xffb592,
        ][kind as usize]
    }
}
fn axes(n: P) -> (P, P) {
    let s = unit(cross(
        n,
        if n[1].abs() > 0.9 {
            [1., 0., 0.]
        } else {
            [0., 1., 0.]
        },
    ));
    (s, unit(cross(s, n)))
}
fn radial(p: P, s: P, u: P, r: f32, a: f32) -> P {
    add(p, add(mul(s, r * a.cos()), mul(u, r * a.sin())))
}
impl Brush {
    fn hoop(
        &mut self,
        p: P,
        n: P,
        r: f32,
        w: f32,
        a: f32,
        span: f32,
        count: usize,
        c: u32,
        o: f32,
    ) {
        let (s, u) = axes(n);
        for j in 0..count {
            let l = a + span * j as f32 / count as f32;
            let h = l + span / count as f32;
            let at = |r, a| radial(p, s, u, r, a);
            self.tri(at(r, l), at(r, h), at(r - w, l), c, o);
            self.tri(at(r - w, l), at(r, h), at(r - w, h), c, o);
        }
    }
    pub(super) fn release_ink(&mut self, e: &Release, t: f32, team: usize) {
        let d = unit(e.v);
        let (s, u) = axes(d);
        let c = hue(e.kind, team);
        let o = (1. - t).clamp(0., 1.);
        let power = if e.alt { 1.28 } else { 1. };
        let r = ([0.32, 0.26, 0.30, 0.42, 0.33, 0.33, 0.27][e.weapon() as usize] + t * 0.18) * power;
        let p = add(e.p, mul(d, 0.10 + t * 0.48));
        match e.kind {
            0 | 3 => {
                for j in 0..3 {
                    self.hoop(
                        p,
                        d,
                        r,
                        0.035 * o + 0.012,
                        t * 0.9 + j as f32 * TAU / 3.,
                        1.35,
                        6,
                        c,
                        o * 0.88,
                    )
                }
                if e.kind == 3 {
                    self.hoop(
                        add(p, mul(d, 0.30 + t * 0.33)),
                        d,
                        r * 0.63,
                        0.042 * o,
                        0.,
                        TAU,
                        16,
                        IV,
                        o * 0.8,
                    );
                }
            }
            1 => {
                for side in [-1., 1.] {
                    let end = add(add(p, mul(s, side * r * (1. + t))), mul(d, 0.28 * o));
                    self.ribbon(p, end, 0.085 * o, 0.007, BR, o);
                }
            }
            2 | 4 => {
                for j in 0..2 {
                    self.arc(
                        p,
                        r * (1. + t * 0.44),
                        0.082 * o,
                        t * 2.4 + j as f32 * PI,
                        1.92,
                        9,
                        c,
                        o,
                    );
                }
            }
            _ => {
                for j in 0..3 {
                    let a = TAU * j as f32 / 3.;
                    let end = radial(add(p, mul(d, 0.40)), s, u, r, a);
                    self.ribbon(p, end, 0.073 * o, 0.002, BR, o);
                }
            }
        }
        let n = [4, 6, 3, 4, 3, 5, 4][e.weapon() as usize];
        let tip = add(p, mul(d, (0.43 + power * 0.65) * o));
        for j in 0..n {
            let a = j as f32 * TAU / n as f32 + 0.38;
            let root = radial(p, s, u, r * 0.40 * o, a);
            let outer = radial(
                add(p, mul(d, 0.16 * o)),
                s,
                u,
                r * (1.2 + 0.18 * (j % 2) as f32) * o,
                a,
            );
            self.tri(root, outer, tip, c, 0.72 * o);
            self.tri(
                radial(p, s, u, r * 0.28 * o, a - 0.65),
                root,
                tip,
                0xfff7cc,
                o,
            );
        }
        self.ribbon(e.p, tip, 0.086 * o, 0.012, 0xf8ffff, o);
    }
    pub(super) fn projectile(&mut self, s: &Shot, alpha: f32, tick: u32, t: usize) {
        let c = hue(s.kind, t);
        if s.wait > 0. {
            if s.kind == 6 {
                return;
            }
            let p = s.path.back(0);
            let d = unit(s.v);
            self.hoop(
                p,
                d,
                0.12 + (s.wait * 0.54).min(0.20),
                0.029,
                tick as f32 * 0.065,
                PI * 1.72,
                14,
                c,
                0.82,
            );
            return;
        }
        let p = mix(s.path.back(1), s.path.back(0), alpha);
        let angle = s.age * 17.;
        let d = if s.v.iter().any(|v| v.abs() > 0.02) {
            unit(s.v)
        } else {
            [0., 0., 1.]
        };
        let (side, up) = axes(d);
        if s.kind == mech_designer::sim::HOOK_SHOT {
            let tip = add(p, mul(d, 0.16));
            for sign in [-1., 1.] {
                let jaw = add(p, mul(side, sign * 0.19));
                self.ribbon(p, jaw, 0.04, 0.05, 0xffc58b, 0.98);
                self.ribbon(jaw, add(tip, mul(side, sign * 0.09)), 0.046, 0.024, c, 0.98);
            }
            self.ribbon(add(p, mul(d, -0.12)), tip, 0.075, 0.048, IV, 0.95);
            return;
        }
        let thick = [0.103, 0.073, 0.108, 0.143, 0.085, 0.090, 0.058, 0.04, 0.072][s.kind as usize]
            * if s.alt { 1.2 } else { 1. };
        let length = [7, 4, 8, 10, 9, 6, 5, 1, 6][s.kind as usize].min(s.path.len);
        let sample = |i: usize| if i == 0 { p } else { s.path.back(i) };
        for j in 1..length {
            let a = sample(j);
            let b = sample(j - 1);
            let k = (length - j) as f32 / length as f32;
            let w = thick * (0.13 + 0.87 * k);
            self.ribbon(a, b, w, w + thick / length as f32, c, 0.17 + k * 0.60);
            self.ribbon(a, b, w * 0.26, w * 0.35, 0xfff7e5, 0.42 + k * 0.57);
            // Cooling wake breaks into luminous flecks behind the hot core.
            if j >= 2 && j % 2 == 0 && s.kind != 3 {
                let twist = angle + j as f32 * 1.9;
                let offset = add(mul(side,twist.cos()*thick),mul(up,twist.sin()*thick));
                let at = add(a, mul(offset, 2.0-k));
                self.ribbon(at, add(mix(a,b,0.55),offset), w*0.38, w*0.08, c, k*0.70);
            }
            if s.kind == 3 {
                for sign in [-1., 1.] {
                    let off = mul(side, sign * thick * 1.4);
                    self.ribbon(add(a, off), add(b, off), 0.016 * k, 0.019 * k, c, k * 0.88);
                }
            }
        }
        match s.kind {
            0 | 1 => {
                let tail = add(p, mul(d, -0.24));
                let tip = add(p, mul(d, if s.kind == 0 { 0.30 } else { 0.16 }));
                for j in 0..4 {
                    let a = PI * 0.25 + j as f32 * PI * 0.5;
                    let at = radial(p, side, up, thick * 1.18, a);
                    let to = radial(p, side, up, thick * 1.18, a + PI * 0.5);
                    self.tri(tail, at, to, c, 1.);
                    self.tri(at, tip, to, if j % 2 == 0 { IV } else { c }, 1.);
                }
                if s.alt && s.kind == 0 {
                    self.hoop(tail, d, 0.19, 0.05, 0., TAU, 12, c, 0.95)
                }
            }
            2 => {
                let n = unit([0.27, 1., 0.36]);
                let (s1, u) = axes(n);
                for j in 0..3 {
                    let a = angle + TAU * j as f32 / 3.;
                    self.hoop(p, n, 0.32, 0.095, a, 1.56, 7, c, 0.98);
                    self.tri(
                        p,
                        radial(p, s1, u, 0.32, a),
                        radial(p, s1, u, 0.38, a + 0.48),
                        IV,
                        1.,
                    );
                }
                self.seal(p, 0.12, angle, BR, 1.);
            }
            3 => {
                let tip = add(p, mul(d, 0.34));
                self.ribbon(p, tip, thick, 0.004, IV, 1.);
                self.hoop(p, d, thick * 1.7, 0.05, angle, TAU, 12, c, 0.88);
            }
            4 => {
                let n = unit([-0.24, 1., 0.24]);
                let (s1, u) = axes(n);
                for j in 0..2 {
                    let a = angle + j as f32 * PI;
                    let tip = radial(p, s1, u, 0.45, a);
                    let elbow = radial(p, s1, u, 0.21, a + 1.03);
                    self.tri(tip, elbow, p, c, 1.);
                    self.tri(tip, radial(p, s1, u, 0.20, a + 0.58), p, IV, 1.);
                    self.hoop(p, n, 0.39, 0.039, a - 1.18, 0.99, 6, c, 0.88);
                }
                if s.alt && s.age > 0.35 && s.age < 0.95 {
                    self.hoop(p, n, 0.52, 0.045, -angle, PI * 1.72, 19, c, 0.77)
                }
            }
            5 => {
                let nose = add(p, mul(d, 0.18));
                if s.cluster_carrier {
                    self.hoop(p,d,0.23,0.07,angle,TAU,12,BR,0.95);
                }
                let back = add(p, mul(d, -0.30));
                for j in 0..3 {
                    let a = TAU * j as f32 / 3. + 0.27;
                    let wing = radial(back, side, up, 0.16, a);
                    self.tri(nose, wing, back, if j == 1 { IV } else { BR }, 1.);
                }
                self.ribbon(back, add(back, mul(d, -0.31)), 0.077, 0.004, c, 0.96);
            }
            _ => self.swallow(p, 0.24, d[0].atan2(d[2]), c, 1.),
        }
    }
    pub(super) fn contact_ink(&mut self, e: &Impact, t: f32) {
        let d = unit(e.dir);
        let (side, up) = axes(d);
        let o = 1. - t;
        let spin = (e.seed % 43) as f32 * 0.29;
        let p = add(e.p, mul(d, -0.20));
        let c = match e.kind {
            ImpactKind::Block => 0x9deef9,
            ImpactKind::GuardBreak => 0xf9d985,
            ImpactKind::Chip => 0xe5b278,
            ImpactKind::Hit => 0xffa35c,
            ImpactKind::Break => 0xff813f,
            ImpactKind::Parry => 0xfff0a8,
        };
        if e.kind == ImpactKind::Parry {
            let r = 0.22 + t * 0.62;
            self.hoop(p, d, r, 0.06, 0., TAU, 10, c, o);
            self.hoop(p, d, r * 0.62, 0.035, 0., TAU, 6, IV, o);
            for j in 0..8 {
                let a = j as f32 * TAU / 8. + spin;
                self.tri(
                    radial(p, side, up, r * 0.7, a),
                    radial(p, side, up, r * 1.18, a + 0.12),
                    radial(p, side, up, r * 1.18, a - 0.12),
                    c,
                    o * 0.8,
                );
            }
            return;
        }
        if e.kind == ImpactKind::Block {
            let r = 0.24 + t * 0.54;
            for j in 0..6 {
                let a = j as f32 * TAU / 6.;
                self.tri(
                    add(p, mul(d, -0.1)),
                    radial(p, side, up, r, a),
                    radial(p, side, up, r, a + TAU / 6.),
                    c,
                    o * 0.28,
                );
            }
            self.hoop(p, d, r, 0.055, 0., TAU, 6, c, o);
            self.hoop(p, d, r * 0.72, 0.032, 0., TAU, 6, IV, o);
            return;
        }
        if e.kind == ImpactKind::GuardBreak {
            for k in 0..6 {
                self.hoop(p, d, 0.40 + t * 0.50, 0.05, k as f32 * TAU / 6.,
                    0.72, 3, c, o);
            }
        }
        let (size, n) = match e.kind {
            ImpactKind::Chip => (0.48, 6),
            ImpactKind::Break => (1.66, 15),
            ImpactKind::GuardBreak => (1.13, 10),
            _ => (0.97, 11),
        };
        for j in 0..n {
            let a = spin + j as f32 * 2.39996;
            let k = (j * 7 % 13) as f32 / 13.;
            let ray = unit(add(
                add(mul(side, a.cos()), mul(up, a.sin())),
                mul(d, -0.35 - k * 0.75),
            ));
            let tip = add(
                add(p, mul(ray, size * (0.32 + t * 1.36) * (0.43 + 0.72 * k))),
                [0., -0.30 * t * t, 0.],
            );
            self.ribbon(
                mix(p, tip, 0.12 + 0.77 * t),
                tip,
                size * (0.028 + 0.035 * k) * o,
                0.004,
                if j % 3 == 0 { IV } else { c },
                o,
            );
            if e.kind == ImpactKind::Break && j % 3 == 0 {
                self.seal(tip, 0.14 * o, a + t * 3., BR, o);
            }
        }
        if e.kind != ImpactKind::Chip {
            self.hoop(
                p,
                d,
                size * (0.14 + 0.65 * t),
                0.073 * o,
                spin,
                TAU,
                20,
                c,
                o * 0.85,
            );
        }
    }
    pub(super) fn cut(&mut self, b: &Bot) {
        let beat = &mech_designer::sim::MELEE[b.melee_step as usize];
        let t = (1. - b.hold / (beat.end as f32 * mech_designer::sim::DT)).clamp(0., 1.);
        if b.shoulder_striking() {
            let center = polar(b.pos(), 0.60, b.yaw + 0.44, 0.13);
            let opacity = (1. - 1.8 * t).max(0.);
            for i in 0..3 {
                self.arc(center, 0.25 + 0.16 * i as f32 + t, 0.044, b.yaw - 0.35,
                    1.8, 11, if i == 0 { IV } else { BR }, opacity);
            }
            return;
        }
        let active = beat.hit as f32 / beat.end as f32;
        let sweep = (t / (active + 0.14)).min(1.);
        let col = if b.team == 0 { 0x63f3ee } else { 0xff8c81 };
        let p = b.pos();
        let tip = -1.42 + 3.24 * sweep;
        let span = 2.15 * (t * 4.).min(1.) * (1. - (t - 0.50).max(0.) * 1.55);
        let o = (1. - t * t).min(1.);
        let at = |f: f32, r: f32| {
            let a = tip - span * (1. - f);
            match b.melee_step {
                1 => polar(p, r, b.yaw - a, 0.30 * a.sin() + 0.25),
                2 => polar(p, r * (0.74 + 0.26 * a.sin()), b.yaw + a * 0.24, 0.39 - a * r * 0.43),
                _ => polar(p, r, b.yaw + a, 0.14 * a.sin() - 0.15),
            }
        };
        for j in 0..20 {
            let f = j as f32 / 20.;
            let g = (j + 1) as f32 / 20.;
            let outside = |f: f32| beat.reach - 0.27 + 0.22 * f;
            let inside = |f: f32| outside(f) - 0.04 - 0.49 * f;
            self.tri(
                at(f, outside(f)),
                at(g, outside(g)),
                at(f, inside(f)),
                col,
                o * (0.25 + 0.6 * f),
            );
            self.tri(
                at(g, outside(g)),
                at(g, inside(g)),
                at(f, inside(f)),
                col,
                o * (0.25 + 0.6 * g),
            );
            self.ribbon(
                at(f, outside(f)),
                at(g, outside(g)),
                0.02 + 0.02 * f,
                0.02 + 0.02 * g,
                IV,
                o,
            );
            if j < 15 {
                self.ribbon(
                    at(f, beat.reach),
                    at(g, beat.reach),
                    0.019 * f,
                    0.020 * g,
                    col,
                    o * 0.68,
                );
            }
        }
        self.ribbon(at(1., 0.32), at(1., 1.56), 0.075 * o, 0.011, IV, o);
    }
    pub(super) fn jets(&mut self, b: &Bot) {
        let p = b.pos();
        let ramp = if b.act == Action::Step { 0.80 } else { 1. };
        let axis = unit([
            -b.vx * 0.38 - b.yaw.sin() * 0.55,
            -0.48 - b.vy.max(0.) * 0.45,
            -b.vz * 0.38 - b.yaw.cos() * 0.55,
        ]);
        let (side, up) = axes(axis);
        let col = if b.team == 0 { 0x40acff } else { 0xff6952 };
        for s in [-1., 1.] {
            let at = polar(p, 0.16, b.yaw + s * 2.52, 0.086);
            let len = (0.94 + 0.035 * b.vx.hypot(b.vz)) * ramp;
            for j in 0..6 {
                let a = j as f32 * TAU / 6.;
                let edge = |ang| radial(add(at, mul(axis, len * 0.16)), side, up, 0.115, ang);
                self.tri(
                    edge(a),
                    edge(a + TAU / 6.),
                    add(at, mul(axis, len)),
                    col,
                    0.40,
                );
                self.tri(
                    radial(at, side, up, 0.065, a),
                    radial(at, side, up, 0.065, a + TAU / 6.),
                    add(at, mul(axis, len * 0.64)),
                    0xc8faff,
                    0.93,
                );
            }
            self.hoop(
                add(at, mul(axis, 0.26)),
                axis,
                0.103,
                0.025,
                0.,
                TAU,
                8,
                IV,
                0.78,
            );
        }
    }
}
