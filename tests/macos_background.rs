#![cfg(all(target_os = "macos", feature = "graphics"))]

use gizlet_device_input::{Button, virtual_input::VirtualPadWriter};
use mech_designer::garage::Garage;
use std::{
    env, fs,
    io::{BufRead, BufReader},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

struct RunningGame(Child);

impl Drop for RunningGame {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn tap(writer: &mut VirtualPadWriter, button: Button) {
    // Pulse without ever holding the button across a render frame.
    writer
        .publish(0, button.bit(), [(0., 0.); 2], [0.; 2], 0)
        .unwrap();
}

fn saved(path: &Path) -> Option<Garage> {
    Garage::parse(&fs::read_to_string(path.join("designs.json")).ok()?)
}

#[test]
fn virtual_pad_starts_and_pauses_a_native_duel() {
    use gizlet_device_input::Input;
    use mech_designer::flow::{Game, Key, Page};
    use mech_designer::sim::Cmd;

    let path = env::temp_dir().join(format!("mech-duel-{}.gzvi", std::process::id()));
    let mut writer = VirtualPadWriter::create(&path).unwrap();
    let mut input = Input::with_virtual_input(Default::default(), Some(path.clone()));
    assert!(input.is_virtual());
    let mut game = Game::new(Garage::default(), 73);
    for expected in [Page::Fight, Page::Pause] {
        tap(&mut writer, Button::Start);
        let frame = input.read(0.);
        assert!(!frame.keyboard_is_gamepad && !frame.mapped.down(Button::Start));
        game.input(Key {
            start: frame.presses[Button::Start as usize],
            ..Default::default()
        });
        assert_eq!(game.page, expected);
        assert!(!input.read(0.).active(Button::Start));
        let before = game.battle.as_ref().unwrap().tick;
        for _ in 0..60 {
            game.simulate(Cmd::default());
        }
        assert_eq!(
            game.battle.as_ref().unwrap().tick - before,
            if expected == Page::Fight { 60 } else { 0 }
        );
    }
    fs::remove_file(path).unwrap();
}

#[test]
#[ignore = "run scripts/test-macos.sh with audited packages in MECH_DIST"]
fn play_packaged_duel_in_background() {
    let app = PathBuf::from(env::var_os("MECH_MAC_APP").unwrap());
    let scratch = PathBuf::from(env::var_os("MECH_MAC_SCRATCH").unwrap());
    let mut writer = VirtualPadWriter::create(scratch.join("pad")).unwrap();
    assert_eq!(fs::metadata(writer.path()).unwrap().len(), 136);
    let mut game = RunningGame(
        Command::new(app.join("bin/mech-designer"))
            .arg("--playtest")
            .current_dir(&app)
            .env("GIZLET_APP_DIR", &app)
            .env("GIZLET_SAVE_DIR", &scratch)
            .env("GIZLET_VIRTUAL_INPUT", writer.path())
            .env("GIZLET_SWAP_AB", "1")
            .stdout(Stdio::piped())
            .spawn()
            .unwrap(),
    );
    let output = game.0.stdout.take().unwrap();
    let (send, frames) = mpsc::channel();
    thread::spawn(move || {
        for line in BufReader::new(output).lines().map_while(Result::ok) {
            if let Ok(frame) = serde_json::from_str::<serde_json::Value>(&line) {
                if send.send(frame).is_err() {
                    break;
                }
            } else {
                eprintln!("{line}");
            }
        }
    });
    let mut occluded_ticks = Vec::new();
    let mut wait_for = |page: &str, row: Option<usize>, timeout| {
        let deadline = Instant::now() + Duration::from_secs(timeout);
        loop {
            let frame = frames
                .recv_timeout(deadline.saturating_duration_since(Instant::now()))
                .unwrap_or_else(|e| panic!("waiting for {page} {row:?}: {e}"));
            assert_eq!(frame["focused"], false, "game took keyboard focus: {frame}");
            if frame["page"] == "Fight" && frame["occluded"] == true {
                occluded_ticks.push(frame["tick"].as_u64().unwrap());
            }
            if frame["page"] == page && row.is_none_or(|r| frame["row"] == r) {
                break;
            }
        }
    };
    wait_for("Desk", Some(0), 30);
    tap(&mut writer, Button::Right);
    wait_for("Desk", Some(6), 10);
    tap(&mut writer, Button::A);
    wait_for("Name", None, 10);
    tap(&mut writer, Button::Start);
    wait_for("Desk", None, 10);
    let garage = saved(&scratch).unwrap();
    assert_eq!(
        (garage.entries.len(), garage.entries[0].stats.matches),
        (1, 0)
    );
    tap(&mut writer, Button::Start);
    wait_for("Fight", None, 10);
    let start = Instant::now();
    wait_for("Finish", None, 230);
    assert_eq!(saved(&scratch).unwrap().entries[0].stats.matches, 1);
    println!(
        "Virtual pad saved one design and completed one unfocused duel in {:.1}s; occluded tick samples: {:?} to {:?}.",
        start.elapsed().as_secs_f32(),
        occluded_ticks.first(),
        occluded_ticks.last()
    );
}
