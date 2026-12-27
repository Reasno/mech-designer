use mech_designer::{
    flow::{Game, Key, MatchMode, Page},
    garage::Garage,
    sim::{Cmd, Outcome},
};

fn open_match(game: &mut Game) {
    game.input(Key { a: true, ..Key::default() });
    assert_eq!(game.page, Page::Fight);
    assert_eq!(game.battle.as_ref().unwrap().bots.len(), 2);
}

fn settle(game: &mut Game, outcome: Outcome) {
    game.battle.as_mut().unwrap().outcome = Some(outcome);
    game.simulate(Cmd::default());
    assert_eq!(game.page, Page::Finish);
    for _ in 0..game.finish.as_ref().unwrap().duration() {
        game.simulate(Cmd::default());
    }
    game.input(Key { start: true, ..Key::default() });
    assert_eq!(game.page, Page::Bracket);
}

#[test]
fn three_rounds_advance_the_correct_seeds_and_crown_a_champion() {
    let mut game = Game::new(Garage::default(), 42);
    game.mode = MatchMode::Tournament;
    game.start();
    let skip = Key { x: true, ..Key::default() };
    game.input(skip);
    assert_eq!(game.tournament.as_ref().unwrap().next(), Some(0), "cannot skip a player match");
    let pairs = [[0, 1], [2, 3], [4, 5], [6, 7], [0, 3], [4, 7], [0, 7]];
    let sides = [0, 1, 0, 1, 0, 1, 0];
    for (i, (pair, side)) in pairs.into_iter().zip(sides).enumerate() {
        let cup = game.tournament.as_ref().unwrap();
        assert_eq!(cup.next(), Some(i));
        assert_eq!(cup.pairing(i), Some(pair));
        let expected = pair.map(|seed| cup.entrants[seed].clone());
        open_match(&mut game);
        let battle = game.battle.as_ref().unwrap();
        assert_eq!([&battle.bots[0].d, &battle.bots[1].d], [&expected[0], &expected[1]]);
        assert_eq!(battle.spectate, !pair.contains(&0));
        assert_eq!(battle.bank, [6000; 2]);
        settle(&mut game, Outcome::Winner(side));
        if i < 6 {
            assert!(game.reward.is_none());
            assert!(game.garage.unlocked.is_empty());
        }
    }
    let cup = game.tournament.as_ref().unwrap();
    assert_eq!(cup.champion(), Some(0));
    assert_eq!(cup.next(), None);
    assert_eq!(cup.player_rank(), Some('S'));
    let reward = game.reward.expect("player champion reward");
    assert_eq!(game.garage.unlocked, [reward]);
    for _ in 0..120 {
        game.simulate(Cmd::default());
    }
    assert_eq!(game.garage.unlocked, [reward]);
}

#[test]
fn ties_advance_one_entrant_and_eliminated_player_can_skip_the_rest() {
    let mut game = Game::new(Garage::default(), 7);
    game.mode = MatchMode::Tournament;
    game.start();
    open_match(&mut game);
    game.battle.as_mut().unwrap().bots[1].kills = 1;
    settle(&mut game, Outcome::Draw);
    let result = game.tournament.as_ref().unwrap().results[0].unwrap();
    assert!(result.tiebreak);
    assert_eq!(result.winner, 1);
    for _ in 1..7 {
        game.input(Key { x: true, ..Key::default() });
        assert_eq!(game.page, Page::Bracket);
    }
    let cup = game.tournament.as_ref().unwrap();
    assert!(cup.results.iter().all(|r| r.is_some_and(|r| r.winner != 0)));
    assert!(cup.champion().is_some());
    assert_eq!(cup.player_rank(), Some('C'));
    assert!(game.garage.unlocked.is_empty());
}

#[test]
fn tournament_rank_follows_the_round_and_ignores_spectator_wins() {
    for (watch, loss, rank) in [(false, Some(4), Some('B')), (false, Some(6), Some('A')), (true, None, None)] {
        let mut game = Game::new(Garage::default(), 42);
        game.mode = MatchMode::Tournament;
        game.watch = watch;
        game.start();
        for i in 0..7 {
            open_match(&mut game);
            settle(&mut game, Outcome::Winner(usize::from(loss == Some(i))));
        }
        let cup = game.tournament.as_ref().unwrap();
        assert_eq!(cup.champion() == Some(0), watch);
        assert_eq!(cup.player_rank(), rank);
        assert!(game.reward.is_none());
        assert!(game.garage.unlocked.is_empty());
    }
}
