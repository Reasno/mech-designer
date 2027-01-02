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
        // Positive normal faces the direction chosen when the wall was cast.
        if offset < 0. || travel >= -0.00001 { return None; }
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
                || first_wall(&self.casts, self.tick, source.pos(), victim.pos()).is_some()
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
    fn disc_tracks_ground_strafe_but_fast_movement_evades() {
        for (action, step_x, step_y, guided, expected) in [
            (Action::Idle, 0.08, 0., false, false),
            (Action::Idle, 0.08, 0., true, true),
            (Action::Dash, 0.23, 0., true, false),
            (Action::Leap, 0.08, 0.06, true, false),
        ] {
            let mut b = drill(false, 9.);
            b.bots[0].d.parts[3] = 2;
            let hp = b.bots[1].hp;
            b.fire(0, true);
            assert!(b.shots[0].home);
            b.shots[0].home = guided;
            for _ in 0..43 {
                b.bots[1].act = action;
                b.bots[1].x += step_x;
                b.bots[1].y += step_y;
                b.tick += 1;
                b.projectiles();
            }
            println!("{action:?} guided={guided}: damage {}", hp - b.bots[1].hp);
            assert_eq!(b.bots[1].hp < hp, expected, "{action:?}, guided={guided}");
        }
    }

    #[test]
    fn cutter_hits_once_per_leg_and_catching_it_resets_only_secondary() {
        for blocked in [false, true] {
            let mut b = drill(true, 4.5);
            if blocked {
                b.special(0);
                frames(&mut b, 25);
            }
            b.bots[0].d.parts[3] = 4;
            b.bots[0].cd[0] = 0.7;
            let hp = b.bots[2].hp;
            b.fire(0, true);
            assert!(b.bots.iter().all(|bot| bot.shield == 0.));
            let cd = b.bots[0].cd[1];
            for _ in 0..58 {
                b.tick += 1;
                b.projectiles();
            }
            let damage = hp - b.bots[2].hp;
            let power = b.bots[0].d.p(3).n("sub_damage");
            assert!(damage > 0 && damage as f32 <= power * (1. - CUTTER_RETURN_SHARE));
            assert_eq!(b.bots[0].cd[1], cd);
            if !blocked {
                b.bots[0].x = 0.4;
            }
            for _ in 0..40 {
                b.tick += 1;
                b.projectiles();
            }
            assert!(b.shots.is_empty());
            assert_eq!(b.bots[0].cd[1], if blocked { cd } else { 0. });
            assert_eq!(b.bots[0].cd[0], 0.7);
            if blocked {
                assert!(b.casts[0].wall_hp < 200.);
            } else {
                let return_damage = hp - damage - b.bots[2].hp;
                println!("cutter damage: outbound {damage}, return {return_damage}");
                assert!(return_damage > damage);
                assert!(return_damage as f32 <= power * CUTTER_RETURN_SHARE);
            }
        }
    }

    #[test]
    fn main_fire_leaves_control_to_secondary() {
        for arm in [0, 2, 3, 4] {
            let mut b = drill(false, 4.5);
            b.bots[0].d.parts[3] = arm;
            let hp = b.bots[1].hp;
            b.fire(0, false);
            for _ in 0..52 {
                b.tick += 1;
                b.projectiles();
            }
            let target = &b.bots[1];
            assert!(target.hp < hp, "arm {arm}");
            assert_eq!((target.root, target.slow, target.breach), (0., 0., 0.));
        }
    }

    #[test]
    fn scatter_second_wave_reaims_after_the_first_wave() {
        let mut b = drill(false, 6.);
        b.bots[0].d.parts[3] = 5;
        let hp = b.bots[1].hp;
        b.fire(0, true);
        // Leave the first lane before it can reach us, while staying within
        // the second wave's correction cone.
        b.bots[1].x = 1.7;
        for _ in 0..43 {
            b.tick += 1;
            b.projectiles();
        }
        assert_eq!(b.releases.len(), 2);
        assert!(b.releases[0].v[0].abs() < 0.01);
        assert!(b.releases[1].v[0] > 4.);
        assert!(b.bots[1].hp < hp);
        assert!((hp - b.bots[1].hp) as f32 <= b.bots[0].d.p(3).n("sub_damage") / 2.);
        println!("scatter damage after crossing the first lane: {}", hp - b.bots[1].hp);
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
    fn shoulder_charge_continues_through_enemies_in_its_path() {
        for duo in [false, true] {
            let mut b = drill(duo, 2.1);
            let j = b.bots[0].target;
            b.bots[j].x = -0.5;
            b.bots[0].d.parts[2] = 1;
            if duo {
                b.bots[3].x = -0.35;
                b.bots[3].z = b.bots[j].z + 0.65;
                b.bots[1].x = 0.;
                b.bots[1].z = b.bots[j].z - 0.9;
            }
            let hp: Vec<_> = b.bots.iter().map(|bot| bot.hp).collect();
            b.advance(Some(Cmd { dash: true, z: 1., ..Cmd::default() }));
            for _ in 0..22 {
                if b.bots[j].act == Action::Down { break; }
                frames(&mut b, 1);
            }
            assert_eq!(b.bots[j].recovery, Some(Recovery::Launched));
            assert!(b.bots[0].shoulder_charging());
            frames(&mut b, 90);
            assert_eq!(hp[j] - b.bots[j].hp, 89, "one contact per charge");
            if duo {
                assert_eq!(hp[3] - b.bots[3].hp, 89, "second enemy on the path");
                assert_eq!(hp[1], b.bots[1].hp, "ally on the path");
            }
        }
    }

    #[test]
    fn wall_blocks_front_only_reflects_discs_and_can_break() {
        let mut b = drill(false, 5.5);
        b.special(0);
        frames(&mut b, 25);
        let center = b.casts[0].wall(b.tick).unwrap();
        assert_eq!(b.casts[0].wall_hp, 200.);
        let from = [center[0], center[1] + WALL_HEIGHT + 0.1, -2.];
        assert!(first_wall(&b.casts, b.tick, from, [from[0], from[1], 3.]).is_none());
        let start_hp = [b.bots[0].hp, b.bots[1].hp];
        b.fire(0, false);
        frames(&mut b, 22);
        assert!(b.bots[1].hp < start_hp[1]);
        assert_eq!(b.casts[0].wall_hp, 200.);
        b.bots[1].d.parts[3] = 2;
        b.fire(1, true);
        for _ in 0..14 { b.projectiles(); }
        assert!(b.shots.iter().any(|s| s.kind == 2 && s.bounce == 0 && s.v[2] > 0.));
        assert!(b.casts[0].wall_hp < 140.);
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
    fn wall_direction_stays_fixed_when_the_caster_crosses_it() {
        for friendly in [false, true] {
            let mut b = drill(true, 5.5);
            b.special(0);
            frames(&mut b, 25);
            let center = b.casts[0].wall(b.tick).unwrap();
            let shooter = if friendly { 0 } else { 2 };
            let target = if friendly { 2 } else { 0 };
            b.bots[shooter].z = center[2] + 2.;
            b.bots[target].z = center[2] - 2.;
            b.bots[shooter].target = target;
            b.bots[shooter].d.parts[4] = 2;
            let hp = b.bots[target].hp;
            b.special(shooter);
            let age = b.casts[1].final_age();
            frames(&mut b, age as usize + 1);
            assert_eq!(b.bots[target].hp, hp);
            assert!((b.casts[1].end[2] - center[2]).abs() < 0.01);
            assert_eq!(b.casts[0].wall_hp, 0.);
        }
    }

    #[test]
    fn overdrive_quarters_both_firing_intervals_on_misses() {
        for (alt, cooldown) in [(false, "cooldown"), (true, "sub_cd")] {
            let base = drill(false, 15.).bots[0].d.p(3).n(cooldown);
            let interval = |overdrive| {
                let mut b = drill(false, 15.);
                b.bots[0].d.parts[4] = 5;
                if overdrive {
                    b.special(0);
                    frames(&mut b, 65);
                    assert!(b.bots[0].overdrive > 6.);
                }
                let hp = b.bots[1].hp;
                let cmd = Cmd { shoot: !alt, sub: alt, ..Cmd::default() };
                b.advance(Some(cmd));
                let born = b.tick;
                let slot = usize::from(alt);
                for _ in 0..240 {
                    let before = b.bots[0].cd[slot];
                    b.advance(Some(cmd));
                    if b.bots[0].cd[slot] > before {
                        assert_eq!(b.bots[1].hp, hp);
                        return (b.tick - born) as f32 * DT;
                    }
                }
                panic!("weapon did not recharge");
            };
            let (normal, accelerated) = (interval(false), interval(true));
            println!("overdrive {}: {normal:.3}s → {accelerated:.3}s", if alt { "R1" } else { "A" });
            assert!((normal - base).abs() <= DT + 0.001);
            assert!((accelerated - base / 4.).abs() <= DT + 0.001);
        }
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
    fn weight_and_propulsion_produce_distinct_control_and_wall_matchups() {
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
