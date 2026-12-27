use mech_designer::{
    arena,
    flow::{Game, Key, MatchMode, Page},
    garage::Garage,
    parts::{DB, Design, LIVERIES, Rng},
    sim::{Action, Battle, Cmd, MAX_TICKS, Outcome, restore, score},
};
fn battle(duo: bool) -> Battle {
    let p = &DB.presets;
    Battle::new(
        0,
        if duo {
            vec![p[0].clone(), p[2].clone(), p[1].clone(), p[0].clone()]
        } else {
            vec![p[0].clone(), p[1].clone()]
        },
        17,
    )
}
#[test]
fn catalog_is_bijective_and_assets_compose() {
    let mut lo = 9999;
    let mut hi = 0;
    for i in 0..7776 {
        let d = Design::from_code(i);
        assert_eq!(d.code(), i);
        assert!(d.valid());
        lo = lo.min(d.cost());
        hi = hi.max(d.cost());
        assert!(d.p(0).n("hp") > 0. && d.p(2).n("tank") > 0. && d.p(3).n("cooldown") > 0.)
    }
    assert_eq!((lo, hi), (1500, 3000));
    assert_eq!(
        DB.presets.iter().map(Design::cost).collect::<Vec<_>>(),
        [1850, 2050, 2650]
    );
    // Worst-case five-slot assembly budget: near-detail mix tops out at
    // 10,608 triangles (design target is ~8,000 per reference mech); LODs
    // keep the documented 1,500 / 700 mixed-build budgets.
    for (file, limit) in [
        ("parts.bin", 11000),
        ("parts-lod1.bin", 1500),
        ("parts-lod2.bin", 700),
    ] {
        let b = std::fs::read(format!("assets/models/{file}")).unwrap();
        let (mut p, mut ts) = (8, vec![]);
        for _ in 0..30 {
            let ng = b[p];
            p += 1;
            let mut vs = 0;
            for _ in 0..ng {
                let n = u32::from_le_bytes(b[p + 1..p + 5].try_into().unwrap()) as usize;
                assert_eq!(n % 3, 0);
                vs += n;
                p += 5 + 21 * n
            }
            assert!(vs > 0);
            ts.push(vs / 3)
        }
        assert_eq!(p, b.len());
        assert!(ts.chunks(6).map(|s| s.iter().max().unwrap()).sum::<usize>() <= limit)
    }
}
#[test]
fn random_uses_whole_catalog() {
    let mut r = Rng(19);
    let mut seen = [false; 7776];
    for _ in 0..150000 {
        seen[r.random().code()] = true
    }
    assert!(seen.iter().all(|x| *x))
}
#[test]
fn garage_transactions_and_discovery() {
    let mut g = Garage::default();
    let d = DB.presets[0].clone();
    let a = g.store(d.clone(), None).unwrap();
    let b = g.store(d.clone(), None).unwrap();
    assert_ne!(a, b);
    let mut q = d.clone();
    q.name = "铜翼".into();
    g.store(q.clone(), Some(a)).unwrap();
    g.discover(&q);
    g.discover(&d);
    assert_eq!(g.catalog(), [d.code()]);
    while g.entries.len() < 24 {
        g.store(d.clone(), None).unwrap();
    }
    assert!(g.store(d, None).is_err());
    let text = serde_json::to_string(&g).unwrap();
    let h = Garage::parse(&text).unwrap();
    assert_eq!(h.entries[0].design.name, "铜翼");
    assert!(Garage::parse(&text.replace("\"schema\":1", "\"schema\":20")).is_none());
    assert!(Garage::parse("{").is_none());
}
#[test]
fn cost_and_proportional_respawn() {
    assert_eq!(restore(600, 750, 2250), 200);
    assert_eq!(restore(470, 1, 1850), 1);
    let mut b = battle(false);
    b.bank[0] = 2200;
    b.bots[0].hp = 0;
    b.settle();
    assert_eq!(b.bank[0], 350);
    assert_eq!(b.bots[0].spent, 1850);
    b.settle();
    assert_eq!(b.bank[0], 350);
    for _ in 0..125 {
        b.advance(Some(Cmd::default()))
    }
    assert_eq!(b.bots[0].hp, restore(470, 350, 1850));
    assert!(b.bots[0].protect > 0.);
    b.bots[0].hp = 0;
    b.settle();
    assert_eq!(b.outcome, Some(Outcome::Winner(1)));
}
#[test]
fn same_tick_shared_exhaustion_and_timeout() {
    let mut b = battle(true);
    b.bank = [601, 1];
    for bot in &mut b.bots {
        bot.hp = 0
    }
    b.settle();
    assert_eq!(b.outcome, Some(Outcome::Draw));
    assert_eq!(b.bots[0].spent + b.bots[1].spent, 601);
    assert_eq!(b.bots[2].spent + b.bots[3].spent, 1);
    let mut b = battle(false);
    b.tick = MAX_TICKS - 1;
    b.advance(Some(Cmd::default()));
    assert_eq!(b.outcome, Some(Outcome::Draw));
    let mut b = battle(false);
    b.bots[1].hp -= 10;
    b.tick = MAX_TICKS - 1;
    b.advance(Some(Cmd::default()));
    assert_eq!(b.outcome, Some(Outcome::Winner(0)))
}
#[test]
fn score_is_per_match_and_support_capped() {
    let s = score(Outcome::Winner(0), 0, 750., 2, 1500, true);
    assert_eq!(
        (s.result, s.impact, s.economy, s.total, s.rank),
        (35, 45, 15, 95, 'S')
    );
    assert_eq!(score(Outcome::Draw, 0, 0., 20, 0, true).impact, 27);
    assert_eq!(score(Outcome::Winner(1), 0, 0., 0, 6000, false).rank, 'C');
}
#[test]
fn geometry_matches_cover_and_ramp() {
    assert!(!arena::clear(1, [3.5, 0.7, -7.], [3.5, 0.7, 7.]));
    assert!(arena::clear(1, [3.5, 5., -7.], [3.5, 5., 7.]));
    let x = 8.6;
    let y = arena::floor(2, x, 5., 3.);
    assert!(y > 1.3 && y < 1.5);
    assert_eq!(arena::floor(2, 0., 5., 0.), 0.);
    assert!((arena::floor(2, 0., 5., 3.) - 2.8).abs() < 0.01);
    let (x, _) = arena::move_axis(0, 3.32, 0., 0., 0.2, 0.);
    assert_eq!(x, 3.32)
}
#[test]
fn lock_cancel_step_overheat_and_awakening() {
    let mut b = battle(true);
    b.tick = 1;
    let empty = Cmd::default();
    b.advance(Some(Cmd {
        lock: true,
        shoot: true,
        ..empty
    }));
    assert_eq!(b.bots[0].target, 3);
    assert_eq!(b.bots[0].act, Action::Main);
    b.advance(Some(Cmd { sub: true, ..empty }));
    assert_eq!(b.bots[0].act, Action::Sub);
    let fuel = b.bots[0].fuel;
    b.advance(Some(Cmd {
        x: 1.,
        step: true,
        shoot: true,
        ..empty
    }));
    assert_eq!(b.bots[0].act, Action::Step);
    assert!(b.bots[0].fuel < fuel);
    b.bots[0].meter = 100.;
    b.advance(Some(Cmd {
        burst: true,
        ..empty
    }));
    assert!(b.bots[0].burst > 5.9);
    let mut b = battle(false);
    b.bots[0].y = 0.055;
    b.bots[0].vy = -5.;
    b.bots[0].hot = true;
    b.bots[0].fuel = 0.;
    b.advance(Some(empty));
    assert_eq!(b.bots[0].act, Action::Land);
    assert!(b.bots[0].hold > 0.5)
}
#[test]
fn strafing_follows_the_lock_on_view() {
    // A camera looking down +Z with +Y up sees -X on its right.
    for (forward, right) in [
        ((0., 1.), (-1., 0.)),
        ((1., 0.), (0., 1.)),
        ((0., -1.), (1., 0.)),
        ((-1., 0.), (0., -1.)),
    ] {
        for (x, z) in [(-1., 0.), (1., 0.), (0., 1.), (0., -1.)] {
            for (step, dash) in [(false, false), (true, false), (false, true)] {
                let mut b = battle(false);
                b.drill = true;
                b.bots[0].x = 0.;
                b.bots[0].z = 0.;
                b.bots[1].x = 3. * forward.0;
                b.bots[1].z = 3. * forward.1;
                b.advance(Some(Cmd { x, z, step, dash, ..Default::default() }));
                let p = &b.bots[0];
                let side = p.x * right.0 + p.z * right.1;
                let ahead = p.x * forward.0 + p.z * forward.1;
                assert!(side * x + ahead * z > 0., "forward={forward:?} stick=({x},{z}) step={step} dash={dash} displacement=({side},{ahead})");
                assert!((side * z - ahead * x).abs() < 0.00001);
            }
        }
    }
}
#[test]
fn half_stick_preserves_speed() {
    let run = |s: f32| {
        let mut b = battle(false);
        b.bots[1].dead = 10.;
        b.bots[1].hp = 0;
        for _ in 0..36 {
            b.advance(Some(Cmd {
                x: s,
                ..Default::default()
            }))
        }
        b.bots[0].vx.hypot(b.bots[0].vz)
    };
    assert!((run(0.5) / run(1.) - 0.5).abs() < 0.01)
}
#[test]
fn pause_results_archive_and_rematch() {
    let mut g = Game::new(Default::default(), 55);
    g.mode = MatchMode::Duo;
    g.start();
    assert!(g.garage.catalog().len() >= 3);
    g.input(Key {
        start: true,
        ..Default::default()
    });
    assert_eq!(g.page, Page::Pause);
    g.simulate(Default::default());
    assert_eq!(g.battle.as_ref().unwrap().tick, 0);
    g.input(Key {
        start: true,
        ..Default::default()
    });
    let b = g.battle.as_mut().unwrap();
    b.bank[1] = 1;
    b.bots[0].x = 0.;
    b.bots[0].z = 0.;
    b.bots[0].yaw = 0.;
    b.bots[0].target = 2;
    b.bots[2].x = 0.;
    b.bots[2].z = 1.15;
    b.bots[2].hp = 1;
    for _ in 0..20 {
        g.simulate(Cmd { melee: true, ..Cmd::default() });
        if g.page == Page::Finish {
            break;
        }
    }
    assert_eq!(g.page, Page::Finish);
    assert_eq!(g.finish.as_ref().and_then(|shot| shot.impact?.pair), Some((0, 2)));
    let final_tick = g.battle.as_ref().unwrap().tick;
    for _ in 0..mech_designer::flow::FINISH_TICKS - 1 {
        g.input(Key { start: true, a: true, b: true, ..Key::default() });
        g.simulate(Cmd { shoot: true, melee: true, ..Cmd::default() });
        assert_eq!(g.page, Page::Finish);
    }
    assert_eq!(g.battle.as_ref().unwrap().tick, final_tick);
    g.simulate(Cmd::default());
    assert_eq!(g.page, Page::Results);
    let roster = g.lineup.clone();
    let finished_tick = g.battle.as_ref().unwrap().tick;
    let accept = Key {
        a: true,
        ..Key::default()
    };
    let start = Key {
        start: true,
        ..Key::default()
    };
    let down = Key {
        down: true,
        ..Key::default()
    };
    let back = Key {
        b: true,
        ..Key::default()
    };
    g.input(back);
    assert_eq!(g.page, Page::Results);
    for _ in 0..3 {
        g.input(accept);
    }
    assert_eq!(g.page, Page::Results);
    assert_eq!(g.result_choice(), None);
    g.input(Key { a: true, ..down });
    assert_eq!(g.page, Page::Results);
    assert_eq!(g.result_choice(), Some(0));
    g.input(accept);
    assert_eq!(g.page, Page::Results);
    g.input(start);
    assert_eq!(g.page, Page::ConfirmRematch);
    g.input(accept);
    assert_eq!(g.page, Page::ConfirmRematch);
    g.input(start);
    assert_eq!(g.page, Page::Results);
    g.input(accept);
    assert_eq!(g.page, Page::Results);
    assert_eq!(g.battle.as_ref().unwrap().tick, finished_tick);

    g.input(down);
    g.input(start);
    g.input(Key {
        down: true,
        ..accept
    });
    assert_eq!(g.page, Page::ConfirmRematch);
    g.input(back);
    assert_eq!(g.page, Page::Results);
    assert_eq!(g.result_choice(), None);
    assert_eq!(g.battle.as_ref().unwrap().outcome, Some(Outcome::Winner(0)));

    g.input(down);
    g.input(start);
    g.input(down);
    g.input(accept);
    assert_eq!(g.page, Page::ConfirmRematch);
    g.input(start);
    assert_eq!(g.page, Page::Fight);
    assert_eq!(g.lineup, roster);
    assert_eq!(g.battle.as_ref().unwrap().bank, [6000; 2]);
}
#[test]
fn deterministic_replay() {
    let mut a = battle(true);
    let mut b = battle(true);
    for _ in 0..900 {
        a.advance(None);
        b.advance(None)
    }
    assert_eq!(a.bank, b.bank);
    for (x, y) in a.bots.iter().zip(&b.bots) {
        assert_eq!((x.x, x.z, x.hp, x.spent), (y.x, y.z, y.hp, y.spent))
    }
}
#[test]
fn livery_catalog_is_valid_and_locked_by_default() {
    assert_eq!(LIVERIES.len(), 15);
    let mut d = Design::from_code(0);
    assert_eq!(d.livery, 0);
    assert!(d.valid());
    d.livery = (LIVERIES.len() - 1) as u8;
    assert!(d.valid());
    d.livery = LIVERIES.len() as u8;
    assert!(!d.valid());
    let g = Garage::default();
    assert!(g.owns(0));
    assert!(!g.owns(1));
}
#[test]
fn legacy_garage_without_unlocked_parses_as_empty() {
    let text = serde_json::to_string(&Garage::default()).unwrap();
    let legacy = text.replace(",\"unlocked\":[]", "");
    assert!(!legacy.contains("unlocked"));
    let g = Garage::parse(&legacy).unwrap();
    assert!(g.unlocked.is_empty());
    let mut bad = Garage::default();
    bad.unlocked = vec![0];
    assert!(Garage::parse(&serde_json::to_string(&bad).unwrap()).is_none());
    bad.unlocked = vec![1, 1];
    assert!(Garage::parse(&serde_json::to_string(&bad).unwrap()).is_none());
    bad.unlocked = vec![LIVERIES.len() as u8];
    assert!(Garage::parse(&serde_json::to_string(&bad).unwrap()).is_none());
}
#[test]
fn grant_random_unlocks_each_livery_once_and_caps() {
    let mut g = Garage::default();
    let mut rng = Rng(7);
    let mut got = Vec::new();
    for _ in 0..LIVERIES.len() - 1 {
        let id = g.grant_random(&mut rng).expect("an unowned livery remains");
        assert!(!got.contains(&id));
        got.push(id);
        assert!(g.owns(id));
    }
    assert_eq!(g.unlocked.len(), LIVERIES.len() - 1);
    assert_eq!(g.grant_random(&mut rng), None);
    let text = serde_json::to_string(&g).unwrap();
    assert_eq!(Garage::parse(&text).unwrap().unlocked, g.unlocked);
}
#[test]
fn s_rank_grants_and_persists_livery_in_flow() {
    let mut g = Game::new(Garage::default(), 55);
    g.mode = MatchMode::Duo;
    g.start();
    let b = g.battle.as_mut().unwrap();
    b.outcome = Some(Outcome::Winner(0));
    b.bots[0].contribution = 750.;
    b.bots[0].supports = 2;
    b.bots[0].spent = 1500;
    g.simulate(Cmd::default());
    for _ in 0..mech_designer::flow::FINISH_TICKS {
        g.simulate(Cmd::default());
    }
    assert_eq!(g.page, Page::Results);
    let id = g.reward.expect("S rank awards a livery");
    assert!(id >= 1 && (id as usize) < LIVERIES.len());
    assert!(g.garage.owns(id));
    let saved = serde_json::to_string(&g.garage).unwrap();
    let loaded = Garage::parse(&saved).unwrap();
    assert!(loaded.owns(id));
    assert_eq!(loaded.unlocked, g.garage.unlocked);
}
#[test]
fn lower_rank_does_not_grant_livery() {
    let mut g = Game::new(Garage::default(), 55);
    g.start();
    let b = g.battle.as_mut().unwrap();
    b.outcome = Some(Outcome::Winner(1));
    g.simulate(Cmd::default());
    for _ in 0..mech_designer::flow::FINISH_TICKS {
        g.simulate(Cmd::default());
    }
    assert_eq!(g.page, Page::Results);
    assert_eq!(g.reward, None);
    assert!(g.garage.unlocked.is_empty());
}
#[test]
fn paint_page_requires_ownership_to_apply() {
    let mut g = Game::new(Garage::default(), 55);
    g.input(Key {
        a: true,
        ..Default::default()
    });
    assert_eq!(g.page, Page::Parts);
    g.page = Page::Desk;
    g.row = 5;
    g.input(Key {
        a: true,
        ..Default::default()
    });
    assert_eq!(g.page, Page::Paint);
    g.paint = 3;
    assert_eq!(g.preview().livery, 0);
    g.input(Key {
        a: true,
        ..Default::default()
    });
    assert_eq!(g.page, Page::Paint);
    assert!(!g.message.is_empty());
    g.garage.unlock(3);
    g.input(Key {
        a: true,
        ..Default::default()
    });
    assert_eq!(g.page, Page::Desk);
    assert_eq!(g.designer.livery, 3);
    assert_eq!(g.row, 5);
}
