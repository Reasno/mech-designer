use super::*;

// One committed step, then contact. Turning and guarding resume after recovery.
pub const SHIELD_CONTACT: u32 = 7;
pub const SHIELD_RECOVERY: u32 = 23;
const STEP_SPEED: f32 = 5.4;
const SHOVE: MeleeBeat = MeleeBeat {
    hit: SHIELD_CONTACT,
    link: 0,
    end: SHIELD_RECOVERY,
    reach: 1.62,
    damage: 46.,
    drive: 1.25,
    knockback: 8.2,
    finisher: false,
};

impl Bot {
    pub fn shield_counter_ready(&self) -> bool {
        self.d.parts[0] == 4
            && self.counter > 0.
            && self.alive()
            && !self.hot
            && self.act == Action::Idle
    }
    pub fn shield_age(&self, tick: u32) -> u32 {
        tick.saturating_sub(self.equipment.shield_born)
    }
    pub(super) fn push_off(&mut self, tick: u32) {
        self.equipment.shield_born = tick;
        self.counter = 0.;
        self.guard = false;
        self.protect = 0.;
        self.act = Action::ShieldBash;
        self.hold = SHIELD_RECOVERY as f32 * DT;
        self.vx = 0.;
        self.vz = 0.;
    }
    pub(super) fn shield_step(&self, tick: u32) -> (f32, f32) {
        let speed = if self.shield_age(tick) < SHIELD_CONTACT {
            STEP_SPEED
        } else {
            0.
        };
        (self.yaw.sin() * speed, self.yaw.cos() * speed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn duel() -> Battle {
        let mut d = Design::default();
        d.parts[0] = 4;
        let mut b = Battle::new(0, vec![d, Design::target()], 62);
        b.drill = true;
        for (i, u) in b.bots.iter_mut().enumerate() {
            u.z = if i == 0 { -2. } else { 0.03 };
            u.x = 0.;
            u.protect = 0.;
        }
        b
    }
    fn input(guard: bool, melee: bool) -> Cmd {
        Cmd {
            guard,
            melee,
            ..Default::default()
        }
    }
    fn ticks(b: &mut Battle, c: Cmd, n: u32) {
        for _ in 0..n {
            b.advance(Some(c))
        }
    }
    fn block(b: &mut Battle) {
        // Hold past the 0.2 s tap-parry window so this helper tests ordinary block.
        ticks(b, input(true, false), 13);
        assert!(!b.hit(1, 0, 70., 20));
        assert!(b.bots[0].shield_counter_ready());
    }
    #[test]
    fn solo_shield_spends_one_block_for_auto_shove_or_ranged_shot() {
        // Close, visible foe: the counter auto-shoves without a melee press.
        let mut b = duel();
        let hp = b.bots[0].hp;
        let target = b.bots[1].hp;
        let z = b.bots[1].z;
        block(&mut b);
        b.advance(Some(input(true, false)));
        assert_eq!(b.bots[0].act, Action::ShieldBash);
        ticks(&mut b, input(true, false), 28);
        let push = b.bots[1].z - z;
        assert_eq!(b.bots[0].counter, 0.);
        assert!(push > 0.85 && b.bots[1].hp < target);
        // The same block cannot fund a second shove.
        b.advance(Some(input(true, true)));
        assert_ne!(b.bots[0].act, Action::ShieldBash);
        assert_eq!(b.bots[0].hp, hp);

        // Foe outside the auto range: hold guard, keep the counter, and spend
        // it on the boosted shot instead of an empty shove.
        let mut b = duel();
        b.bots[1].z = 4.;
        let target = b.bots[1].hp;
        block(&mut b);
        b.advance(Some(input(true, false)));
        assert_ne!(b.bots[0].act, Action::ShieldBash);
        assert!(b.bots[0].shield_counter_ready());
        b.advance(Some(Cmd {
            shoot: true,
            ..Default::default()
        }));
        assert!(b.shots[0].damage > b.bots[0].d.p(3).n("damage"));
        assert_eq!(b.bots[0].counter, 0.);
        assert_eq!(b.bots[1].hp, target);
    }
    #[test]
    fn only_a_successful_front_block_opens_the_shove() {
        for (core, side, fuel, power) in [
            (4, true, 90., 70.),
            (4, false, 6., 70.),
            (4, false, 90., 10.),
            (5, false, 90., 70.),
        ] {
            let mut b = duel();
            b.bots[0].d.parts[0] = core;
            b.bots[0].fuel = fuel;
            ticks(&mut b, input(true, false), 13);
            let hp = b.bots[0].hp;
            let p = b.bots[0].pos();
            b.hit_at(
                1,
                0,
                power,
                3,
                p,
                if side { [1., 0., 0.] } else { [0., 0., -1.] },
                false,
            );
            assert!(!b.bots[0].shield_counter_ready());
            if side {
                assert!(hp - b.bots[0].hp >= 60);
            }
            b.advance(Some(input(true, true)));
            assert_ne!(b.bots[0].act, Action::ShieldBash);
        }
        let mut b = duel();
        block(&mut b);
        ticks(&mut b, input(true, false), 53);
        b.advance(Some(input(true, true)));
        assert_ne!(b.bots[0].act, Action::ShieldBash);
    }
    #[test]
    fn sidestep_cover_or_interruption_beats_the_committed_shove() {
        for scenario in 0..3 {
            let mut b = duel();
            block(&mut b);
            if scenario == 1 {
                // Face the near edge of the central practice block.
                b.bots[0].x = -5.;
                b.bots[0].z = -1.61;
                b.bots[1].x = -5.;
                b.bots[1].z = -0.6;
            }
            let hp = b.bots[1].hp;
            b.advance(Some(input(true, true)));
            assert_eq!(b.bots[0].act, Action::ShieldBash);
            match scenario {
                0 => {
                    b.bots[1].x = 1.4;
                    b.bots[1].z = -1.6;
                }
                2 => {
                    assert!(b.hit(1, 0, 40., 31));
                    assert_eq!(b.bots[0].act, Action::Stagger);
                }
                _ => {}
            }
            ticks(&mut b, Cmd::default(), 28);
            assert_eq!(b.bots[1].hp, hp);
            if scenario == 1 {
                assert!(b.bots[0].z < -1.3);
            }
        }
    }
    #[test]
    fn wide_shield_screens_a_teammate_in_doubles() {
        for defending in [false, true] {
            let mut roster = vec![Design::default(); 4];
            roster[0].parts[0] = 4;
            roster[2].parts[3] = 0;
            let mut b = Battle::new(0, roster, 9);
            for (i, (x, z)) in [(0.72, 0.), (0., -1.5), (0., 4.), (6., 5.)]
                .into_iter()
                .enumerate()
            {
                let u = &mut b.bots[i];
                u.x = x;
                u.z = z;
                u.protect = 0.;
            }
            b.bots[0].yaw = 0.;
            b.bots[0].guard = defending;
            b.bots[2].target = 1;
            let hp = b.bots[1].hp;
            b.fire(2, false);
            for _ in 0..25 {
                b.projectiles();
            }
            assert_eq!(b.bots[1].hp == hp, defending);
            assert_eq!(b.bots[0].shield_counter_ready(), defending);
        }
    }
}
impl Battle {
    pub(super) fn shield_contacts(&mut self) {
        for i in 0..self.bots.len() {
            let a = &self.bots[i];
            if !a.alive()
                || a.act != Action::ShieldBash
                || a.shield_age(self.tick) != SHIELD_CONTACT
            {
                continue;
            }
            let (fx, fz) = a.yaw.sin_cos();
            let target = self
                .bots
                .iter()
                .enumerate()
                .filter_map(|(j, b)| {
                    let (x, z) = (b.x - a.x, b.z - a.z);
                    let d = x.hypot(z);
                    (a.team != b.team
                        && b.alive()
                        && d <= SHOVE.reach
                        && (d < 0.01 || x * fx + z * fz >= 0.72 * d)
                        && (b.y - a.y).abs() < 0.86
                        && arena::clear(self.cover.layout(self.map), a.pos(), b.pos()))
                    .then_some((j, d))
                })
                .min_by(|a, b| a.1.total_cmp(&b.1));
            if let Some((j, _)) = target {
                self.hit_direct(i, j, SHOVE.damage, self.tick * 4 + i as u32, Some(&SHOVE));
            }
        }
    }
}
