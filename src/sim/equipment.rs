use super::*;

/// Transient mechanics, reset on respawn. Blueprints contain only part IDs.
#[derive(Clone, Default)]
pub(super) struct Equipment {
    pub shield_born: u32,
    pub steer: bool,
    pub pulse: f32,
    pub glide: f32,
    pub rebound: f32,
    pub rebounded: bool,
    pub rise: bool,
    pub skid: f32,
    pub rest: f32,
    pub spool: f32,
    pub braced: bool,
    pub lift_weight: f32,
    pub flank: f32,
    pub last_side: i8,
    pub last_target: Option<usize>,
    pub brake: f32,
    pub last_gun: Option<bool>,
    pub ram_hits: u8,
    pub shoulder_rush: bool,
    pub fast_landing: bool,
    pub diving: bool,
    pub tether: Option<(usize, f32)>,
    pub hook_follow: Option<(usize, u32)>,
    pub hook_recover_until: u32,
    pub guard_engaged: bool,
    pub parry: f32,
    // Persistent AI movement memory; reset with the loadout on respawn.
    pub ai_side: f32,
    pub ai_mode: u8,
    pub ai_until: u32,
    pub ai_stuck: u8,
    pub ai_prev: [f32; 2],
    pub ai_anchor: [f32; 2],
    pub ai_anchor_dist: f32,
    pub ai_anchor_tick: u32,
    pub ai_side_tick: u32,
    pub ai_waypoint: Option<([f32; 2], usize, u32)>,
}
impl Bot {
    pub fn shoulder_striking(&self) -> bool {
        self.act == Action::Melee && self.melee_step == SHOULDER_BEAT
    }
    pub fn shoulder_charging(&self) -> bool {
        self.d.parts[0] == 3
            && (self.act == Action::Dash || (self.act == Action::Step && self.equipment.shoulder_rush))
    }
    pub fn diving(&self) -> bool {
        self.act == Action::Dash && self.equipment.diving
    }
    pub fn grapple_owner(&self) -> Option<usize> {
        self.equipment.tether.map(|(owner, _)| owner)
    }
    pub fn survey_lock(&self) -> bool {
        self.d.parts[0] == 0 && self.equipment.flank >= 0.20
    }
    pub fn anchored(&self) -> bool {
        self.equipment.braced
    }
    pub fn parry_window(&self) -> bool {
        self.equipment.parry > 0.001
    }
    pub(super) fn profile_tick(&mut self, c: Cmd, grounded: bool, side: f32, sight: bool) {
        let e = &mut self.equipment;
        for q in [
            &mut e.glide,
            &mut e.pulse,
            &mut e.rebound,
            &mut e.brake,
            &mut e.skid,
            &mut e.lift_weight,
            &mut e.parry,
        ] {
            dec(q)
        }
        if matches!(
            self.act,
            Action::Down | Action::GuardBreak | Action::Stagger
        ) {
            e.skid = 0.;
            e.pulse = 0.;
            e.glide = 0.;
            e.brake = 0.;
            e.diving = false;
            e.fast_landing = false;
        }
        let moving = c.x.hypot(c.z) > 0.12;
        let quiet =
            grounded && self.act == Action::Idle && !moving && !c.rise && !c.dash && !c.step;
        e.rest = if quiet { (e.rest + DT).min(1.) } else { 0. };
        if self.d.parts[0] == 5 {
            if e.rest >= 0.42 {
                e.braced = true
            }
            if e.braced && !quiet {
                e.braced = false;
                e.lift_weight = 0.14;
            }
        }
        if e.last_target != Some(self.target) || !sight {
            e.last_side = 0;
            e.flank = 0.;
            e.last_target = Some(self.target);
        }
        e.flank = if sight && side.abs() > 0.70 {
            (e.flank + DT).min(1.)
        } else {
            0.
        };
        if sight && side.abs() > 0.55 {
            let new = if side > 0. { 1 } else { -1 };
            if e.last_side == -new && self.d.parts[0] == 1 && moving {
                e.brake = 0.22;
            }
            e.last_side = new;
        }
        if !grounded && self.d.parts[2] == 3 && e.rise && !c.rise && !self.hot && self.fuel >= 5. {
            e.glide = 0.32;
            self.fuel -= 5.;
        }
        e.rise = c.rise;
        if grounded {
            e.glide = 0.;
        }
    }
    pub(super) fn equip_ground_motion(
        &mut self,
        mut wx: f32,
        mut wz: f32,
        mut aa: f32,
        grounded: bool,
    ) -> (f32, f32, f32) {
        if !matches!(self.act, Action::Idle | Action::Takeoff) || !grounded {
            return (wx, wz, aa);
        }
        let v = self.vx.hypot(self.vz);
        let wish = wx.hypot(wz);
        match self.d.parts[1] {
            0 if self.equipment.skid > 0. && !self.guard => {
                wx = self.dx * 3.8;
                wz = self.dz * 3.8;
                aa = 80.;
            }
            1 if wish > 0.1 && v > 0.3 => {
                let alignment = (wx * self.vx + wz * self.vz) / (v * wish);
                let gain = if alignment > 0.94 {
                    1. + 0.22 * (v / 5.).min(1.)
                } else {
                    0.55
                };
                wx *= gain;
                wz *= gain;
            }
            2 if wish < 0.01 => aa = 1000.,
            4 if v > 0.5 && wx * self.vx + wz * self.vz < 0. => {
                wx = 0.;
                wz = 0.;
                aa = 12.;
            }
            _ => {}
        }
        if self.equipment.brake > 0. && wish < 0.15 {
            wx = 0.;
            wz = 0.;
            aa = 1000.;
        }
        if self.equipment.lift_weight > 0. {
            wx = 0.;
            wz = 0.;
            aa = 1000.;
        }
        (wx, wz, aa)
    }
    pub(super) fn start_boost(&mut self, step: bool) {
        let e = &mut self.equipment;
        e.steer = true;
        e.spool = 0.;
        e.ram_hits = 0;
        e.diving = false;
        if step && self.d.parts[1] == 0 {
            e.skid = self.hold + 0.18;
        }
        if !step {
            match self.d.parts[2] {
                0 => self.hold = 0.17,
                4 => {
                    self.hold = 0.17;
                    e.pulse = 0.46;
                }
                _ => {}
            }
        }
    }
    pub(super) fn sustain_boost(&mut self, c: Cmd, mx: f32, mz: f32) {
        if self.act != Action::Dash {
            return;
        }
        let k = self.d.parts[2];
        let e = &mut self.equipment;
        if k == 2 && e.steer && mx.hypot(mz) > 0.5 && mx * self.dx + mz * self.dz < 0.45 {
            let side = if mx * self.dz - mz * self.dx >= 0. {
                1.
            } else {
                -1.
            };
            (self.dx, self.dz) = (self.dz * side, -self.dx * side);
            e.steer = false;
        }
        if k == 5 && c.rise && !self.hot && self.fuel > 0. {
            e.spool = (e.spool + DT).min(1.);
            self.hold = self.hold.max(2. * DT);
            self.fuel = (self.fuel - 18. * DT).max(0.);
        }
    }
}

impl Battle {
    pub(super) fn shoulder_contacts(&self, attacker: usize, [dx, dz]: [f32; 2]) -> u8 {
        let a = &self.bots[attacker];
        let from = a.old;
        let to = [a.x, a.y, a.z];
        let advance = ((to[0] - from[0]) * dx + (to[2] - from[2]) * dz).max(0.);
        let reach = SHOULDER_CHARGE.reach;
        let map = self.cover.layout(self.map);
        let mut hits = 0;
        for (j, b) in self.bots.iter().enumerate() {
            let bit = 1 << j;
            if b.team == a.team || !b.alive() || b.protect > 0. || b.act == Action::Down
                || a.equipment.ram_hits & bit != 0
            {
                continue;
            }
            let (x, z) = (b.x - from[0], b.z - from[2]);
            let ahead = x * dx + z * dz;
            let lateral = x * dz - z * dx;
            let t = (ahead / advance.max(0.001)).clamp(0., 1.);
            let height = from[1] + (to[1] - from[1]) * t;
            if ahead >= -0.12 && ahead <= advance + reach && lateral.abs() <= 0.82
                && (height - b.y).abs().min((to[1] - b.y).abs()) < 0.8
                && arena::clear(map, a.pos(), b.pos())
            {
                hits |= bit;
            }
        }
        hits
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn lane(parts: [u8; 5]) -> Battle {
        let mut a = Design::default();
        a.parts = parts;
        let mut b = Battle::new(0, vec![a, Design::default()], 7);
        b.drill = true;
        for (i, u) in b.bots.iter_mut().enumerate() {
            u.x = 0.;
            u.z = -4. + 8. * i as f32;
            u.protect = 0.;
        }
        b
    }
    fn ticks(b: &mut Battle, c: Cmd, n: usize) {
        for _ in 0..n {
            b.advance(Some(c));
        }
    }
    #[test]
    fn gap_in_twin_volley_and_distance_fuse_on_cluster() {
        for (gun, alt, distance, hits) in [
            (1, true, 8., false),
            (5, false, 2., false),
            (5, false, 8., true),
        ] {
            let mut b = lane([1, 2, 0, gun, 0]);
            b.bots[1].z = b.bots[0].z + distance;
            let hp = b.bots[1].hp;
            b.fire(0, alt);
            ticks(&mut b, Cmd::default(), 65);
            assert_eq!(b.bots[1].hp < hp, hits, "gun {gun} distance {distance}");
        }
    }
    #[test]
    fn ricochet_keeps_tangential_velocity() {
        let mut b = lane([1, 2, 0, 2, 0]);
        b.bots[0].x = -5.;
        b.bots[0].z = -3.;
        b.fire(0, true);
        let s = &mut b.shots[0];
        s.p = [-5., 0.62, -2.];
        s.home = false;
        s.v = [2., 0., 19.];
        for _ in 0..5 {
            b.projectiles();
        }
        assert!(b.shots[0].v[2] < 0.);
        assert_eq!(b.shots[0].v[0], 2.);
    }
    #[test]
    fn cluster_counts_only_one_hit_even_at_the_split_point() {
        let mut b=lane([1,2,0,5,0]);b.bots[1].z=0.85;
        let hp=b.bots[1].hp;
        b.fire(0,false);ticks(&mut b,Cmd::default(),48);
        let expected=(b.bots[0].d.p(3).n("damage")*(1.-b.bots[1].d.p(0).n("armor")/100.)).round() as i32;
        assert_eq!(hp-b.bots[1].hp,expected);
    }
    #[test]
    fn skate_carries_step_and_walker_stops_at_cover() {
        let mut distances = vec![];
        for base in [0, 2] {
            let mut b = lane([2, base, 0, 0, 0]);
            ticks(
                &mut b,
                Cmd {
                    x: 1.,
                    step: true,
                    ..Cmd::default()
                },
                1,
            );
            ticks(&mut b, Cmd::default(), 10);
            let x = b.bots[0].x;
            ticks(&mut b, Cmd::default(), 8);
            distances.push((b.bots[0].x - x).abs());
        }
        assert!(distances[0] > 0.35 && distances[1] < 0.01, "{distances:?}");
    }
    #[test]
    fn boost_profiles_change_inputs_and_flight_paths() {
        let mut b = lane([2, 2, 2, 0, 0]);
        let forward = Cmd {
            dash: true,
            z: 1.,
            ..Cmd::default()
        };
        ticks(&mut b, forward, 1);
        ticks(
            &mut b,
            Cmd {
                x: 1.,
                ..Cmd::default()
            },
            1,
        );
        let x = b.bots[0].x;
        ticks(
            &mut b,
            Cmd {
                x: -1.,
                ..Cmd::default()
            },
            5,
        );
        assert!((b.bots[0].x - x).abs() > 0.6 && b.bots[0].dz.abs() < 0.01);
        b = lane([2, 2, 4, 0, 0]);
        ticks(&mut b, forward, 1);
        ticks(&mut b, Cmd::default(), 12);
        let f = b.bots[0].fuel;
        ticks(
            &mut b,
            Cmd {
                jump: true,
                x: 1.,
                ..Cmd::default()
            },
            1,
        );
        assert_eq!(b.bots[0].act, Action::Dash);
        assert!(b.bots[0].fuel < f && b.bots[0].dx.abs() > 0.9);
        b = lane([2, 2, 5, 0, 0]);
        ticks(&mut b, forward, 1);
        ticks(
            &mut b,
            Cmd {
                rise: true,
                ..Cmd::default()
            },
            40,
        );
        assert_eq!(b.bots[0].act, Action::Dash);
        assert!(b.bots[0].y < 0.01);
        ticks(&mut b, Cmd::default(), 4);
        assert_ne!(b.bots[0].act, Action::Dash);
    }
    #[test]
    fn lift_fan_and_hover_feet_have_different_descent_controls() {
        let mut b = lane([2, 2, 3, 0, 0]);
        b.bots[0].y = 2.;
        ticks(
            &mut b,
            Cmd {
                rise: true,
                ..Cmd::default()
            },
            4,
        );
        let y = b.bots[0].y;
        ticks(&mut b, Cmd::default(), 10);
        assert!((b.bots[0].y - y).abs() < 0.01);
        b = lane([2, 5, 0, 0, 0]);
        b.bots[0].y = 3.;
        b.bots[0].vy = -3.;
        ticks(&mut b, Cmd::default(), 4);
        assert!(b.bots[0].vy >= -1.81);
        ticks(
            &mut b,
            Cmd {
                guard: true,
                ..Cmd::default()
            },
            8,
        );
        assert!(b.bots[0].vy < -3.);
    }
    #[test]
    fn shield_intercepts_off_axis_and_weight_stops_knockback() {
        for core in [4, 5] {
            let mut b = lane([2, 2, 0, 0, 0]);
            let target = &mut b.bots[1];
            target.d.parts[0] = core;
            target.x = 0.78;
            target.guard = true;
            let hp = target.hp;
            b.fire(0, false);
            let s = &mut b.shots[0];
            s.p = [0., 0.62, 2.];
            s.v = [0., 0., 19.];
            s.home = false;
            for _ in 0..14 {
                b.projectiles();
            }
            assert_eq!(b.bots[1].hp, hp, "heavy core {core} guard must fully absorb");
        }
        let mut b = lane([5, 2, 0, 0, 0]);
        ticks(&mut b, Cmd::default(), 35);
        assert!(b.bots[0].anchored());
        assert!(b.hit(1, 0, 35., 1));
        assert_eq!(b.bots[0].vz, 0.);
    }
    #[test]
    fn spring_landing_accepts_one_rebound() {
        let mut b = lane([1, 3, 0, 0, 0]);
        b.bots[0].y = 0.07;
        b.bots[0].vy = -5.;
        ticks(&mut b, Cmd::default(), 1);
        assert_eq!(b.bots[0].act, Action::Land);
        ticks(
            &mut b,
            Cmd {
                jump: true,
                ..Cmd::default()
            },
            1,
        );
        assert!(b.bots[0].vy > 7.);
        for _ in 0..95 {
            ticks(&mut b, Cmd::default(), 1);
            if b.bots[0].act == Action::Land {
                break;
            }
        }
        ticks(
            &mut b,
            Cmd {
                jump: true,
                ..Cmd::default()
            },
            1,
        );
        assert!(b.bots[0].vy <= 0.);
    }
}
