use super::*;

// Same measured action in each roster size; isolate equipment from AI decisions.
fn rig(parts: [u8; 5], duo: bool) -> Battle {
    let mut roster = vec![Design::default(); if duo { 4 } else { 2 }];
    roster[0].parts = parts;
    let mut b = Battle::new(0, roster, 14);
    b.drill = true;
    let target = b.bots[0].target;
    for (i, u) in b.bots.iter_mut().enumerate() {
        (u.x, u.z) = if i == 0 {
            (0., -4.)
        } else if i == target {
            (0., 4.)
        } else {
            (9., 6. + i as f32)
        };
        u.protect = 0.;
    }
    b
}
fn run(b: &mut Battle, cmd: Cmd, n: usize) {
    for _ in 0..n {
        b.advance(Some(cmd))
    }
}
#[test]
fn first_paid_hit_marks_armor_in_body_space_and_respawn_clears_the_mark() {
    let mut b=rig([2,2,0,0,0],false);
    let fresh=b.bots[1].scar;
    b.bots[1].shield=90.;
    b.hit(0,1,30.,1);
    assert_eq!(b.bots[1].scar,fresh);
    b.bots[1].shield=0.;
    b.bots[0].x=2.; b.bots[0].z=b.bots[1].z;
    b.hit(0,1,100.,2);
    let mark=b.bots[1].scar;
    assert_ne!(mark,fresh);
    b.bots[1].yaw+=1.2;
    b.hit(0,1,40.,3);
    assert_eq!(b.bots[1].scar,mark);
    b.bots[1].dead=DT; b.bots[1].respawn_hp=b.bots[1].max;
    b.revive(1); assert_eq!(b.bots[1].scar,fresh);
}
#[test]
fn destroyed_cover_opens_fire_and_walking_for_that_match_only() {
    for map in 0..3 {
        let mut b=rig([2,2,1,3,0],false);b.map=map;
        let a=arena::CRATES[map][0];
        for (i,bot) in b.bots.iter_mut().enumerate(){
            bot.x=a[0];bot.z=a[1]+if i==0 {-2.6}else{2.6};bot.yaw=0.;
        }
        let hp=b.bots[1].hp;
        let damage = b.bots[0].d.p(3).n("damage") as i32;
        let shots = (arena::COVER_HP as i32 + damage - 1) / damage;
        for n in 0..shots {
            b.fire(0,false);run(&mut b,Cmd::default(),25);
            assert_eq!(b.bots[1].hp,hp);
            assert_eq!(b.cover.hp[0], (i32::from(arena::COVER_HP) - damage * (n + 1)).max(0) as u16);
        }
        assert!(arena::walk_clear(b.cover.layout(map),[a[0],a[1]-1.2],[a[0],a[1]+1.2],0.));
        assert!(!arena::walk_clear(arena::Cover::default().layout(map),[a[0],a[1]-1.2],[a[0],a[1]+1.2],0.));
        b.fire(0,false);run(&mut b,Cmd::default(),24);assert!(b.bots[1].hp<hp);
    }
}
#[test]
fn melee_and_charged_beam_can_break_an_obstructing_panel() {
    let mut b=rig([2,2,1,0,2],false);
    let a=arena::CRATES[0][0];
    b.bots[0].x=a[0];b.bots[0].z=a[1]-1.45;b.bots[0].yaw=0.;
    b.bots[1].x=a[0];b.bots[1].z=a[1]+2.8;
    b.advance(Some(Cmd{melee:true,..Default::default()}));run(&mut b,Cmd::default(),30);
    assert!(b.cover.hp[0]>0 && b.cover.hp[0]<arena::COVER_HP);
    let hp=b.bots[1].hp;b.special(0);run(&mut b,Cmd::default(),80);
    assert_eq!(b.cover.hp[0],0);assert_eq!(b.bots[1].hp,hp);
}
#[test]
fn core_signature_is_available_without_a_wingman() {
    for duo in [false, true] {
        let mut b = rig([0, 2, 0, 0, 0], duo);
        let j = b.bots[0].target;
        b.bots[0].x = 3.;
        b.bots[0].z = 4.;
        b.bots[j].yaw = 0.;
        // Keep the opponent fixed in its original facing for the scanning pass.
        for _ in 0..18 {
            b.bots[j].yaw = 0.;
            b.advance(Some(Cmd::default()));
        }
        assert!(b.bots[0].survey_lock());
        b.bots[0].z = -4.;
        b.bots[0].x = 0.;
        b.bots[j].yaw = 0.;
        b.advance(Some(Cmd::default()));
        assert!(!b.bots[0].survey_lock());
        let mut b = rig([1, 2, 0, 0, 0], duo);
        b.bots[0].x = -1.1;
        b.bots[0].z = 4.;
        b.bots[j].yaw = 0.;
        b.advance(Some(Cmd {
            x: 1.,
            ..Default::default()
        }));
        b.bots[j].yaw = 0.;
        b.bots[0].x = 1.1;
        b.advance(Some(Cmd {
            x: 1.,
            ..Default::default()
        }));
        assert!(b.bots[0].equipment.brake > 0.);
        let mut b = rig([2, 2, 0, 0, 0], duo);
        b.fire(0, false);
        let old = b.bots[0].cd[0];
        b.fire(0, true);
        assert!((old - b.bots[0].cd[0] - 0.18).abs() < 0.001);
        let mut b = rig([3, 2, 0, 0, 0], duo);
        b.bots[j].x = 0.52;
        b.bots[j].z = -3.6;
        b.advance(Some(Cmd {
            dash: true,
            z: 1.,
            ..Default::default()
        }));
        assert!(b.bots[0].shoulder_charging());
        assert_eq!(b.bots[j].recovery, Some(Recovery::Launched));
        for core in [4, 5] {
            let mut b = rig([core, 2, 0, 0, 0], duo);
            run(&mut b, Cmd::default(), 36);
            if core == 5 {
                assert!(b.bots[0].anchored());
                b.hit(j, 0, 70., 17);
                assert_eq!(b.bots[0].vz, 0.);
            } else {
                b.advance(Some(Cmd {
                    guard: true,
                    ..Default::default()
                }));
                b.hit(j, 0, 70., 17);
                b.advance(Some(Cmd {
                    guard: true,
                    melee: true,
                    ..Default::default()
                }));
                assert_eq!(b.bots[0].act, Action::ShieldBash);
            }
        }
    }
}
#[test]
fn iron_shoulder_replaces_the_second_confirmed_melee_beat() {
    for (core, middle) in [(2, 1), (3, SHOULDER_BEAT)] {
        let mut battle = rig([core, 2, 1, 0, 0], false);
        battle.bots[1].z = -2.7;
        let mut beats = Vec::new();
        let mut hp = battle.bots[1].hp;
        for _ in 0..48 {
            battle.advance(Some(Cmd { melee: true, ..Default::default() }));
            if battle.bots[1].hp < hp {
                beats.push(battle.bots[0].melee_step);
                hp = battle.bots[1].hp;
            }
        }
        assert_eq!(beats, [0, middle, 2]);
        assert_eq!(battle.bots[1].recovery, Some(Recovery::Launched));
    }
}

#[test]
fn every_core_and_drive_shortens_landing_after_a_leap_or_dive() {
    let short = (crate::parts::DB.slots[1][5].n("landing") + 0.14) * 0.45;
    for core in 0..6 {
        for drive in 0..6 {
            for second_b in [None, Some(7), Some(28)] {
                let mut battle = rig([core, 5, drive, 0, 0], false);
                // The floating base must not turn the dive into a glide.
                battle.advance(Some(Cmd { jump: true, rise: true, ..Default::default() }));
                let mut dove = false;
                let mut landing = None;
                let mut apex: f32 = 0.;
                let start = battle.bots[0].z;
                for tick in 1..180 {
                    battle.advance(Some(Cmd {
                        x: if tick == 28 { 1. } else { 0. },
                        jump: second_b == Some(tick),
                        leap: second_b == Some(7) && tick == 7,
                        dive: second_b == Some(28) && tick == 28,
                        rise: tick < 22 || second_b == Some(tick),
                        ..Default::default()
                    }));
                    let player = &battle.bots[0];
                    apex = apex.max(player.y);
                    if player.diving() {
                        dove = true;
                        assert!(player.vy < -10.);
                        assert!(player.vz > 0. && player.vx.abs() < 0.01, "dive aims at the target");
                    }
                    if player.act == Action::Land {
                        landing = Some(player.land_span);
                        break;
                    }
                }
                assert_eq!(dove, second_b == Some(28), "core {core}, drive {drive}");
                let landing = landing.expect("lands after the maneuver");
                if second_b.is_some() {
                    assert!((landing - short).abs() < 0.001, "core {core}, drive {drive}: {landing}");
                } else {
                    assert!(landing > short, "core {core}, drive {drive}: {landing}");
                }
                if second_b == Some(7) {
                    assert!(apex > 2.5, "leap has a high arc: {apex}");
                    assert!(battle.bots[0].z - start > 4., "leap closes distance");
                }
            }
        }
    }
}

#[test]
fn iron_shoulder_leap_stops_in_melee_range_without_ramming_and_can_dive() {
    for dive in [false, true] {
        let mut battle = rig([3, 2, 1, 0, 0], false);
        battle.bots[1].z = 0.;
        let hp = battle.bots[1].hp;
        battle.advance(Some(Cmd { jump: true, ..Default::default() }));
        run(&mut battle, Cmd::default(), 6);
        battle.advance(Some(Cmd { jump: true, leap: true, ..Default::default() }));
        run(&mut battle, Cmd::default(), 23);
        assert_eq!(battle.bots[0].act, Action::Leap);
        if dive {
            battle.advance(Some(Cmd { jump: true, dive: true, ..Default::default() }));
            assert!(battle.bots[0].diving());
        } else {
            run(&mut battle, Cmd::default(), 55);
            assert_eq!(battle.bots[1].hp, hp);
            assert!((battle.bots[0].z + 1.15).abs() < 0.05);
        }
    }
}

#[test]
fn iron_shoulder_holding_l2_rams_at_melee_range_without_b() {
    for (core, held) in [(3, true), (3, false), (2, true)] {
        let mut battle = rig([core, 2, 1, 0, 0], false);
        battle.bots[1].z = -2.85;
        let hp = battle.bots[1].hp;
        battle.advance(Some(Cmd { step: true, step_held: true, ..Default::default() }));
        assert_eq!(battle.bots[1].hp, hp);
        run(&mut battle, Cmd { step_held: held, ..Default::default() }, 18);
        let hits = core == 3 && held;
        assert_eq!(battle.bots[1].hp < hp, hits);
        assert_eq!(battle.bots[1].recovery, hits.then_some(Recovery::Launched));
    }
}

#[test]
fn late_airborne_press_takes_priority_over_twin_pulse() {
    let mut battle = rig([2, 2, 4, 0, 0], false);
    battle.bots[0].y = 3.;
    battle.advance(Some(Cmd { dash: true, ..Default::default() }));
    assert!(battle.bots[0].equipment.pulse > 0.);
    battle.advance(Some(Cmd { jump: true, dive: true, ..Default::default() }));
    assert!(battle.bots[0].diving());
    assert_eq!(battle.bots[0].equipment.pulse, 0.);
}

#[test]
fn dive_stops_at_close_enemy_and_only_iron_shoulder_knocks_it_down() {
    for (core, protected) in [(2, false), (3, false), (3, true)] {
        let mut battle = rig([core, 2, 1, 0, 0], false);
        battle.bots[0].y = 2.5;
        battle.bots[1].z = -3.65;
        if protected {
            battle.bots[1].shield = 200.;
            battle.bots[1].shield_t = 1.;
        }
        let hp = battle.bots[1].hp;
        battle.advance(Some(Cmd { jump: true, dive: true, ..Default::default() }));
        run(&mut battle, Cmd::default(), 16);
        assert_eq!(battle.bots[1].recovery, (core == 3 && !protected).then_some(Recovery::Launched));
        assert_eq!(battle.bots[1].hp < hp, core == 3 && !protected);
        assert!(battle.bots[0].z <= -3.64);
        assert_eq!(battle.bots[0].act, Action::Land);
    }
}

#[test]
fn six_bases_change_the_response_to_movement_in_both_modes() {
    let forward = Cmd {
        z: 1.,
        ..Default::default()
    };
    for duo in [false, true] {
        for k in 0..6 {
            let mut b = rig([2, k, 0, 0, 0], duo);
            match k {
                0 => {
                    b.advance(Some(Cmd {
                        step: true,
                        x: 1.,
                        ..Default::default()
                    }));
                    run(&mut b, Cmd::default(), 13);
                    assert!(b.bots[0].vx.abs() > 3.);
                }
                1 => {
                    run(&mut b, forward, 40);
                    assert!(b.bots[0].vz > 5.5);
                    let rolling = b.bots[0].vz;
                    run(
                        &mut b,
                        Cmd {
                            x: 1.,
                            ..Default::default()
                        },
                        6,
                    );
                    assert!(b.bots[0].vx.hypot(b.bots[0].vz) < rolling * 0.9);
                }
                2 => {
                    run(&mut b, forward, 12);
                    b.advance(Some(Cmd::default()));
                    assert_eq!(b.bots[0].vz, 0.);
                }
                3 => {
                    b.bots[0].y = 0.06;
                    b.bots[0].vy = -5.;
                    b.advance(Some(Cmd::default()));
                    b.advance(Some(Cmd {
                        jump: true,
                        ..Default::default()
                    }));
                    assert!(b.bots[0].vy > 7.);
                }
                4 => {
                    run(&mut b, forward, 24);
                    run(
                        &mut b,
                        Cmd {
                            z: -1.,
                            ..Default::default()
                        },
                        5,
                    );
                    assert!(b.bots[0].vz > 0.);
                }
                _ => {
                    b.bots[0].y = 2.;
                    b.bots[0].vy = -3.;
                    b.advance(Some(Cmd::default()));
                    assert!(b.bots[0].vy >= -1.81);
                    run(
                        &mut b,
                        Cmd {
                            guard: true,
                            ..Default::default()
                        },
                        8,
                    );
                    assert!(b.bots[0].vy < -3.);
                }
            }
        }
    }
}
#[test]
fn six_drives_change_boost_or_recharge_in_both_modes() {
    let boost = Cmd {
        dash: true,
        z: 1.,
        ..Default::default()
    };
    for duo in [false, true] {
        for k in 0..6 {
            let mut b = rig([2, 2, k, 0, 0], duo);
            match k {
                0 => {
                    b.advance(Some(boost));
                    run(&mut b, Cmd::default(), 12);
                    assert_eq!(b.bots[0].act, Action::Idle);
                }
                1 => {
                    b.bots[0].fuel = 1.;
                    run(&mut b, Cmd::default(), 21);
                    let f = b.bots[0].fuel;
                    b.advance(Some(Cmd::default()));
                    assert!(b.bots[0].fuel - f > 68. * DT);
                }
                2 => {
                    b.advance(Some(boost));
                    b.advance(Some(Cmd {
                        x: 1.,
                        ..Default::default()
                    }));
                    assert!(b.bots[0].dz.abs() < 0.01);
                }
                3 => {
                    b.bots[0].y = 2.;
                    b.advance(Some(Cmd {
                        rise: true,
                        ..Default::default()
                    }));
                    let y = b.bots[0].y;
                    run(&mut b, Cmd::default(), 6);
                    assert!((b.bots[0].y - y).abs() < 0.01);
                }
                4 => {
                    b.advance(Some(boost));
                    run(&mut b, Cmd::default(), 12);
                    b.advance(Some(Cmd {
                        jump: true,
                        x: 1.,
                        ..Default::default()
                    }));
                    assert_eq!(b.bots[0].act, Action::Dash);
                    assert!(b.bots[0].dx.abs() > 0.9);
                }
                _ => {
                    b.advance(Some(boost));
                    run(
                        &mut b,
                        Cmd {
                            rise: true,
                            ..Default::default()
                        },
                        38,
                    );
                    assert_eq!(b.bots[0].act, Action::Dash);
                    assert!(b.bots[0].equipment.spool > 0.5 && b.bots[0].y < 0.01);
                }
            }
        }
    }
}

#[cfg(test)]
mod parry_and_control {
    use super::*;

    fn close() -> Battle {
        let mut b = rig([4, 2, 0, 0, 4], false);
        b.bots[0].z = -0.7;
        b.bots[1].z = 0.7;
        b
    }

    #[test]
    fn tap_parry_negates_damage_and_staggers_attacker() {
        let mut b = close();
        b.advance(Some(Cmd {
            guard: true,
            ..Default::default()
        }));
        assert!(b.bots[0].parry_window());
        let hp = b.bots[0].hp;
        assert!(!b.hit(1, 0, 70., 1));
        assert_eq!(b.bots[0].hp, hp);
        assert!(b.bots[0].counter > 0.);
        b.advance(Some(Cmd::default()));
        assert_eq!(b.bots[1].act, Action::Stagger);
        assert_eq!(b.fx.last().unwrap().kind, ImpactKind::Parry);
    }

    #[test]
    fn held_guard_past_the_window_is_only_an_ordinary_block() {
        // Medium core still takes a small chip; heavy cores take zero.
        let mut b = rig([2, 2, 0, 0, 4], false);
        b.bots[0].z = -0.7;
        b.bots[1].z = 0.7;
        run(
            &mut b,
            Cmd {
                guard: true,
                ..Default::default()
            },
            13,
        );
        assert!(!b.bots[0].parry_window());
        let hp = b.bots[0].hp;
        assert!(!b.hit(1, 0, 70., 1));
        assert!(hp - b.bots[0].hp > 0);
        assert_eq!(b.fx.last().unwrap().kind, ImpactKind::Block);
    }

    #[test]
    fn pulse_secondary_roots_and_heavy_beam_slows() {
        let mut b = rig([2, 2, 0, 0, 3], false);
        b.bots[0].x=0.; b.bots[0].z=-2.; b.bots[1].x=0.; b.bots[1].z=2.;
        b.fire(0,true);
        for _ in 0..65 {b.advance(Some(Cmd::default())); if b.bots[1].root>0. {break;} }
        assert!(b.bots[1].root > 0.8);
        assert_eq!(b.bots[1].control_scale(),0.);

        let mut gun = rig([2, 2, 0, 3, 2], false);
        gun.fire(0, false);
        assert!(gun.shots[0].slow_time > 0.);
        gun.bots[1].shield = 100.;
        gun.bots[1].apply_slow(1., 0.5);
        assert_eq!(gun.bots[1].slow, 0.);
    }

    #[test]
    fn ai_keeps_moving_instead_of_circling_forever() {
        use crate::test_designs::combat_builds;
        for map in 0..3 {
            let builds = combat_builds();
            let mut b = Battle::new(
                map,
                vec![builds[0].clone(), builds[1].clone()],
                91 + map as u64,
            );
            let start = [
                [b.bots[0].x, b.bots[0].z],
                [b.bots[1].x, b.bots[1].z],
            ];
            let mut moved: [f32; 2] = [0.; 2];
            for _ in 0..5400 {
                b.advance(None);
                for i in 0..2 {
                    moved[i] = moved[i].max(
                        (b.bots[i].x - start[i][0]).hypot(b.bots[i].z - start[i][1]),
                    );
                }
                if b.outcome.is_some() {
                    break;
                }
            }
            assert!(
                moved[0] > 6. && moved[1] > 6.,
                "map {map} bot displacement {:?}",
                moved
            );
        }
    }

    #[test]
    fn death_interrupts_active_burst_and_overdrive() {
        let mut b = rig([2, 2, 0, 0, 0], false);
        b.bots[1].burst = 6.;
        b.bots[1].overdrive = 4.;
        b.bots[1].meter = 100.;
        b.bots[1].hp = 1;
        assert!(b.hit(0, 1, 999., 1));
        assert_eq!(b.bots[1].burst, 0.);
        assert_eq!(b.bots[1].overdrive, 0.);
        assert_eq!(b.bots[1].meter, 0.);
    }
}
