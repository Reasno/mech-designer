use super::*;

const PULL_SPEED: f32 = 22.;
const PULL_GAP: f32 = 1.3;
pub const WALL_HALF_WIDTH: f32 = 1.8;
pub const WALL_HEIGHT: f32 = 1.95;
pub const WALL_TICKS: u32 = 420;

pub(super) fn first_wall(
    casts: &[Cast],
    tick: u32,
    start: [f32; 3],
    end: [f32; 3],
) -> Option<(usize, f32, [f32; 3])> {
    casts.iter().enumerate().filter_map(|(index, wall)| {
        let center = wall.wall(tick)?;
        let (x, z) = wall.yaw.sin_cos();
        let offset = (start[0] - center[0]) * x + (start[2] - center[2]) * z;
        let travel = (end[0] - start[0]) * x + (end[2] - start[2]) * z;
        if travel.abs() < 0.00001 { return None; }
        let t = -offset / travel;
        if !(0. ..=1.).contains(&t) { return None; }
        let q = techniques::forward(start, end, t);
        let side = (q[0] - center[0]) * z - (q[2] - center[2]) * x;
        (side.abs() <= WALL_HALF_WIDTH && (0. ..=WALL_HEIGHT).contains(&(q[1] - center[1])))
            .then_some((index, t, q))
    }).min_by(|a, b| a.1.total_cmp(&b.1))
}

impl Battle {
    pub(super) fn attach_tether(&mut self, owner: usize, target: usize) {
        let source = &self.bots[owner];
        let victim = &self.bots[target];
        if !source.alive() || !victim.alive() || victim.act == Action::Down
            || victim.burst_super_armor() || victim.anchored()
            || self.tick < victim.equipment.hook_recover_until
            || dist(source, victim) <= PULL_GAP
            || (source.y - victim.y).abs() >= 1.5
            || (self.training && target != 0)
        {
            return;
        }
        let b = &mut self.bots[target];
        b.vx = 0.;
        b.vz = 0.;
        b.equipment.tether = Some((owner, b.d.hook_pull_limit()));
        b.equipment.hook_recover_until = self.tick + 90;
        self.bots[owner].equipment.hook_follow = Some((target, self.tick + 54));
    }

    pub(super) fn advance_tethers(&mut self) {
        let map = self.cover.layout(self.map);
        for target in 0..self.bots.len() {
            let Some((owner, remaining)) = self.bots[target].equipment.tether.take() else { continue; };
            let source = &self.bots[owner];
            let victim = &self.bots[target];
            if !source.alive() || !victim.alive() || victim.act == Action::Down
                || victim.guard || victim.protect > 0.
                || (source.y - victim.y).abs() >= 1.5
                || !arena::clear(map, victim.pos(), source.pos())
                || first_wall(&self.casts, self.tick, victim.pos(), source.pos()).is_some()
            {
                continue;
            }
            let (x, z) = (source.x - victim.x, source.z - victim.z);
            let distance = x.hypot(z);
            let step = (distance - PULL_GAP).min(PULL_SPEED * DT).min(remaining);
            if step <= 0.001 { continue; }
            let victim = &mut self.bots[target];
            let (nx, nz) = arena::move_axis(map, victim.x, victim.y, victim.z,
                x * step / distance, z * step / distance);
            let moved = (nx - victim.x).hypot(nz - victim.z);
            (victim.x, victim.z) = (nx, nz);
            victim.vx = 0.;
            victim.vz = 0.;
            if moved > 0.001 && remaining - moved > 0.001 && distance - moved > PULL_GAP + 0.001 {
                victim.equipment.tether = Some((owner, remaining - moved));
            }
        }
    }

    pub(super) fn refund_weapon(&mut self, owner: usize, alt: bool) {
        let bot = &mut self.bots[owner];
        let opposite = usize::from(!alt);
        if !bot.alive() || bot.overdrive <= 0. || bot.cd[opposite] <= 0. { return; }
        let base = bot.d.p(3).n(if alt { "cooldown" } else { "sub_cd" });
        bot.cd[opposite] = (bot.cd[opposite] - base * 0.75).max(0.);
        bot.overdrive = 0.;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drill(duo: bool, gap: f32) -> Battle {
        let design = Design { parts: [3, 2, 0, 6, 4], ..Design::default() };
        let dummy = Design::target();
        let roster = if duo {
            vec![design, dummy.clone(), dummy.clone(), dummy]
        } else {
            vec![design, dummy]
        };
        let mut b = Battle::new(0, roster, 70);
        b.drill = true;
        let target = if duo { 2 } else { 1 };
        b.bots[0].target = target;
        for (i, bot) in b.bots.iter_mut().enumerate() {
            bot.x = if i == 0 || i == target { 0. } else { 9. };
            bot.z = if bot.team == 0 { -2. } else { gap - 2. };
        }
        b
    }

    fn frames(b: &mut Battle, n: usize) {
        for _ in 0..n { b.advance(Some(Cmd::default())); }
    }

    #[test]
    fn hook_pulls_into_melee_range_and_respects_defenses() {
        for duo in [false, true] {
            for defense in ["open", "guard", "shield", "dodge", "out of range"] {
                let mut b = drill(duo, if defense == "out of range" { 9.2 } else { 6. });
                let j = b.bots[0].target;
                b.bots[j].d.parts[2] = 0;
                let start = b.bots[j].z;
                let hp = b.bots[j].hp;
                b.fire(0, true);
                for _ in 0..54 {
                    let target = &mut b.bots[j];
                    if defense == "guard" {
                        target.guard = true;
                        target.yaw = std::f32::consts::PI;
                        target.fuel = 90.;
                    }
                    if defense == "shield" { target.shield = 96.; }
                    if defense == "dodge" && b.shots.first().is_some_and(|s| s.age > 0.) {
                        target.x += 0.08;
                    }
                    b.tick += 1;
                    b.advance_tethers();
                    b.projectiles();
                }
                let pulled = start - b.bots[j].z;
                if defense == "open" {
                    let gap = dist(&b.bots[0], &b.bots[j]);
                    println!("hook duo={duo}: damage {}, pull {pulled:.2}H, final gap {gap:.2}H", hp - b.bots[j].hp);
                    assert!((4.65..4.75).contains(&pulled));
                    assert!((PULL_GAP - 0.001..PULL_GAP + 0.001).contains(&gap));
                    b.attach_tether(0, j);
                    assert!(b.bots[j].grapple_owner().is_none());
                    b.bots[0].act = Action::Idle;
                    b.bots[0].hold = 0.;
                    b.advance(Some(Cmd { melee: true, ..Cmd::default() }));
                    let before = b.bots[j].hp;
                    frames(&mut b, 6);
                    assert!(b.bots[j].hp < before);
                } else {
                    assert_eq!(pulled, 0., "{defense}");
                }
            }
        }
    }

    #[test]
    fn shoulder_contact_automatically_lands_one_lateral_strike() {
        for duo in [false, true] {
            let mut b = drill(duo, 2.1);
            let j = b.bots[0].target;
            b.bots[j].x = 0.6;
            let start = b.bots[j].pos();
            let hp = b.bots[j].hp;
            b.advance(Some(Cmd { dash: true, z: 1., ..Cmd::default() }));
            for _ in 0..22 {
                if b.bots[0].shoulder_striking() { break; }
                frames(&mut b, 1);
            }
            assert!(b.bots[0].shoulder_striking(), "dash contacts the right shoulder");
            let shifted = (b.bots[j].x - start[0]).hypot(b.bots[j].z - start[2]);
            let damage = hp - b.bots[j].hp;
            println!("shoulder duo={duo}: {damage} damage, {shifted:.2}H lateral shove");
            assert!(damage >= 80 && (1.95..2.05).contains(&shifted));
            frames(&mut b, 24);
            assert!(!b.bots[0].shoulder_striking());
            assert_eq!(hp - b.bots[j].hp, damage);
        }
    }

    #[test]
    fn wall_blocks_both_sides_reflects_discs_and_can_break() {
        let mut b = drill(false, 5.5);
        b.special(0);
        frames(&mut b, 25);
        let center = b.casts[0].wall(b.tick).unwrap();
        assert_eq!(b.casts[0].wall_hp, 200.);
        let from = [center[0], center[1] + WALL_HEIGHT + 0.1, -2.];
        assert!(first_wall(&b.casts, b.tick, from, [from[0], from[1], 3.]).is_none());
        let start_hp = [b.bots[0].hp, b.bots[1].hp];
        for i in 0..2 {
            b.fire(i, false);
            frames(&mut b, 22);
            assert_eq!([b.bots[0].hp, b.bots[1].hp], start_hp);
        }
        assert!(b.casts[0].wall_hp < 140.);
        b.bots[0].d.parts[3] = 2;
        b.fire(0, true);
        for _ in 0..10 { b.projectiles(); }
        assert!(b.shots.iter().any(|s| s.kind == 2 && s.bounce == 0 && s.v[2] < 0.));
        b.bots[1].d.parts[4] = 2;
        b.special(1);
        let final_age = b.casts[1].final_age();
        frames(&mut b, final_age as usize + 1);
        assert!(b.casts[0].wall(b.tick).is_none());
        assert_eq!(b.bots[0].hp, start_hp[0]);
        assert!((b.casts[1].end[2] - center[2]).abs() < 0.01);
        for _ in 0..36 { b.advance(Some(Cmd { z: 1., ..Cmd::default() })); }
        assert!(b.bots[0].z > center[2]);
    }

    #[test]
    fn overdrive_spends_once_on_confirmed_other_trigger() {
        let mut b = drill(false, 5.5);
        b.bots[0].d.parts[4] = 5;
        b.special(0);
        frames(&mut b, 58);
        let armed = b.bots[0].overdrive;
        b.fire(0, false);
        frames(&mut b, 20);
        assert!(b.bots[0].overdrive > 0. && b.bots[0].overdrive < armed);
        b.bots[0].cd[1] = b.bots[0].d.p(3).n("sub_cd");
        b.bots[1].shield = 64.;
        b.bots[1].shield_t = 2.;
        b.fire(0, false);
        frames(&mut b, 20);
        assert!(b.bots[0].overdrive > 0.);
        assert!((b.bots[0].cd[1] - (3.2 - 20. * DT)).abs() < 0.001);
        b.bots[1].shield = 0.;
        let before = b.bots[0].cd[1];
        b.fire(0, false);
        frames(&mut b, 20);
        let refund = before - b.bots[0].cd[1] - 20. * DT;
        println!("overdrive: R1 cooldown refunded {refund:.3}s ({:.3}s remain)", b.bots[0].cd[1]);
        assert!((refund - 2.4).abs() < 0.001);
        assert_eq!(b.bots[0].overdrive, 0.);
        let remaining = b.bots[0].cd[1];
        b.fire(0, false);
        frames(&mut b, 20);
        assert!((b.bots[0].cd[1] - (remaining - 20. * DT).max(0.)).abs() < 0.001);
    }

    #[test]
    fn main_fire_pressure_over_ten_seconds() {
        for arm in 0..7 {
            let mut b = drill(false, 5.5);
            b.bots[0].d.parts = [2, 2, 0, arm, 2];
            let hp = b.bots[1].hp;
            for _ in 0..600 { b.advance(Some(Cmd { shoot: true, ..Cmd::default() })); }
            let damage = hp - b.bots[1].hp;
            println!("arm {arm} A only: {damage} damage in 10s");
            assert!((100..=340).contains(&damage));
        }
    }

    #[test]
    fn weight_and_propulsion_produce_distinct_control_and_shield_matchups() {
        for (core, drive, expected) in [
            (0, 0, [1.0075, 1.69, 6.8, 160.]),
            (2, 0, [1.55, 2.6, 5.2, 200.]),
            (4, 0, [2.4025, 4.03, 2.6, 300.]),
            (0, 4, [0.7254, 1.2168, 4.896, 160.]),
            (4, 5, [2.6908, 4.5136, 2.444, 300.]),
        ] {
            let mut b = drill(false, 8.2);
            b.bots[1].d.parts = [core, 2, drive, 4, 4];
            b.bots[1].apply_root(PULSE_ROOT);
            b.bots[1].apply_slow(2.6, 0.38);
            let mut observed = [b.bots[1].root, b.bots[1].slow, 0., 0.];
            let start = b.bots[1].z;
            b.fire(0, true);
            frames(&mut b, 60);
            observed[2] = start - b.bots[1].z;
            b.special(1);
            frames(&mut b, 25);
            observed[3] = b.casts[0].wall_hp;
            println!("core {core} drive {drive}: root {:.2}s, slow {:.2}s, pull {:.2}H, wall {:.0}",
                observed[0], observed[1], observed[2], observed[3]);
            for (observed, expected) in observed.into_iter().zip(expected) {
                assert!((observed - expected).abs() < 0.01);
            }
            b.fire(1, true);
            assert_eq!(b.bots[1].shield, 64. * b.bots[1].d.shield_capacity_scale());
            let hp = b.bots[1].hp;
            // The same hit breaks a light bubble, while the heavy bubble stops it.
            assert_eq!(b.hit(0, 1, 80., 42), core < 4);
            assert_eq!(b.bots[1].hp == hp, core >= 4);
        }
    }

    #[test]
    fn ranged_firepower_uses_launch_altitude_for_shots_and_beams() {
        for beam in [false, true] {
            let mut hits = vec![];
            for (source, target) in [(0., 2.1), (0., 0.), (2.1, 0.)] {
                let mut b = drill(false, 5.5);
                b.bots[0].y = source;
                b.bots[1].y = target;
                let hp = b.bots[1].hp;
                if beam {
                    b.bots[0].d.parts[4] = 2;
                    b.special(0);
                    b.bots[0].y = target;
                    let release = b.casts[0].final_age();
                    for tick in 1..=release {
                        b.tick = tick;
                        b.advance_casts();
                    }
                } else {
                    b.bots[0].d.parts[3] = 0;
                    b.fire(0, false);
                    b.projectiles();
                    b.bots[0].y = target;
                    for _ in 0..30 { b.projectiles(); }
                }
                hits.push(hp - b.bots[1].hp);
            }
            println!("beam={beam}, uphill/level/downhill damage: {hits:?}");
            let base = if beam { 220. } else { 32. };
            let expected = [0.75, 1., 1.25].map(|scale| (base * scale * 0.94_f32).round() as i32);
            assert_eq!(hits, expected);
        }
        assert_eq!(height_firepower(0.3), 1.);
        assert!(height_firepower(1.) > 1. && height_firepower(1.) < 1.25);
    }
}
