mod combat_fx;
mod duel_stage;
mod input_hints;
mod model;
mod platform;
mod pose;
mod scene;
mod sound;
mod ui;
use gizlet_device_input::{Button as B, Input};
use mech_designer::{
    flow::{Game, Key, MatchMode, Page},
    garage::BenchState,
    sim::{Battle, Cmd, DT},
};
use raylib_sys as r;
use std::ffi::CString;
const PREVIEW_CAST_TICK: u32 = 12;
// Includes the longest persistent field after deployment.
const PREVIEW_TICKS: u32 = 470;

struct App {
    g: Game,
    models: model::Models,
    ui: ui::Ui,
    input: Input,
    #[cfg(not(target_os = "emscripten"))]
    background: bool,
    previous: u32,
    accum: f32,
    clock: f32,
    bench_turn: f32,
    technique_preview: Option<Battle>,
    preview_accum: f32,
    last_jump: f32,
    prior_axis: (i8, i8),
    prior_r_axis: (i8, i8),
    sounds: sound::Sounds,
    last_flyby: f32,
    music: Option<r::Music>,
    battle_music: Option<r::Music>,
    battle_track: bool,
    baseline: bool,
    bench: Option<usize>,
    #[cfg(any(target_os = "emscripten", target_os = "macos"))]
    inspect: bool,
    intervals: Vec<f64>,
    presented: f64,
    pending: Cmd,
    frames: u64,
    workbench_saved: Option<BenchState>,
    #[cfg(target_os = "emscripten")]
    workbench_timer: f32,
    #[cfg(target_os = "emscripten")]
    was_active: bool,
}
impl App {
    /// Persist the garage together with the current workbench snapshot.
    /// `force` also writes when only the workbench (focus or orientation)
    /// changed; native sessions otherwise flush on exit.
    fn persist_garage(&mut self, force: bool) {
        if self.bench.is_some() {
            return;
        }
        if let Some(snapshot) = self.g.bench_snapshot() {
            self.g.garage.bench = Some(snapshot);
        }
        let workbench_changed = self.g.garage.bench != self.workbench_saved;
        if !self.g.dirty && !(force && workbench_changed) {
            return;
        }
        match platform::save(&self.g.garage) {
            Ok(()) => {
                self.g.dirty = false;
                self.workbench_saved = self.g.garage.bench.clone();
            }
            Err(e) => self.g.message = e,
        }
    }
    fn frame(&mut self) {
        let dt = unsafe { r::GetFrameTime() }.clamp(0., 0.15);
        self.clock += dt;
        self.frames += 1;
        #[cfg(target_os = "emscripten")]
        unsafe {
            let w = platform::mech_dimension(0);
            let h = platform::mech_dimension(1);
            if w > 0 && h > 0 && (r::GetScreenWidth(), r::GetScreenHeight()) != (w, h) {
                r::SetWindowSize(w, h)
            }
        }
        let screen = (unsafe { r::GetScreenWidth() }, unsafe {
            r::GetScreenHeight()
        });
        if self.ui.size != screen {
            self.ui.resize(screen.0, screen.1)
        }
        #[cfg(target_os = "emscripten")]
        let active = unsafe { platform::mech_active() != 0 };
        #[cfg(not(target_os = "emscripten"))]
        let active = cfg!(feature = "gizlet-os") || self.background || unsafe { r::IsWindowFocused() };
        let f = self.input.read(self.clock as f64);
        self.ui.hints.keyboard_active = f.keyboard_is_gamepad;
        let held = |b: B| f.active(b);
        let edge = |b: B| f.presses[b as usize]
            || (f.mapped.down(b) && self.previous & (1 << b as u8) == 0);
        let (sx, sy) = f.mapped.sticks[0];
        let axis = (
            if sx.abs() > 0.58 {
                sx.signum() as i8
            } else {
                0
            },
            if sy.abs() > 0.58 {
                sy.signum() as i8
            } else {
                0
            },
        );
        let (rx, ry) = f.mapped.sticks[1];
        let r_axis = (
            if rx.abs() > 0.58 {
                rx.signum() as i8
            } else {
                0
            },
            if ry.abs() > 0.58 {
                ry.signum() as i8
            } else {
                0
            },
        );
        let k = Key {
            up: edge(B::Up) || (axis.1 < 0 && axis.1 != self.prior_axis.1),
            down: edge(B::Down) || (axis.1 > 0 && axis.1 != self.prior_axis.1),
            left: edge(B::Left) || (axis.0 < 0 && axis.0 != self.prior_axis.0),
            right: edge(B::Right) || (axis.0 > 0 && axis.0 != self.prior_axis.0),
            a: edge(B::A),
            b: edge(B::B),
            x: edge(B::X),
            y: edge(B::Y),
            start: edge(B::Start),
            select: edge(B::Select),
            r: edge(B::R1),
            l: edge(B::L1),
            r2: edge(B::R2),
            l2: edge(B::L2),
            rs_left: r_axis.0 < 0 && r_axis.0 != self.prior_r_axis.0,
            rs_right: r_axis.0 > 0 && r_axis.0 != self.prior_r_axis.0,
        };
        let charge = k.b && held(B::L2);
        let double_b = self.clock - self.last_jump <= 0.26;
        let mut c = Cmd {
            x: if sx.abs() > 0.01 {
                sx
            } else {
                i32::from(held(B::Right)) as f32 - i32::from(held(B::Left)) as f32
            },
            z: if sy.abs() > 0.01 {
                -sy
            } else {
                i32::from(held(B::Up)) as f32 - i32::from(held(B::Down)) as f32
            },
            shoot: held(B::A),
            melee: held(B::X),
            sub: held(B::R1),
            skill: edge(B::R2),
            skill_held: held(B::R2),
            step: edge(B::L2) && !charge,
            step_held: held(B::L2),
            guard: held(B::L1),
            jump: k.b && !charge,
            rise: held(B::B),
            dash: charge,
            leap: k.b && !charge && double_b,
            dive: k.b && !charge && !double_b,
            lock: k.y,
            burst: k.select,
        };
        let old = self.g.page;
        let before_replay = self.g.finish.as_ref().and_then(|f| f.replay_at(0.));
        let prior_tick = self.g.battle.as_ref().map_or(0, |b| b.tick);
        self.g.event = 0;
        if self.bench.is_some() {
            if self.bench==Some(3) {
                self.g.turn += dt*0.65;
            } else if self.frames <= 180 {
                for _ in 0..2 {
                    self.g.battle.as_mut().unwrap().advance(None)
                }
            }
        } else if active {
            self.g.input(k)
        } else if old == Page::Fight {
            self.g.go(Page::Pause)
        }
        if self.bench.is_some() {
            self.accum = DT;
        } else if old == Page::Finish && self.g.page == Page::Finish {
            if active {
                self.accum += dt;
                while self.accum >= DT && self.g.page == Page::Finish {
                    self.g.simulate(Cmd::default());
                    self.accum -= DT;
                }
            }
        } else if old == Page::Fight && self.g.page == Page::Fight {
            if c.jump {
                self.last_jump = self.clock
            }
            self.g.update_camera(f.mapped.sticks[1], dt);
            let p = &mut self.pending;
            p.jump |= c.jump;
            p.dash |= c.dash;
            p.leap |= c.leap;
            p.dive |= c.dive;
            p.step |= c.step;
            p.lock |= c.lock;
            p.skill |= c.skill;
            p.burst |= c.burst;
            p.shoot |= c.shoot;
            p.melee |= c.melee;
            p.sub |= c.sub;
            self.accum += dt;
            let mut first = true;
            while self.accum >= DT && self.g.page == Page::Fight {
                if first {
                    c.jump = p.jump;
                    c.dash = p.dash;
                    c.leap = p.leap;
                    c.dive = p.dive;
                    c.step = p.step;
                    c.lock = p.lock;
                    c.skill = p.skill;
                    c.burst = p.burst;
                    c.shoot |= p.shoot;
                    c.melee |= p.melee;
                    c.sub |= p.sub;
                    *p = Cmd::default();
                    first = false
                } else {
                    c.jump = false;
                    c.dash = false;
                    c.leap = false;
                    c.dive = false;
                    c.step = false;
                    c.lock = false;
                    c.skill = false;
                    c.burst = false
                }
                self.g.simulate(c);
                self.accum -= DT
            }
        } else {
            self.accum = 0.;
            self.pending = Cmd::default();
            if self.g.page == Page::Desk || (self.g.page == Page::Parts && self.g.slot != 4) {
                self.g.turn += dt * 0.19
            }
        }
        if self.g.page == Page::Parts && self.g.slot == 4 {
            if self.technique_preview.as_ref().is_none_or(|b| {
                usize::from(b.bots[0].d.parts[4]) != self.g.candidate
            }) || (active && k.r2) {
                self.technique_preview = Some(Battle::technique_preview(self.g.preview()));
                self.preview_accum = 0.;
            }
            if let Some(b) = &mut self.technique_preview {
                if active && b.tick < PREVIEW_TICKS {
                    self.preview_accum += dt;
                    while self.preview_accum >= DT && b.tick < PREVIEW_TICKS {
                        b.advance(Some(Cmd {
                            skill: b.tick == PREVIEW_CAST_TICK,
                            ..Cmd::default()
                        }));
                        self.preview_accum -= DT;
                    }
                }
            }
        } else {
            self.technique_preview = None;
        }
        self.prior_axis = axis;
        self.prior_r_axis = r_axis;
        self.previous = f.mapped.bits();
        #[cfg(target_os = "emscripten")]
        {
            if !active && self.was_active {
                self.persist_garage(true);
            }
            self.was_active = active;
            if old != self.g.page {
                self.persist_garage(true);
            }
            if self.g.page == Page::Desk {
                self.workbench_timer += dt;
                if self.workbench_timer >= 1.2 {
                    self.workbench_timer = 0.;
                    self.persist_garage(true);
                }
            } else {
                self.workbench_timer = 0.;
            }
        }
        self.persist_garage(false);
        if let Some(m) = self.music {
            unsafe { r::UpdateMusicStream(m) }
        }
        if let Some(m) = self.battle_music {
            unsafe { r::UpdateMusicStream(m) }
        }
        let battle_page = matches!(
            self.g.page,
            Page::Fight | Page::Finish | Page::Pause
        );
        if battle_page != self.battle_track {
            unsafe {
                if battle_page {
                    if let Some(m) = self.music {
                        r::StopMusicStream(m)
                    }
                    if let Some(m) = self.battle_music {
                        r::PlayMusicStream(m)
                    }
                } else {
                    if let Some(m) = self.battle_music {
                        r::StopMusicStream(m)
                    }
                    if let Some(m) = self.music {
                        r::PlayMusicStream(m)
                    }
                }
            }
            self.battle_track = battle_page;
        }
        {
            use mech_designer::flow::replay::Angle;
            let after_replay = self.g.finish.as_ref().and_then(|f| f.replay_at(0.));
            if before_replay.is_some_and(|m| m.angle == Angle::Close && m.offset < 0.)
                && after_replay.is_some_and(|m| m.angle == Angle::Close && m.offset >= 0.)
            {
                self.sounds.play(4,1.,0.,1.);
            }
            if old == Page::Fight && matches!(self.g.page, Page::Fight | Page::Finish) && self.bench.is_none() {
                if let Some(b) = &self.g.battle {
                    let focus = self.g.focus.min(b.bots.len() - 1);
                    let listener = b.bots[focus].pos();
                    let distance = |p: [f32;3]| (p[0]-listener[0]).hypot(p[1]-listener[1]).hypot(p[2]-listener[2]);
                    let target = b.bots[b.bots[focus].target].pos();
                    let bearing = (target[0]-listener[0]).atan2(target[2]-listener[2]) + self.g.view;
                    let play_at = |id, p: [f32;3], volume: f32, pitch:f32| {
                        let gap = distance(p);
                        let right = (listener[0]-p[0])*bearing.cos()+(p[2]-listener[2])*bearing.sin();
                        self.sounds.play(id,volume/(1.+0.09*gap),(0.72*right/gap.max(1.)).clamp(-0.72,0.72),pitch);
                    };
                    // Choose the nearest release of each voice in this frame.
                    for kind in 0..7 {
                        let Some(e) = b.releases.iter().filter(|e| e.born > prior_tick && e.weapon() == kind)
                            .min_by(|a,c| distance(a.p).total_cmp(&distance(c.p))) else { continue };
                        play_at(11+kind.min(5) as usize,e.p,0.95,if e.alt {0.80} else {1.});
                    }
                    if b.fx.iter().any(|e| {
                        e.born > prior_tick && e.kind == mech_designer::sim::ImpactKind::Block
                    }) {
                        self.sounds.play(18,1.,0.,1.);
                    }
                    if let Some(e) = b.fx.iter().filter(|e| e.born > prior_tick &&
                        e.kind == mech_designer::sim::ImpactKind::Chip && e.pair.is_none())
                        .min_by(|a,c| distance(a.p).total_cmp(&distance(c.p))) {
                        play_at(20,e.p,0.68,1.);
                    }
                    if b.tick > prior_tick && self.clock-self.last_flyby >= 0.18 {
                        if let Some(s) = b.shots.iter().filter(|s| s.owner != focus &&
                            b.bots[s.owner].team != b.bots[focus].team && s.wait <= 0.)
                            .find(|s| s.path.passed_near(listener,(b.tick-prior_tick) as usize)) {
                            play_at(19,s.p,0.82,1.);
                            self.last_flyby = self.clock;
                        }
                    }
                    if b.bots[focus].act == mech_designer::sim::Action::Melee
                        && b.bots[focus].melee_born > prior_tick
                    {
                        self.sounds.play(17,1.,0.,[1.08,1.20,0.80,0.69][b.bots[focus].melee_step as usize]);
                    }
                    for c in b.casts.iter().filter(|c| c.owner == focus) {
                        for (beat, at) in c.beats_at().enumerate().filter(|(_, at)| *at > prior_tick) {
                            self.sounds.play(5+c.kind as usize,1.,0.,if at == c.born + c.final_age() {
                                    0.88
                                } else {
                                    1.20 + beat as f32 * 0.12
                                });
                        }
                    }
                    for bot in &b.bots {
                        if let Some(pickup) = bot.supply_pickup.filter(|p| p.born > prior_tick) {
                            use mech_designer::sim::SupplyKind;
                            play_at(20, bot.pos(), 0.76, if pickup.kind == SupplyKind::Awakening { 1.48 } else { 1.18 });
                        }
                    }
                }
            }
            let idx = if !matches!(self.g.page, Page::Fight | Page::Finish) && self.g.event > 0 {
                Some(0)
            } else {
                match self.g.event {
                    2 => Some(2),
                    3 => Some(3),
                    4 => Some(4),
                    _ => None,
                }
            };
            if let Some(i) = idx {
                self.sounds.play(i,1.,0.,1.);
            }
        }
        self.bench_turn += (self.g.turn - self.bench_turn) * (1. - (-16. * dt).exp());
        unsafe { r::BeginDrawing() };
        scene::draw(
            &self.g,
            &mut self.models,
            self.clock,
            (self.accum / DT).clamp(0., 1.),
            self.baseline,
            self.bench_turn,
            self.technique_preview.as_ref(),
        );
        self.ui.draw(&self.g, self.clock);
        unsafe { r::EndDrawing() }
        #[cfg(target_os = "macos")]
        if self.inspect && (self.frames % 30 == 1 || old != self.g.page) {
            println!("{}", serde_json::json!({
                "page": format!("{:?}", self.g.page), "row": self.g.row,
                "tick": self.g.battle.as_ref().map_or(0, |b| b.tick),
                "focused": unsafe { r::IsWindowFocused() },
                "occluded": unsafe { platform::macos::mech_window_occluded(r::GetWindowHandle()) },
            }));
        }
        if self.bench.is_some() {
            let now = unsafe { r::GetTime() };
            #[cfg(feature="gizlet-os")]
            if matches!(self.frames,60|90|120|150) {
                let read=|name:&str|std::fs::read_to_string(format!("/sys/class/power_supply/battery/{name}"))
                    .ok()?.trim().parse::<i64>().ok();
                if let (Some(ua),Some(uv))=(read("current_avg"),read("voltage_avg")) {
                    println!("battery_avg_ua={ua} battery_avg_uv={uv}");
                }
            }
            if (31..=180).contains(&self.frames) {
                self.intervals.push((now - self.presented) * 1000.)
            }
            self.presented = now;
            if self.frames == 180 {
                self.intervals.sort_by(f64::total_cmp);
                #[cfg(not(target_os = "emscripten"))]
                {
                    println!(
                        "frames={} mean_ms={:.3} p95_ms={:.3} vertices={}",
                        self.intervals.len(),
                        self.intervals.iter().sum::<f64>() / self.intervals.len() as f64,
                        self.intervals[142],
                        self.models.vertices
                    );
                    self.g.exit = true;
                }
            }
        }
        #[cfg(target_os = "emscripten")]
        if self.inspect
            && (self.frames % 4 == 0 || (self.bench.is_none() && self.g.page == Page::Fight))
        {
            let b = self.g.battle.as_ref();
            let state = serde_json::json!({"page":format!("{:?}",self.g.page),"row":self.g.row,"frame":self.frames,"map":self.g.map,"duo":self.g.mode == MatchMode::Duo,"bank":b.map(|q|q.bank),"tick":b.map(|q|q.tick),"hp":b.map(|q|q.bots[0].hp),"target":b.map(|q|q.bots[0].target),"x":b.map(|q|q.bots[0].x),"entries":self.g.garage.entries.len(),"unlocked":self.g.garage.unlocked.len(),"livery":self.g.designer.livery,"reward":self.g.reward,"vertices":self.models.vertices,"draws":self.models.draws});
            let mut state = state;
            if let Some(battle) = b {
                state["botNames"] = serde_json::json!(battle.bots.iter().map(|bot| &bot.d.name).collect::<Vec<_>>());
            }
            state["mode"] = format!("{:?}", self.g.mode).into();
            state["watch"] = self.g.watch.into();
            if let Some(cup) = &self.g.tournament {
                state["tournament"] = serde_json::json!({
                    "next":cup.next(),
                    "pair":cup.next().and_then(|game|cup.pairing(game)),
                    "winners":cup.results.map(|result|result.map(|r|r.winner)),
                    "champion":cup.champion(),
                });
            }
            state["paused"] = (self.g.page == Page::Pause).into();
            state["camera"] = serde_json::json!([self.g.view, self.g.pitch]);
            state["benchTurn"] = self.g.turn.into();
            if let Some(shot) = &self.g.finish {
                state["finish"] = serde_json::json!([shot.ticks, shot.hero, shot.impact.is_some() as u8]);
                state["finishDuration"] = shot.duration().into();
                if let Some(moment) = shot.replay_at(0.) {
                    state["replay"] = serde_json::json!({
                        "angle": if moment.angle == mech_designer::flow::replay::Angle::Side { 1 } else { 2 },
                        "offset": moment.offset,
                        "sourceTick": shot.replay.sample(moment.offset).map(|(f, _)| f.tick),
                    });
                }
            }
            if let Some(tutorial) = &self.g.tutorial {
                state["lesson"] = tutorial.lesson.number().into();
            }
            state["skill"] = self.g.preview().parts[4].into();
            state["equippedSkill"] = self.g.designer.parts[4].into();
            if let Some(p) = &self.technique_preview {
                state["techniquePreview"] = serde_json::json!({
                    "tick":p.tick,"beats":p.casts.first().map(|c|c.beats),
                    "wall":p.casts.first().and_then(|c| c.wall(p.tick).map(|_| c.wall_hp))
                });
            }
            state["visual"] = serde_json::json!(self.g.preview().visual_parts());
            if let Some(b) = b {
                state["practice"] = b.is_training().into();
                state["partPreview"] = b.drill.into();
                state["battleMap"] = b.map.into();
                state["bots"] = b.bots.len().into();
                state["spectate"] = b.spectate.into();
                state["lastStanding"] = b.last_standing.into();
                state["watching"] = b.watching().into();
                state["outcome"] = b
                    .outcome
                    .map(|o| format!("{o:?}"))
                    .into();
                state["slots"] = serde_json::json!(b
                    .bots
                    .iter()
                    .map(|u| serde_json::json!({
                        "team": u.team,
                        "hp": u.hp,
                        "x": u.x,
                        "z": u.z,
                        "kills": u.kills,
                        "alive": u.alive()
                    }))
                    .collect::<Vec<_>>());
                let focus = self.g.focus.min(b.bots.len() - 1);
                state["focus"] = focus.into();
                let me = &b.bots[focus];
                let target = &b.bots[me.target];
                state["pos"] = serde_json::json!([me.x, me.z]);
                state["distance"] = (me.x - target.x).hypot(me.z - target.z).into();
                state["ready"] = me.can_cast().into();
                state["cooldown"] = me.cd[3].into();
                state["weapon"] = me.d.parts[3].into();
                state["coverHp"]=serde_json::json!(b.cover.hp);
                state["disc"] = b
                    .shots
                    .iter()
                    .find(|s| s.kind == 4 && s.owner == focus && s.alt)
                    .map(|s| {
                        if s.age >= mech_designer::sim::CUTTER_RETURN_TIME {
                            "return"
                        } else if s.age > mech_designer::sim::CUTTER_HOLD_TIME {
                            "hold"
                        } else {
                            "flight"
                        }
                    })
                    .into();
                state["action"] = format!("{:?}", me.act).into();
                state["height"] = me.y.into();
                state["diving"] = me.diving().into();
                state["recoveryCancel"] = me.recovery_can_cancel().into();
                state["fuel"] = me.fuel.into();
                state["subReady"] = (me.cd[1]<=0.).into();
                state["rally"] = me.rally.into();
                state["shield"] = me.shield.into();
                state["targetBreach"] = target.breach.into();
                state["targetRoot"] = target.root.into();
                state["targetSlow"] = target.slow.into();
                state["guarding"] = me.guard.into();
                state["shieldCounter"] = me.shield_counter_ready().into();
                state["slow"] = me.slow.into();
                state["root"] = me.root.into();
                state["parry"] = me.parry_window().into();
                state["burstKind"] = me.d.burst_kind().name().into();
                state["burst"] = (me.burst > 0.).into();
                state["burstTime"] = me.burst.into();
                state["meter"] = me.meter.into();
                state["supplies"] = serde_json::json!(b.supplies.iter().map(|s| {
                    (s.born, s.position(b.tick, 0.), s.landed(b.tick), format!("{:?}", s.kind))
                }).collect::<Vec<_>>());
                state["supplyPickups"] = serde_json::json!(b.bots.iter().map(|u| {
                    u.supply_pickup.map(|p| (p.born, p.amount, format!("{:?}", p.kind)))
                }).collect::<Vec<_>>());
                if me.act == mech_designer::sim::Action::Melee {
                    state["meleeStep"] = (me.melee_step + 1).into();
                }
                state["targetAction"] = format!("{:?}", target.act).into();
                state["targetHp"] = target.hp.into();
                state["tether"] = (target.grapple_owner() == Some(focus)).into();
                state["firepower"] = mech_designer::sim::height_firepower(me.y - target.y).into();
                state["overdrive"] = me.overdrive.into();
                state["releases"] = serde_json::json!(
                    b.releases
                        .iter()
                        .filter(|e| e.owner == focus)
                        .map(|e| (e.weapon(), e.alt, e.born))
                        .collect::<Vec<_>>()
                );
                state["contacts"] = serde_json::json!(
                    b.fx.iter()
                        .filter(|e| e.pair == Some((focus, me.target)))
                        .map(|e| (format!("{:?}", e.kind), e.born))
                        .collect::<Vec<_>>()
                );
                if let Some(c) = b.casts.iter().find(|c| c.owner == focus) {
                    state["cast"] = serde_json::json!({
                        "id":c.kind,"age":c.age(b.tick),"delay":c.delay,"beats":c.beats,
                        "charge":c.charge_ticks,"channel":c.channel,"field":c.field().map(|(_,r)|r),
                        "wall":c.wall(b.tick).map(|_|c.wall_hp),
                        "finalAge":c.final_age(),"fired":c.complete(),"interrupted":c.interrupted
                    });
                }
            }
            if self.intervals.len() == 150 {
                state["meanMs"] = (self.intervals.iter().sum::<f64>() / 150.).into();
                state["p95Ms"] = self.intervals[142].into()
            }
            let msg = CString::new(state.to_string()).unwrap();
            unsafe { platform::mech_observe(msg.as_ptr()) }
        }
    }
}
fn playtest_design(variant: usize) -> mech_designer::parts::Design {
    mech_designer::parts::Design {
        parts: [[0, 3, 1, 2, 1], [2, 2, 2, 3, 2], [5, 4, 3, 5, 4]][variant],
        ..Default::default()
    }
}

fn main() {
    let root = platform::root();
    let cap = if cfg!(feature = "gizlet-os") { 32 } else { 60 };
    let input = Input::default();
    let background = !cfg!(any(feature = "gizlet-os", target_os = "emscripten"))
        && (input.is_virtual() || std::env::var_os("GIZLET_BACKGROUND_MODE").is_some_and(|v| v == "1"));
    let mut flags = r::ConfigFlags::FLAG_WINDOW_RESIZABLE as u32;
    if background {
        flags |= r::ConfigFlags::FLAG_WINDOW_UNFOCUSED as u32 | r::ConfigFlags::FLAG_WINDOW_ALWAYS_RUN as u32;
    }
    #[cfg(target_os = "macos")]
    let _activity = background.then(platform::macos::BackgroundActivity::begin);
    unsafe {
        r::SetTraceLogLevel(r::TraceLogLevel::LOG_WARNING as i32);
        r::SetConfigFlags(flags);
        r::InitWindow(640, 480, c"机甲设计师".as_ptr());
        #[cfg(target_os = "macos")]
        if !r::IsWindowReady() {
            eprintln!("Cannot open the game window. macOS needs an active display.");
            std::process::exit(1);
        } else if background {
            platform::macos::mech_order_window_back(r::GetWindowHandle());
        }
        // The playable table is 28 units wide. The outer tabletop is 150.
        // Keep the depth range tight without cutting it off at the far corners.
        r::rlSetClipPlanes(0.18, 128.);
        r::SetExitKey(0);
        r::SetTargetFPS(cap);
        r::InitAudioDevice()
    };
    let mut sounds = sound::Sounds::default();
    let mut music = None;
    let mut battle_music = None;
    if unsafe { r::IsAudioDeviceReady() } {
        sounds=sound::Sounds::load(&root);
        let p = CString::new(root.join("audio/workshop.wav").to_string_lossy().as_bytes()).unwrap();
        let mut m = unsafe { r::LoadMusicStream(p.as_ptr()) };
        m.looping = true;
        unsafe {
            r::SetMusicVolume(m, 0.28);
            r::PlayMusicStream(m)
        }
        music = Some(m);
        let bp = CString::new(
            root.join("audio/battle.wav")
                .to_string_lossy()
                .as_bytes(),
        )
        .unwrap();
        let mut bm = unsafe { r::LoadMusicStream(bp.as_ptr()) };
        bm.looping = true;
        unsafe { r::SetMusicVolume(bm, 0.30) };
        battle_music = Some(bm);
    }
    let seed = (unsafe { r::GetRandomValue(1, 2147483646) }) as u64;
    let args: Vec<_> = std::env::args().collect();
    let bench = args
        .iter()
        .find_map(|s| s.strip_prefix("--bench=")?.parse::<usize>().ok())
        .filter(|m| *m <= 3);
    if bench.is_some() && args.iter().any(|s|s=="--uncapped") {
        unsafe {r::SetTargetFPS(0);}
    }
    let mut g = Game::new(
        if bench.is_some() {
            Default::default()
        } else {
            platform::load()
        },
        if bench.is_some() { 73 } else { seed },
    );
    if let Some(map) = bench.filter(|map|*map<3) {
        g.mode = MatchMode::Duo;
        g.map = map;
        g.start();
        g.dirty = false;
    }
    if args.iter().any(|s|s=="--playtest") && args.iter().any(|s|s=="--playtest-cover") {
        g.mode=MatchMode::Duel;g.map=0;g.lineup[0]=playtest_design(1);g.start();g.dirty=false;
        let b=g.battle.as_mut().unwrap();b.drill=true;
        let a=mech_designer::arena::CRATES[0][0];
        for (i,u) in b.bots.iter_mut().enumerate(){
            u.x=a[0];u.y=0.;u.z=a[1]+if i==0 {-2.8}else{3.0};
            u.old=[u.x,u.y,u.z];u.protect=0.;u.yaw=if i==0{0.}else{std::f32::consts::PI};
        }
    }
    if args.iter().any(|s| s == "--playtest-s") {
        g.debug_s_results();
    }
    if args.iter().any(|s| s == "--playtest-spectate") {
        g.debug_spectate_results();
    }
    if args.iter().any(|s| s == "--playtest")
        && let Some(variant) = args
            .iter()
            .find_map(|s| s.strip_prefix("--playtest-finish=")?.parse::<usize>().ok())
            .filter(|&i| i < 4)
    {
        g.mode = [MatchMode::Duel, MatchMode::Duo, MatchMode::Duo, MatchMode::Duel][variant];
        g.watch = variant == 2;
        g.map = 0;
        g.lineup[0] = playtest_design(variant % 3);
        if variant == 3 {
            g.lineup[0].parts[1] = 5;
        }
        g.start();
        let b = g.battle.as_mut().unwrap();
        let victim = b.bots.iter().position(|u| u.team == 1).unwrap();
        // Drive a real hit under deterministic conditions for visual regression.
        b.spectate = false;
        b.bots[0].x = 0.;
        b.bots[0].z = -2.8;
        b.bots[0].yaw = 0.;
        b.bots[0].target = victim;
        b.bots[victim].x = 0.;
        b.bots[victim].z = 1.6;
        b.bots[victim].yaw = std::f32::consts::PI;
        for bot in &mut b.bots {
            bot.old = [bot.x, bot.y, bot.z];
        }
        for _ in 0..30 {
            g.simulate(Cmd::default());
        }
        let b = g.battle.as_mut().unwrap();
        b.bank = [4180, 1];
        b.bots[victim].hp = 1;
        for _ in 0..120 {
            g.simulate(Cmd { shoot: true, ..Cmd::default() });
            if g.page == Page::Finish { break; }
        }
        g.battle.as_mut().unwrap().spectate = g.watch;
        g.dirty = false;
    }
    if args.iter().any(|s| s == "--playtest")
        && let Some(variant) = args
            .iter()
            .find_map(|s| s.strip_prefix("--playtest-burst=")?.parse::<usize>().ok())
            .filter(|&i| i < 3)
    {
        g.designer = playtest_design(variant);
        g.slot = 4;
        g.candidate = g.designer.parts[4] as usize;
        g.go(Page::Parts);
        g.input(Key { y: true, ..Key::default() });
        g.dirty = false;
        g.battle.as_mut().unwrap().bots[0].meter = 100.;
    }
    if args.iter().any(|s| s == "--playtest")
        && let Some(variant) = args.iter()
            .find_map(|s| s.strip_prefix("--playtest-supply=")?.parse::<usize>().ok())
            .filter(|&i| i < 2)
    {
        use mech_designer::sim::{SUPPLY_INTERVAL, SupplyKind};
        g.mode = MatchMode::Duel;
        g.map = 0;
        g.lineup[0] = playtest_design(1);
        g.start();
        let b = g.battle.as_mut().unwrap();
        b.tick = SUPPLY_INTERVAL - 1;
        b.advance(Some(Cmd::default()));
        b.supplies[0].at = [0., 0.];
        b.supplies[0].kind = [SupplyKind::Awakening, SupplyKind::Repair][variant];
        for (bot, z) in b.bots.iter_mut().zip([-4.5, 5.]) {
            bot.x = 0.;
            bot.y = 0.;
            bot.z = z;
            bot.old = [0., 0., z];
            bot.meter = if variant == 0 { 100. } else { 0. };
            bot.protect = 6.;
        }
        if variant == 0 {
            b.bots[0].meter = 25.;
            b.bots[1].root = 8.;
        }
        if variant == 1 { b.bots[1].hp /= 2; }
        g.dirty = false;
    }
    let initial_turn = g.turn;
    let workbench_saved = g.garage.bench.clone();
    #[allow(unused_mut)]
    let mut app = Box::new(App {
        g,
        models: model::Models::new(&root),
        ui: ui::Ui::load(&root, &input.config),
        input,
        #[cfg(not(target_os = "emscripten"))]
        background,
        previous: 0,
        prior_axis: (0, 0),
        prior_r_axis: (0, 0),
        accum: 0.,
        clock: 0.,
        bench_turn: initial_turn,
        technique_preview: None,
        preview_accum: 0.,
        last_jump: -1.,
        sounds,
        last_flyby: -1.,
        music,
        battle_music,
        battle_track: false,
        baseline: std::env::args().any(|s| s == "--baseline"),
        bench,
        #[cfg(any(target_os = "emscripten", target_os = "macos"))]
        inspect: args.iter().any(|s| s == "--playtest"),
        intervals: Vec::with_capacity(150),
        presented: 0.,
        pending: Cmd::default(),
        frames: 0,
        workbench_saved,
        #[cfg(target_os = "emscripten")]
        workbench_timer: 0.,
        #[cfg(target_os = "emscripten")]
        was_active: true,
    });
    #[cfg(not(target_os = "emscripten"))]
    {
        while !unsafe { r::WindowShouldClose() } && !app.g.exit {
            app.frame()
        }
        app.persist_garage(true);
        drop(app);
        unsafe {
            r::CloseAudioDevice();
            r::CloseWindow()
        }
    }
    #[cfg(target_os = "emscripten")]
    {
        unsafe extern "C" {
            fn emscripten_set_main_loop_arg(
                cb: unsafe extern "C" fn(*mut std::ffi::c_void),
                p: *mut std::ffi::c_void,
                fps: i32,
                simulate: i32,
            );
        }
        unsafe extern "C" fn tick(ptr: *mut std::ffi::c_void) {
            let a = unsafe { &mut *ptr.cast::<App>() };
            if a.g.exit {
                a.persist_garage(true);
                a.g.exit = false;
                a.g.go(Page::Desk)
            }
            a.frame()
        }
        let ptr = Box::into_raw(app);
        unsafe { emscripten_set_main_loop_arg(tick, ptr.cast(), 0, 1) }
    }
}
