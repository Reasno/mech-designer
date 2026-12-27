use mech_designer::{
    arena,
    flow::{Game, Key, MatchMode, Page},
    garage::Garage,
    parts::{Design, Rng},
    sim::{Battle, Cmd, LAST_STANDING_OVERTIME, MAX_TICKS, Outcome},
};

#[test]
fn four_independent_mechs_never_respawn_and_only_the_survivor_wins() {
    let mut battle = Battle::last_standing(0, std::array::from_fn(|_| Design::default()), 73);
    assert_eq!(battle.bots.iter().map(|b| b.team).collect::<Vec<_>>(), [0, 1, 2, 3]);
    battle.bots[0].hp = 0;
    battle.bots[0].dead = 0.01;
    battle.bots[0].respawn_hp = 100;
    battle.tick = MAX_TICKS;
    battle.advance(Some(Cmd::default()));
    assert_eq!(battle.bots[0].hp, 0);
    assert_eq!(battle.bots[0].deaths, 1);
    assert_eq!(battle.outcome, None, "three survivors must keep fighting past the team time limit");
    assert!(battle.watching());

    battle.bots[1].hp = 0;
    battle.bots[2].hp = 0;
    battle.settle();
    assert_eq!(battle.outcome, Some(Outcome::Winner(3)));
}

#[test]
fn eliminated_player_can_switch_views_and_a_full_wipe_has_no_winner() {
    let mut game = Game::new(Garage::default(), 42);
    game.mode = MatchMode::LastStanding;
    game.start();
    assert_eq!(game.page, Page::Fight);
    assert!(!game.watching());
    game.battle.as_mut().unwrap().bots[0].hp = 0;
    game.simulate(Cmd::default());
    assert_eq!(game.focus, 1);
    game.input(Key { r: true, ..Key::default() });
    assert_eq!(game.focus, 2);

    for bot in &mut game.battle.as_mut().unwrap().bots {
        bot.hp = 0;
    }
    game.simulate(Cmd::default());
    assert_eq!(game.battle.as_ref().unwrap().outcome, Some(Outcome::Draw));
    assert_eq!(game.page, Page::Finish);
    assert!(game.reward.is_none());
}

#[test]
fn survival_livery_requires_a_player_win_and_at_least_one_knockout() {
    for (watch, winner, knockouts, rank) in [
        (false, 0, 1, Some('S')),
        (false, 0, 0, Some('A')),
        (false, 2, 2, Some('A')),
        (false, 2, 1, Some('B')),
        (false, 2, 0, Some('C')),
        (true, 0, 3, None),
    ] {
        let mut game = Game::new(Garage::default(), 42);
        game.mode = MatchMode::LastStanding;
        game.watch = watch;
        game.start();
        let b = game.battle.as_mut().unwrap();
        for (i, bot) in b.bots.iter_mut().enumerate() {
            if i != winner {
                bot.hp = 0;
            }
        }
        b.bots[0].kills = knockouts;
        b.settle();
        game.simulate(Cmd::default());
        assert_eq!(game.battle.as_ref().unwrap().last_standing_rank(), rank);
        assert_eq!(game.garage.unlocked.len(), usize::from(rank == Some('S')));
        assert_eq!(game.reward, game.garage.unlocked.first().copied());
        assert_eq!(game.dirty, game.reward.is_some());
    }
}

#[test]
fn overtime_reduces_durability_without_awarding_a_score_win() {
    let mut battle = Battle::last_standing(0, std::array::from_fn(|_| Design::default()), 73);
    battle.tick = LAST_STANDING_OVERTIME + 29;
    battle.bots[0].hp = 5;
    battle.bots[1].hp = 12;
    battle.bots[2].hp = 36;
    battle.bots[3].hp = 0;
    battle.advance(Some(Cmd::default()));
    assert_eq!(battle.bots.iter().map(|bot| bot.hp).collect::<Vec<_>>(), [0, 6, 30, 0]);
    assert_eq!(battle.outcome, None);
}

#[test]
fn ai_matches_finish_on_all_arenas() {
    for map in 0..3 {
        for seed in 1..=12 {
            let mut rng = Rng(seed);
            let roster = std::array::from_fn(|_| rng.random());
            let mut battle = Battle::last_standing(map, roster, seed);
            assert!(battle.bots.iter().all(|b| !arena::solid(map, b.x, 0.2, b.z, 0.15)));
            while battle.outcome.is_none() && battle.tick < 2 * MAX_TICKS {
                battle.advance(None);
            }
            let alive = battle.bots.iter().filter(|b| b.alive()).count();
            assert!(battle.outcome.is_some(), "map {map}, seed {seed}: {alive} still alive after {}", battle.tick);
            assert_eq!(alive, usize::from(matches!(battle.outcome, Some(Outcome::Winner(_)))));
        }
    }
}
