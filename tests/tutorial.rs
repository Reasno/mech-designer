use mech_designer::{
    flow::{Game, Key, MatchMode, Page},
    garage::Garage,
    sim::{Action, Cmd, MAX_TICKS},
    tutorial::Lesson,
};

fn lesson(g: &Game) -> Lesson {
    g.tutorial.as_ref().unwrap().lesson
}

fn hold_until(g: &mut Game, cmd: Cmd, next: Lesson, ticks: usize) {
    for _ in 0..ticks {
        g.simulate(cmd);
        if lesson(g) == next {
            return;
        }
    }
    assert_eq!(lesson(g), next);
}

#[test]
fn tutorial_runs_in_order_without_moving_targets_or_writing_progress() {
    let mut g = Game::new(Garage::default(), 17);
    let original = serde_json::to_value(&g.garage).unwrap();
    g.input(Key {
        select: true,
        ..Key::default()
    });
    assert_eq!(g.page, Page::Brief);
    for mode in [
        MatchMode::Duo,
        MatchMode::Tournament,
        MatchMode::LastStanding,
        MatchMode::Tutorial,
    ] {
        g.input(Key {
            r: true,
            ..Key::default()
        });
        assert_eq!(g.mode, mode);
    }
    let start = Key {
        start: true,
        ..Key::default()
    };
    g.input(start);
    let idle = Cmd::default();
    let targets = |g: &Game| {
        g.battle.as_ref().unwrap().bots[1..]
            .iter()
            .map(|bot| (bot.pos(), bot.yaw, bot.hp, bot.act))
            .collect::<Vec<_>>()
    };
    let initial_targets = targets(&g);
    for _ in 0..=MAX_TICKS {
        g.simulate(Cmd {
            shoot: true,
            ..idle
        });
    }
    assert_eq!(g.page, Page::Fight);
    assert_eq!(lesson(&g), Lesson::Move);
    assert!(g.battle.as_ref().unwrap().shots.is_empty());

    let forward = Cmd { z: 1., ..idle };
    let jump = Cmd {
        jump: true,
        rise: true,
        ..idle
    };
    let rise = Cmd { rise: true, ..idle };
    hold_until(&mut g, forward, Lesson::Jump, 60);
    g.simulate(jump);
    assert_eq!(lesson(&g), Lesson::Rise);
    for _ in 0..40 {
        g.simulate(rise);
    }
    assert_eq!(lesson(&g), Lesson::Rise, "held B from jump must not count");
    g.simulate(idle);
    g.simulate(jump);
    hold_until(&mut g, rise, Lesson::Dash, 100);
    g.simulate(idle);
    let double_tap = Cmd { leap: true, ..jump };
    g.simulate(double_tap);
    assert_eq!(
        lesson(&g),
        Lesson::Dash,
        "the first tap cannot count as a double tap"
    );
    g.simulate(idle);
    g.simulate(double_tap);
    assert_eq!(lesson(&g), Lesson::Dive);
    assert_eq!(g.battle.as_ref().unwrap().bots[0].act, Action::Leap);
    for _ in 0..30 {
        g.simulate(idle);
    }
    assert_eq!(lesson(&g), Lesson::Dive);
    g.simulate(Cmd { dive: true, ..jump });
    assert_eq!(lesson(&g), Lesson::Step);
    assert!(g.battle.as_ref().unwrap().bots[0].diving());
    for _ in 0..90 {
        g.simulate(idle);
        if g.battle.as_ref().unwrap().bots[0].act == Action::Idle {
            break;
        }
    }
    g.simulate(Cmd { step: true, ..idle });
    assert_eq!(lesson(&g), Lesson::Step);
    hold_until(
        &mut g,
        Cmd {
            x: 1.,
            step: true,
            step_held: true,
            ..idle
        },
        Lesson::Boost,
        150,
    );
    let held_l2 = Cmd { step_held: true, ..idle };
    let press_l2 = Cmd { step: true, ..held_l2 };
    for _ in 0..90 {
        g.simulate(held_l2);
    }
    assert_eq!(lesson(&g), Lesson::Boost);
    assert_eq!(g.battle.as_ref().unwrap().bots[0].act, Action::Idle,
        "the side step must be released before starting the boost lesson");
    g.simulate(idle);
    g.simulate(press_l2);
    g.simulate(idle);
    for _ in 0..90 {
        g.simulate(idle);
    }
    assert_eq!(lesson(&g), Lesson::Boost, "a tap cannot pass the boost lesson");
    g.simulate(press_l2);
    let boost_fuel = g.battle.as_ref().unwrap().bots[0].fuel;
    for _ in 0..24 {
        g.simulate(held_l2);
    }
    let bot = &g.battle.as_ref().unwrap().bots[0];
    assert_eq!(bot.act, Action::Step);
    assert!(bot.fuel < boost_fuel);
    assert_eq!(lesson(&g), Lesson::Boost);
    assert!(g.tutorial.as_ref().unwrap().prompt().1.starts_with("松开"));
    g.simulate(idle);
    assert_eq!(lesson(&g), Lesson::Main);
    hold_until(
        &mut g,
        Cmd {
            shoot: true,
            ..idle
        },
        Lesson::Sub,
        150,
    );
    hold_until(&mut g, Cmd { sub: true, ..idle }, Lesson::Switch, 90);
    assert!(
        g.battle
            .as_ref()
            .unwrap()
            .releases
            .iter()
            .any(|e| e.owner == 0 && e.alt),
        "the secondary weapon must actually fire"
    );
    let previous_target = g.battle.as_ref().unwrap().bots[0].target;
    g.simulate(Cmd { lock: true, ..idle });
    assert_eq!(lesson(&g), Lesson::Melee);
    assert_ne!(g.battle.as_ref().unwrap().bots[0].target, previous_target);
    for _ in 0..25 {
        g.simulate(Cmd {
            melee: true,
            ..idle
        });
    }
    assert_eq!(
        lesson(&g),
        Lesson::Melee,
        "swinging out of range is not a hit"
    );
    hold_until(
        &mut g,
        Cmd {
            melee: true,
            ..forward
        },
        Lesson::Guard,
        180,
    );
    hold_until(
        &mut g,
        Cmd {
            guard: true,
            ..idle
        },
        Lesson::Skill,
        90,
    );
    g.simulate(Cmd {
        skill: true,
        ..idle
    });
    assert_eq!(lesson(&g), Lesson::Skill, "windup is not a completed cast");
    hold_until(&mut g, idle, Lesson::Burst, 100);
    g.simulate(Cmd {
        burst: true,
        ..idle
    });
    assert_eq!(lesson(&g), Lesson::Pause);
    assert_eq!(targets(&g), initial_targets);
    assert_eq!(g.battle.as_ref().unwrap().bank, [6000, 6000]);
    assert_eq!(g.reward, None);
    assert!(!g.dirty);
    assert_eq!(serde_json::to_value(&g.garage).unwrap(), original);

    g.go(Page::Pause); // Focus loss pauses without a manual Start press.
    g.input(start);
    assert_eq!(g.page, Page::Fight);
    g.input(start);
    assert_eq!(g.page, Page::Pause);
    let paused_tick = g.battle.as_ref().unwrap().tick;
    g.simulate(forward);
    assert_eq!(g.battle.as_ref().unwrap().tick, paused_tick);
    g.input(start);
    assert_eq!(g.page, Page::TrainingComplete);
    g.input(Key {
        y: true,
        ..Key::default()
    });
    assert_eq!(lesson(&g), Lesson::Move);
    assert_eq!(targets(&g), initial_targets);
}
