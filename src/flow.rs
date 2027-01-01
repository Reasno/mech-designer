use crate::{
    garage::{BenchState, CAPACITY, Garage},
    ime::{Ime, ImeAction},
    parts::{Design, LIVERIES, Rng},
    sim::{Battle, Cmd, Impact, ImpactKind, Outcome, score},
    tutorial::{self, Tutorial},
};
pub mod replay;
pub mod tournament;
use replay::{REPLAY_TICKS, Replay};
use tournament::{ENTRANTS, Tournament};
const BENCH_BATTLE_NAME: &str = "工作台机甲";
const PART_PREVIEW_MAP: usize = 0;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Desk,
    Parts,
    Paint,
    Name,
    Library,
    Brief,
    Bracket,
    Fight,
    Finish,
    Pause,
    TrainingComplete,
    Results,
    Confirm,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MatchMode {
    Tutorial,
    Duel,
    Duo,
    Tournament,
    LastStanding,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LineupSource {
    Bench,
    Hangar(u32),
    Random,
}
impl MatchMode {
    const ALL: [Self; 5] = [
        Self::Tutorial,
        Self::Duel,
        Self::Duo,
        Self::Tournament,
        Self::LastStanding,
    ];
    pub fn configurable_driver(self) -> bool {
        matches!(self, Self::Duel | Self::Duo | Self::Tournament | Self::LastStanding)
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Tutorial => "教学模式",
            Self::Duel => "1v1 单机对决",
            Self::Duo => "2v2 双机协作",
            Self::Tournament => "八机锦标赛",
            Self::LastStanding => "四机大逃杀",
        }
    }
}
pub const NAME_LIMIT: usize = 12;
// Call signs pair an image from the coast, weather or industry with a duty.
const CALLSIGN_PREFIXES: &[&str] = &[
    "风暴", "黑潮", "深渊", "赤礁", "铁幕", "断浪", "寒锋", "霜海",
    "雷云", "残阳", "熔炉", "北岬", "深锚", "逆潮", "沉雷", "苍穹",
];
const CALLSIGN_ROLES: &[&str] = &[
    "先锋", "守望", "猎手", "行者", "壁垒", "巡卫", "卫士", "追猎",
];
/// Name-page prefill policy for a new design slot.
#[derive(Clone, Copy, PartialEq, Eq)]
enum NamePrefill {
    /// First save of a fresh design: a random callsign.
    First,
    /// Save-as / hangar copy: original name with an incrementing V suffix.
    Versioned,
}

/// Builds the save-as/copy name: `V2` is appended once; an existing trailing
/// `Vn` is bumped to `V(n+1)`. The result respects [`NAME_LIMIT`].
fn versioned_name(base: &str) -> String {
    let base = base.trim();
    let (stem, next) = match base.rfind('V') {
        Some(i) if i + 1 < base.len()
            && base[i + 1..].chars().all(|c| c.is_ascii_digit()) =>
        {
            let n = base[i + 1..].parse::<u32>().unwrap_or(0);
            (&base[..i], n + 1)
        }
        _ => (base, 2),
    };
    let suffix = format!("V{next}");
    let keep = NAME_LIMIT.saturating_sub(suffix.chars().count());
    let stem: String = stem.chars().take(keep).collect();
    format!("{stem}{suffix}")
}
/// On-screen QWERTY keyboard: four ten-key rows and a five-key bottom row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KbKey {
    Char(&'static str),
    Mode,
    Space,
    Back,
    Random,
    Save,
}
pub const KB_COLS: usize = 10;
pub const KB_BOTTOM_START: usize = 40;
pub const KB_LEN: usize = 45;
pub const KB_ROWS: &[&[KbKey]] = &[
    &[
        KbKey::Char("1"), KbKey::Char("2"), KbKey::Char("3"), KbKey::Char("4"), KbKey::Char("5"),
        KbKey::Char("6"), KbKey::Char("7"), KbKey::Char("8"), KbKey::Char("9"), KbKey::Char("0"),
    ],
    &[
        KbKey::Char("q"), KbKey::Char("w"), KbKey::Char("e"), KbKey::Char("r"), KbKey::Char("t"),
        KbKey::Char("y"), KbKey::Char("u"), KbKey::Char("i"), KbKey::Char("o"), KbKey::Char("p"),
    ],
    &[
        KbKey::Char("a"), KbKey::Char("s"), KbKey::Char("d"), KbKey::Char("f"), KbKey::Char("g"),
        KbKey::Char("h"), KbKey::Char("j"), KbKey::Char("k"), KbKey::Char("l"), KbKey::Char("@"),
    ],
    &[
        KbKey::Char("z"), KbKey::Char("x"), KbKey::Char("c"), KbKey::Char("v"), KbKey::Char("b"),
        KbKey::Char("n"), KbKey::Char("m"), KbKey::Char("."), KbKey::Char("-"), KbKey::Char("_"),
    ],
];
pub const KB_BOTTOM: &[KbKey] = &[
    KbKey::Mode,
    KbKey::Space,
    KbKey::Back,
    KbKey::Random,
    KbKey::Save,
];
pub fn kb_key(index: usize) -> KbKey {
    if index < KB_BOTTOM_START {
        KB_ROWS[index / KB_COLS][index % KB_COLS]
    } else {
        KB_BOTTOM[index - KB_BOTTOM_START]
    }
}
fn move_kb(index: usize, dx: i32, dy: i32) -> usize {
    if dy == 0 {
        return (index as i32 + dx).rem_euclid(KB_LEN as i32) as usize;
    }
    let (row, col) = if index < KB_BOTTOM_START {
        (index / KB_COLS as usize, index % KB_COLS)
    } else {
        (4, index - KB_BOTTOM_START)
    };
    let target = row as i32 + dy;
    if target < 0 {
        return (row * KB_COLS + col) as usize;
    }
    if target == 4 {
        if col > 4 {
            return index; // the bottom row has only five keys
        }
        return KB_BOTTOM_START + col;
    }
    if target > 4 {
        return KB_BOTTOM_START + col.min(4);
    }
    let c = col.min(9);
    target as usize * KB_COLS + c
}
#[derive(Default, Clone, Copy)]
pub struct Key {
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
    pub a: bool,
    pub b: bool,
    pub x: bool,
    pub y: bool,
    pub l: bool,
    pub r: bool,
    pub l2: bool,
    pub r2: bool,
    pub start: bool,
    pub select: bool,
    pub rs_left: bool,
    pub rs_right: bool,
}
pub struct Game {
    pub page: Page,
    pub row: usize,
    pub slot: usize,
    pub candidate: usize,
    pub designer: Design,
    pub edit: Option<u32>,
    pub garage: Garage,
    pub rng: Rng,
    pub lineup: [Design; ENTRANTS],
    sources: [LineupSource; ENTRANTS],
    pub mode: MatchMode,
    pub watch: bool,
    pub tournament: Option<Tournament>,
    pub map: usize,
    pub battle: Option<Battle>,
    pub focus: usize,
    pub finish: Option<Finish>,
    replay: Replay,
    pub tutorial: Option<Tutorial>,
    pub dirty: bool,
    pub message: String,
    pub typed: String,
    pub ime: Ime,
    pub kb: usize,
    pub cursor: usize,
    pub picked: usize,
    name_source: Option<Design>,
    name_return: (Page, usize),
    rename_id: Option<u32>,
    match_ids: Vec<Option<u32>>,
    pub exit: bool,
    pub turn: f32,
    pub event: u8,
    pub view: f32,
    pub pitch: f32,
    camera_hold: f32,
    pub paint: usize,
    pub reward: Option<u8>,
}

const DESK_ROWS: usize = 10;
pub const VICTORY_TICKS: u32 = 102;

pub struct Finish {
    pub ticks: u32,
    pub hero: usize,
    pub impact: Option<Impact>,
    pub replay: Replay,
}

impl Finish {
    fn new(b: &Battle, focus: usize, replay: Replay) -> Self {
        let winner = match b.outcome {
            Some(Outcome::Winner(team)) => Some(team),
            _ => None,
        };
        let impact = b.fx.iter().rev().find(|e| {
            e.kind == ImpactKind::Break && e.born == b.tick
                && e.pair.is_some_and(|(_, victim)| winner != Some(b.bots[victim].team))
        }).copied();
        let alive = |i: usize| b.bots[i].alive() && winner.is_none_or(|t| b.bots[i].team == t);
        let hero = impact.and_then(|e| e.pair).map(|(attacker, _)| attacker).filter(|&i| alive(i))
            .or_else(|| (0..b.bots.len()).filter(|&i| alive(i))
                .max_by(|&a, &c| b.bots[a].contribution.total_cmp(&b.bots[c].contribution)))
            .or_else(|| impact.and_then(|e| e.pair).map(|(_, victim)| victim))
            .unwrap_or(focus);
        Self { ticks: 0, hero, impact, replay }
    }

    pub fn duration(&self) -> u32 {
        VICTORY_TICKS + if self.impact.is_some() { REPLAY_TICKS } else { 0 }
    }

    pub fn replay_at(&self, alpha: f32) -> Option<replay::Moment> {
        (self.impact.is_some() && self.ticks < REPLAY_TICKS)
            .then(|| replay::Moment::at(self.ticks as f32 + alpha))
    }

    pub fn pose_ticks(&self) -> f32 {
        self.ticks.saturating_sub(if self.impact.is_some() { REPLAY_TICKS } else { 0 }) as f32
    }
}
impl Game {
    pub fn new(garage: Garage, seed: u64) -> Self {
        let designer = Design::default();
        let mut lineup_rng = Rng(seed ^ 0x9E3779B97F4A7C15);
        let mut game = Self {
            page: Page::Desk,
            row: 0,
            slot: 0,
            candidate: 0,
            designer: designer.clone(),
            edit: None,
            garage,
            rng: Rng(seed),
            lineup: std::array::from_fn(|i| if i == 0 {
                Design { name: BENCH_BATTLE_NAME.into(), ..designer.clone() }
            } else {
                lineup_rng.random()
            }),
            sources: std::array::from_fn(|i| if i == 0 { LineupSource::Bench } else { LineupSource::Random }),
            mode: MatchMode::Duel,
            watch: false,
            tournament: None,
            map: 0,
            battle: None,
            focus: 0,
            finish: None,
            replay: Replay::default(),
            tutorial: None,
            dirty: false,
            message: String::new(),
            typed: String::new(),
            ime: Ime::gizlet_zh(),
            kb: 0,
            cursor: 0,
            picked: 0,
            name_source: None,
            name_return: (Page::Desk, 0),
            rename_id: None,
            match_ids: Vec::new(),
            exit: false,
            turn: 0.,
            event: 0,
            view: 0.,
            pitch: 0.,
            camera_hold: 0.,
            paint: 0,
            reward: None,
        };
        game.restore_bench();
        game
    }
    /// Snapshot of the workbench, only while the desk is on screen.
    pub fn bench_snapshot(&self) -> Option<BenchState> {
        (self.page == Page::Desk).then(|| BenchState {
            designer: self.designer.clone(),
            edit: self.edit,
            row: self.row.min(DESK_ROWS - 1),
            turn: self.turn.rem_euclid(std::f32::consts::TAU),
        })
    }
    /// Restore the workbench left behind by the previous session. Invalid
    /// blueprints are discarded; a missing garage slot drops only the edit link.
    fn restore_bench(&mut self) {
        let Some(saved) = self.garage.bench.take() else {
            return;
        };
        if !saved.designer.valid() || !self.garage.owns(saved.designer.livery) {
            return;
        }
        self.designer = saved.designer;
        self.edit = saved
            .edit
            .filter(|id| self.garage.entries.iter().any(|e| e.id == *id));
        self.row = saved.row.min(DESK_ROWS - 1);
        self.turn = if saved.turn.is_finite() {
            saved.turn.rem_euclid(std::f32::consts::TAU)
        } else {
            0.
        };
        self.garage.bench = self.bench_snapshot();
    }
    pub fn go(&mut self, p: Page) {
        if p != Page::Finish {
            self.finish = None;
        }
        if p == Page::Brief {
            self.refresh_lineup();
        }
        self.page = p;
        self.row = if p == Page::Results { 2 } else { 0 };
        self.message.clear();
        self.event = 1
    }
    fn name_new_design(&mut self, source: Option<Design>, prefill: NamePrefill) {
        if self.garage.entries.len() >= CAPACITY {
            self.message = "机库已满，请先删除一个设计".into();
            return;
        }
        let base = source.as_ref().unwrap_or(&self.designer).name.clone();
        self.typed = match prefill {
            NamePrefill::First => self.random_callsign(None),
            NamePrefill::Versioned => versioned_name(&base),
        };
        self.name_source = source;
        self.rename_id = None;
        self.name_return = (self.page, self.row);
        self.ime = Ime::gizlet_zh();
        self.kb = 0;
        self.cursor = 0;
        self.go(Page::Name)
    }

    /// Activates one on-screen keyboard key on the Name page.
    fn press_kb(&mut self, key: KbKey) {
        match key {
            KbKey::Char(s) => {
                if let Some(c) = s.chars().next() {
                    self.ime.input(&mut self.typed, NAME_LIMIT, c);
                }
            }
            KbKey::Space => {
                self.ime.input(&mut self.typed, NAME_LIMIT, ' ');
            }
            KbKey::Back => {
                self.ime.backspace(&mut self.typed);
            }
            KbKey::Mode => {
                self.ime.control(ImeAction::CycleLanguage);
            }
            KbKey::Random => {
                self.ime.cancel();
                let avoid = self.typed.clone();
                self.typed = self.random_callsign(Some(&avoid));
            }
            KbKey::Save => self.save_name(),
        }
    }

    /// Random callsign from the coast/weather/industry vocabulary, avoiding
    /// `avoid` when it already equals the generated name.
    fn random_callsign(&mut self, avoid: Option<&str>) -> String {
        let prefix = CALLSIGN_PREFIXES[self.rng.next() as usize % CALLSIGN_PREFIXES.len()];
        let mut role = self.rng.next() as usize % CALLSIGN_ROLES.len();
        let mut name = format!("{prefix}{}", CALLSIGN_ROLES[role]);
        if avoid.is_some_and(|a| a == name) {
            role = (role + 1) % CALLSIGN_ROLES.len();
            name = format!("{prefix}{}", CALLSIGN_ROLES[role]);
        }
        name
    }

    fn save_name(&mut self) {
        let name = self.typed.trim().to_string();
        if name.is_empty() {
            self.message = "请先输入名字".into();
            return;
        }
        if let Some(id) = self.rename_id.take() {
            match self.garage.rename(id, &name) {
                Ok(()) => {
                    self.dirty = true;
                    self.ime.cancel();
                    let (page, row) = self.name_return;
                    self.go(page);
                    self.row = row;
                    self.message = "已重命名".into();
                }
                Err(e) => self.message = e.into(),
            }
            return;
        }
        let mut design = self.name_source.as_ref().unwrap_or(&self.designer).clone();
        design.name = name;
        self.store(design, None);
    }
    fn store(&mut self, design: Design, id: Option<u32>) {
        match self.garage.store(design.clone(), id) {
            Ok(id) => {
                self.designer = design;
                self.edit = Some(id);
                self.dirty = true;
                self.name_source = None;
                self.ime.cancel();
                self.go(Page::Desk);
                self.message = "设计已保存".into()
            }
            Err(e) => self.message = e.into(),
        }
    }
    pub fn active_slots(&self) -> Vec<usize> {
        match self.mode {
            MatchMode::Tutorial => vec![],
            MatchMode::Duel => vec![0, 2],
            MatchMode::Duo | MatchMode::LastStanding => vec![0, 1, 2, 3],
            MatchMode::Tournament => (0..ENTRANTS).collect(),
        }
    }
    pub fn lineup_row(&self) -> usize {
        match self.mode {
            MatchMode::Tutorial => 1,
            _ => 3,
        }
    }

    pub fn watching(&self) -> bool {
        self.battle.as_ref().is_some_and(Battle::watching)
    }
    pub fn source_name(&self, i: usize) -> &'static str {
        match self.sources[i] {
            LineupSource::Bench => "工作台",
            LineupSource::Hangar(_) => "机库",
            LineupSource::Random => "随机",
        }
    }
    fn refresh_lineup(&mut self) {
        for (i, source) in self.sources.into_iter().enumerate() {
            if source != LineupSource::Random {
                self.pick(i, source);
            }
        }
    }
    fn bench_battle_design(&self) -> Design {
        if let Some(saved) = self.garage.entries.iter()
            .find(|e| Some(e.id) == self.edit && e.design == self.designer)
        {
            return saved.design.clone();
        }
        Design { name: BENCH_BATTLE_NAME.into(), ..self.designer.clone() }
    }
    /// Garage slot backing a lineup entrant, if any. Unsaved bench and
    /// random designs have no career record.
    fn source_id(&self, i: usize) -> Option<u32> {
        match self.sources[i] {
            LineupSource::Hangar(id) => Some(id),
            LineupSource::Bench => self.edit.filter(|id| {
                self.garage
                    .entries
                    .iter()
                    .any(|e| e.id == *id && e.design == self.designer)
            }),
            LineupSource::Random => None,
        }
    }
    fn pick(&mut self, i: usize, source: LineupSource) {
        let design = match source {
            LineupSource::Bench => Some(self.bench_battle_design()),
            LineupSource::Hangar(id) => self.garage.entries.iter()
                .find(|e| e.id == id)
                .map(|e| e.design.clone()),
            LineupSource::Random => None,
        };
        let (source, design) = design.map_or_else(
            || (LineupSource::Random, self.random_design(i == 0 && self.edit.is_some())),
            |design| (source, design),
        );
        self.sources[i] = source;
        self.lineup[i] = design;
    }
    /// Picks one of the finishes currently owned by the hangar.
    fn random_livery(&mut self) -> u8 {
        let owned: Vec<u8> = (0..LIVERIES.len() as u8)
            .filter(|id| self.garage.owns(*id))
            .collect();
        owned[(self.rng.next() as usize) % owned.len()]
    }
    /// Random parts paired with a random owned livery. When the bench is
    /// bound to an existing slot the name carries over so saving updates
    /// that same design.
    fn random_design(&mut self, keep_name: bool) -> Design {
        let mut d = self.rng.random();
        d.livery = self.random_livery();
        if keep_name {
            d.name = self.designer.name.clone();
        }
        d
    }
    fn reset_camera(&mut self) {
        self.view = 0.;
        self.pitch = 0.;
        self.camera_hold = 0.;
    }
    pub fn update_camera(&mut self, (x, y): (f32, f32), dt: f32) {
        let active = |v: f32| if v.abs() > 0.08 { v } else { 0. };
        let (x, y) = (active(x), active(y));
        if x != 0. || y != 0. {
            self.view = (self.view - x * dt * 1.5).clamp(-1.2, 1.2);
            self.pitch = (self.pitch - y * dt).clamp(-0.65, 1.2);
            self.camera_hold = 0.25;
            return;
        }
        let recenter_time = (dt - self.camera_hold).max(0.);
        self.camera_hold = (self.camera_hold - dt).max(0.);
        if recenter_time > 0. && (self.view != 0. || self.pitch != 0.) {
            // The scene points at the current target when these offsets are zero.
            let decay = (-7.5 * recenter_time).exp();
            let recenter = |angle: f32| {
                let next = angle * decay;
                if next.abs() < 0.004 { 0. } else { next }
            };
            self.view = recenter(self.view);
            self.pitch = recenter(self.pitch);
        }
    }
    fn start_part_preview(&mut self) {
        self.tutorial = None;
        self.tournament = None;
        let mut target = Design::target();
        target.parts[3] = 0;
        let mut battle = Battle::new(PART_PREVIEW_MAP, vec![self.preview(), target], 73);
        battle.drill = true;
        battle.shield_drill = (self.slot, self.candidate) == (0, 4);
        let target_z = match (self.slot, self.candidate) {
            (0, 3 | 4) => 0.03,
            (4, 0) => 1.1,
            (4, _) => 3.4,
            _ => 4.8,
        };
        for (bot, z) in battle.bots.iter_mut().zip([-2., target_z]) {
            bot.x = 0.;
            bot.z = z;
            bot.old = [bot.x, bot.y, bot.z];
        }
        if (self.slot, self.candidate) == (4, 5) {
            battle.bots[0].fuel = 20.;
        }
        self.enter_match(battle, false);
    }

    fn return_to_parts(&mut self) {
        self.battle = None;
        self.go(Page::Parts);
    }
    pub fn start(&mut self) {
        self.replay = Replay::default();
        self.tournament = None;
        if self.mode == MatchMode::Tournament {
            self.tournament = Some(Tournament::new(self.lineup.clone(), self.watch));
            self.battle = None;
            self.reward = None;
            self.tutorial = None;
            self.go(Page::Bracket);
            return;
        }
        if self.mode == MatchMode::Tutorial {
            let player = Design { name: "教学机".into(), ..Design::default() };
            let roster = [player, Design::target(), Design::target()];
            self.battle = Some(Battle::training(tutorial::MAP, roster, 73));
            self.tutorial = Some(Tutorial::default());
            self.reward = None;
            self.reset_camera();
            self.go(Page::Fight);
            return;
        }
        self.tutorial = None;
        if self.mode == MatchMode::LastStanding {
            let roster = std::array::from_fn(|i| self.lineup[i].clone());
            self.match_ids = (0..4).map(|i| self.source_id(i)).collect();
            let battle = Battle::last_standing(self.map, roster, self.rng.next() as u64);
            self.enter_match(battle, self.watch);
            return;
        }
        let slots = self.active_slots();
        self.match_ids = slots.iter().map(|i| self.source_id(*i)).collect();
        let r: Vec<_> = slots.iter().map(|i| self.lineup[*i].clone()).collect();
        self.begin_match(r, self.watch);
    }

    fn begin_match(&mut self, roster: Vec<Design>, watch: bool) {
        let battle = Battle::new(self.map, roster, self.rng.next() as u64);
        self.enter_match(battle, watch);
    }

    fn enter_match(&mut self, mut battle: Battle, watch: bool) {
        battle.spectate = watch;
        self.replay = Replay::default();
        self.replay.record(&battle);
        self.battle = Some(battle);
        self.focus = 0;
        self.reward = None;
        self.go(Page::Fight);
        self.reset_camera();
    }

    fn tournament_match(&mut self, skip_ai: bool) {
        let Some(cup) = &self.tournament else { return };
        let Some(pair) = cup.next().and_then(|game| cup.pairing(game)) else { return };
        let watch = !cup.drives(pair);
        if skip_ai && !watch {
            return;
        }
        let roster = pair.map(|seed| cup.entrants[seed].clone()).into();
        self.match_ids = pair.map(|seed| self.source_id(seed)).to_vec();
        if skip_ai {
            let mut battle = Battle::new(self.map, roster, self.rng.next() as u64);
            while battle.outcome.is_none() {
                battle.advance(None);
            }
            let rows = Self::career_rows(&battle);
            let winner = match battle.outcome {
                Some(Outcome::Winner(t)) => Some(t),
                _ => None,
            };
            if self.garage.record_match(
                &self.match_ids,
                battle.training,
                battle.drill,
                winner,
                &rows,
            ) {
                self.dirty = true;
            }
            self.tournament.as_mut().unwrap().record(&battle, || (self.rng.next() & 1) as usize);
        } else {
            self.begin_match(roster, watch);
        }
    }
    fn career_rows(b: &Battle) -> Vec<(u16, u16, usize)> {
        b.bots.iter().map(|u| (u.kills, u.deaths, u.team)).collect()
    }
    pub fn simulate(&mut self, c: Cmd) {
        if self.page == Page::Finish {
            let shot = self.finish.as_mut().expect("finish shot");
            shot.ticks = (shot.ticks + 1).min(shot.duration());
            return;
        }
        if self.page == Page::Fight {
            let b = self.battle.as_mut().unwrap();
            if let Some(tutorial) = &mut self.tutorial {
                tutorial.advance(b, c);
                self.event = self.event.max(b.cue);
                return;
            }
            b.advance(Some(c));
            if b.drill {
                self.event = self.event.max(b.cue);
                return;
            }
            if !b.training {
                self.replay.record(b);
            }
            if b.watching() {
                let f = self.focus.min(b.bots.len() - 1);
                if !b.bots[f].alive() {
                    if let Some(j) = b.bots.iter().position(|u| u.alive()) {
                        self.focus = j;
                        self.view = 0.;
                        self.pitch = 0.;
                        self.camera_hold = 0.;
                    }
                }
            }
            self.event = self.event.max(b.cue);
            if let Some(outcome) = b.outcome {
                let rows = Self::career_rows(b);
                let winner = match b.outcome {
                    Some(Outcome::Winner(t)) => Some(t),
                    _ => None,
                };
                if self.garage.record_match(
                    &self.match_ids,
                    b.training,
                    b.drill,
                    winner,
                    &rows,
                ) {
                    self.dirty = true;
                }
                let rank = if let Some(cup) = &mut self.tournament {
                    cup.record(b, || (self.rng.next() & 1) as usize);
                    cup.player_rank()
                } else if b.last_standing {
                    b.last_standing_rank()
                } else if matches!(self.mode, MatchMode::Duel | MatchMode::Duo) && !b.spectate {
                    let m = &b.bots[0];
                    Some(score(outcome, 0, m.contribution, m.supports, m.spent, b.bots.len() == 4).rank)
                } else {
                    None
                };
                if rank == Some('S') {
                    self.reward = self.garage.grant_random(&mut self.rng);
                    self.dirty |= self.reward.is_some();
                } else {
                    self.reward = None;
                }
                if self.mode.configurable_driver() {
                    self.finish = Some(Finish::new(b, self.focus, std::mem::take(&mut self.replay)));
                    let cue = self.event;
                    self.go(Page::Finish);
                    self.event = cue;
                } else {
                    self.go(Page::Results);
                }
            }
        }
    }
    /// Automation-only: jump straight to a spectator result without a reward.
    pub fn debug_spectate_results(&mut self) {
        self.mode = MatchMode::Duo;
        self.watch = true;
        self.start();
        if let Some(b) = self.battle.as_mut() {
            b.outcome = Some(Outcome::Winner(0));
            b.bots[0].kills = 2;
            b.bots[2].kills = 1;
        }
        self.reward = None;
        self.go(Page::Results);
    }
    /// Automation-only: jump straight to an S-rank result with a random livery reward.
    pub fn debug_s_results(&mut self) {
        self.mode = MatchMode::Duo;
        self.watch = false;
        self.start();
        if let Some(b) = self.battle.as_mut() {
            b.outcome = Some(Outcome::Winner(0));
            let m = &mut b.bots[0];
            m.contribution = 750.;
            m.supports = 2;
            m.spent = 1500;
        }
        self.reward = self.garage.grant_random(&mut self.rng);
        self.dirty = true;
        self.go(Page::Results);
    }
    pub fn preview(&self) -> Design {
        match self.page {
            Page::Parts => {
                let mut d = self.designer.clone();
                d.parts[self.slot] = self.candidate as u8;
                d
            }
            Page::Paint => {
                let mut d = self.designer.clone();
                if self.garage.owns(self.paint as u8) {
                    d.livery = self.paint as u8;
                }
                d
            }
            Page::Library => self
                .garage
                .entries
                .get(self.row)
                .map(|e| e.design.clone())
                .unwrap_or_else(|| self.designer.clone()),
            _ => self.designer.clone(),
        }
    }
    pub fn input(&mut self, k: Key) {
        let v = i32::from(k.down) - i32::from(k.up);
        let h = i32::from(k.right) - i32::from(k.left);
        let mv = |x: usize, add: i32, n: usize| {
            if n == 0 {
                0
            } else {
                (x as i32 + add).rem_euclid(n as i32) as usize
            }
        };
        match self.page {
            Page::Desk => {
                self.row = mv(self.row, v, 10);
                if h > 0 && self.row < 6 {
                    self.row = 6 + self.row.min(3);
                } else if h < 0 && self.row >= 6 {
                    self.row -= 6;
                }
                if k.l || k.r {
                    self.turn += (i32::from(k.r) - i32::from(k.l)) as f32 * 0.35
                }
                if k.start {
                    if self.mode == MatchMode::Tutorial {
                        self.mode = MatchMode::Duel;
                    }
                    self.sources[0] = LineupSource::Bench;
                    self.refresh_lineup();
                    self.start()
                } else if k.a {
                    match self.row {
                        0..=4 => {
                            self.slot = self.row;
                            self.candidate = self.designer.parts[self.slot] as usize;
                            self.go(Page::Parts)
                        }
                        5 => {
                            self.paint = self.designer.livery as usize;
                            self.go(Page::Paint)
                        }
                        6 => {
                            if let Some(id) = self.edit {
                                self.store(self.designer.clone(), Some(id));
                            } else {
                                self.name_new_design(None, NamePrefill::First);
                            }
                        }
                        7 => self.name_new_design(None, NamePrefill::Versioned),
                        8 => self.go(Page::Library),
                        _ => {
                            self.sources[0] = LineupSource::Bench;
                            self.go(Page::Brief)
                        }
                    }
                } else if k.y {
                    self.designer = self.random_design(self.edit.is_some());
                } else if k.select {
                    self.sources[0] = LineupSource::Bench;
                    self.go(Page::Brief)
                }
            }
            Page::Parts => {
                self.candidate = mv(self.candidate, v + h, crate::parts::DB.slots[self.slot].len());
                if self.slot != 4 {
                    self.turn += (i32::from(k.r) - i32::from(k.l)) as f32 * 0.35;
                }
                if k.y {
                    self.start_part_preview()
                } else if k.a {
                    self.designer.parts[self.slot] = self.candidate as u8;
                    self.go(Page::Desk);
                    self.row = self.slot
                } else if k.b {
                    self.go(Page::Desk);
                    self.row = self.slot
                }
            }
            Page::Paint => {
                self.paint = mv(self.paint, v + h, LIVERIES.len());
                self.turn += (i32::from(k.r) - i32::from(k.l)) as f32 * 0.35;
                if v != 0 || h != 0 {
                    self.message.clear();
                }
                if k.a {
                    let id = self.paint as u8;
                    if self.garage.owns(id) {
                        self.designer.livery = id;
                        self.go(Page::Desk);
                        self.row = 5;
                    } else {
                        self.message = "未解锁：选择「玩家驾驶」并取得 S 级可随机解锁".into();
                    }
                } else if k.b {
                    self.go(Page::Desk);
                    self.row = 5;
                }
            }
            Page::Name => {
                self.kb = move_kb(self.kb, h, v);
                if k.select {
                    self.ime.control(ImeAction::CycleLanguage);
                }
                if self.ime.composing() {
                    if k.l2 {
                        self.ime.control(ImeAction::PreviousPage);
                    } else if k.r2 {
                        self.ime.control(ImeAction::NextPage);
                    } else if k.l {
                        self.ime.control(ImeAction::PreviousCandidate);
                    } else if k.r {
                        self.ime.control(ImeAction::NextCandidate);
                    }
                }
                if k.x {
                    self.ime.control(ImeAction::Cancel);
                } else if k.y {
                    self.press_kb(KbKey::Random);
                } else if k.a {
                    self.press_kb(kb_key(self.kb));
                } else if k.start {
                    self.save_name();
                } else if k.b {
                    self.ime.cancel();
                    self.name_source = None;
                    self.rename_id = None;
                    let (page, row) = self.name_return;
                    self.go(page);
                    self.row = row;
                }
            }
            Page::Library => {
                let n = self.garage.entries.len();
                if v != 0 {
                    self.message.clear();
                }
                if k.l || k.r {
                    self.turn += (i32::from(k.r) - i32::from(k.l)) as f32 * 0.35;
                }
                self.row = mv(self.row, v, n);
                if k.b {
                    self.go(Page::Desk)
                } else if n > 0 {
                    let e = self.garage.entries[self.row].clone();
                    if k.a {
                        self.edit = Some(e.id);
                        self.designer = e.design;
                        self.go(Page::Desk)
                    } else if k.x {
                        self.picked = self.row;
                        self.go(Page::Confirm)
                    } else if k.y {
                        self.name_new_design(Some(e.design), NamePrefill::Versioned);
                    } else if k.select {
                        self.rename_id = Some(e.id);
                        self.name_source = None;
                        self.typed = e.design.name.clone();
                        self.name_return = (Page::Library, self.row);
                        self.ime = Ime::gizlet_zh();
                        self.kb = 0;
                        self.cursor = 0;
                        self.go(Page::Name);
                    }
                }
            }
            Page::Confirm => {
                if k.a {
                    let e = self.garage.entries.remove(self.picked);
                    if self.edit == Some(e.id) {
                        self.edit = None
                    }
                    self.dirty = true;
                    self.go(Page::Library);
                } else if k.b {
                    self.go(Page::Library);
                    self.row = self.picked;
                }
            }
            Page::Brief => {
                let slots = self.active_slots();
                let first = self.lineup_row();
                let end = first + slots.len();
                self.row = mv(self.row, v, end + 1);
                if k.b {
                    self.go(Page::Desk)
                } else if k.start || (k.a && self.row == end) {
                    self.start()
                } else {
                    // L1/R1 always cycle the match mode, independent of focus.
                    let mode_step = i32::from(k.r) - i32::from(k.l);
                    if mode_step != 0 {
                        self.mode = MatchMode::ALL[mv(self.mode as usize, mode_step, MatchMode::ALL.len())];
                        let slots = self.active_slots();
                        let end = self.lineup_row() + slots.len();
                        self.row = self.row.min(end);
                    }
                    // A or the right stick changes the highlighted option.
                    let slots = self.active_slots();
                    let first = self.lineup_row();
                    let end = first + slots.len();
                    let rs_step = i32::from(k.rs_right) - i32::from(k.rs_left);
                    let step = if v != 0 || mode_step != 0 { 0 } else if h != 0 { h }
                        else if rs_step != 0 { rs_step } else if k.a { 1 } else { 0 };
                    if step != 0 || k.y {
                        if self.row == 0 && !k.y {
                            self.mode = MatchMode::ALL[mv(self.mode as usize, step, MatchMode::ALL.len())]
                        } else if self.row == 1 && first > 1 && !k.y {
                            self.map = mv(self.map, step, 3)
                        } else if self.row == 2 && self.mode.configurable_driver() && !k.y {
                            self.watch = !self.watch;
                        } else if (first..end).contains(&self.row) {
                            let i = slots[self.row - first];
                            let next = if k.y {
                                LineupSource::Random
                            } else {
                                let options: Vec<_> = std::iter::once(LineupSource::Bench)
                                    .chain(self.garage.entries.iter().map(|e| LineupSource::Hangar(e.id)))
                                    .chain(std::iter::once(LineupSource::Random))
                                    .collect();
                                let current = options.iter().position(|s| *s == self.sources[i]).unwrap_or(0);
                                options[mv(current, step, options.len())]
                            };
                            self.pick(i, next)
                        }
                    }
                }
            }
            Page::Bracket => {
                let finished = self.tournament.as_ref().is_some_and(|cup| cup.champion().is_some());
                if k.b || (finished && (k.a || k.start)) {
                    self.tournament = None;
                    self.battle = None;
                    self.go(Page::Brief);
                } else if k.a || k.start || k.x {
                    self.tournament_match(k.x);
                }
            }
            Page::Fight => {
                let cycle = i32::from(k.r || k.y) - i32::from(k.l);
                if self.watching() && cycle != 0 {
                    if let Some(b) = &self.battle {
                        let mut next = self.focus;
                        for _ in 0..b.bots.len() {
                            next = mv(next, cycle, b.bots.len());
                            if b.bots[next].alive() {
                                self.focus = next;
                                self.view = 0.;
                                self.pitch = 0.;
                                self.camera_hold = 0.;
                                break;
                            }
                        }
                    }
                }
                if k.start {
                    if self.battle.as_ref().is_some_and(|b| b.drill) {
                        self.return_to_parts()
                    } else {
                        if let Some(tutorial) = &mut self.tutorial {
                            tutorial.pause();
                        }
                        self.go(Page::Pause)
                    }
                }
            }
            Page::Finish => {
                if k.start && self.finish.as_ref().is_some_and(|shot| shot.ticks == shot.duration()) {
                    if self.tournament.is_some() {
                        self.battle = None;
                        self.go(Page::Bracket);
                    } else {
                        self.go(Page::Results);
                    }
                }
            }
            Page::Pause => {
                if self.battle.as_ref().is_some_and(|b| b.drill) {
                    if k.start {
                        self.return_to_parts();
                    } else if k.a || k.b {
                        self.go(Page::Fight);
                    }
                    return;
                }
                self.row = mv(self.row, v, 3);
                if k.b || k.start || (k.a && self.row == 0) {
                    let complete = self.tutorial.as_mut().is_some_and(|t| t.resume(k.start));
                    self.go(if complete {
                        Page::TrainingComplete
                    } else {
                        Page::Fight
                    })
                } else if k.a && self.row == 1 {
                    let next = if self.tournament.is_some() {
                        Page::Bracket
                    } else if self.tutorial.take().is_some() || self.watching() {
                        Page::Brief
                    } else {
                        Page::Desk
                    };
                    self.go(next);
                    self.battle = None
                } else if k.a {
                    self.exit = true
                }
            }
            Page::TrainingComplete => {
                if k.y {
                    self.start()
                } else if k.a || k.b || k.start {
                    self.tutorial = None;
                    self.battle = None;
                    self.go(Page::Brief)
                }
            }
            Page::Results => {
                if k.b {
                    self.go(Page::Desk);
                } else if v != 0 {
                    self.row = mv(self.row, v, 3);
                } else if k.a {
                    match self.row {
                        0 => self.start(),
                        1 => self.go(Page::Brief),
                        _ => self.go(Page::Desk),
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod name_tests {
    use super::*;
    use crate::ime::Mode;

    fn tap(g: &mut Game, kb: usize) {
        g.kb = kb;
        g.input(Key {
            a: true,
            ..Default::default()
        });
    }

    #[test]
    fn pinyin_name_commits_and_saves() {
        let mut g = Game::new(Default::default(), 1);
        g.name_new_design(None, NamePrefill::First);
        g.typed.clear();
        assert_eq!(g.ime.mode(), Mode::Latin);
        tap(&mut g, KB_BOTTOM_START); // Mode -> 拼音
        assert_eq!(g.ime.mode(), Mode::Pinyin);
        // n i h a o
        for idx in [35usize, 17, 25, 20, 18] {
            tap(&mut g, idx);
        }
        assert!(g.ime.composing());
        assert_eq!(g.ime.reading(), "nihao");
        tap(&mut g, KB_BOTTOM_START + 1); // 空格上屏
        assert!(!g.ime.composing());
        assert!(g.typed.contains("你好"));
        g.input(Key {
            start: true,
            ..Default::default()
        });
        assert_eq!(g.page, Page::Desk);
        assert_eq!(g.designer.name, g.typed.trim());
    }

    #[test]
    fn mode_order_includes_tournament_and_last_standing() {
        assert_eq!(
            MatchMode::ALL,
            [
                MatchMode::Tutorial,
                MatchMode::Duel,
                MatchMode::Duo,
                MatchMode::Tournament,
                MatchMode::LastStanding,
            ]
        );
    }

    #[test]
    fn part_preview_uses_the_candidate_and_returns_to_it_without_equipping() {
        let mut g = Game::new(Garage::default(), 1);
        let equipped = g.designer.clone();
        let saved = g.garage.store(equipped.clone(), None).unwrap();
        g.edit = Some(saved);
        g.match_ids = vec![Some(saved), None];
        g.map = 2;
        g.mode = MatchMode::Duo;
        g.watch = true;
        g.lineup[0] = Design::target();
        g.row = 3;
        g.input(Key { a: true, ..Key::default() });
        g.input(Key { right: true, ..Key::default() });
        let candidate = g.candidate;
        let design = g.preview();
        assert_ne!(design, equipped);

        g.input(Key { y: true, ..Key::default() });
        assert_eq!(g.page, Page::Fight);
        assert!(g.tutorial.is_none());
        let battle = g.battle.as_mut().unwrap();
        assert_eq!(battle.map, PART_PREVIEW_MAP);
        assert!(battle.drill && !battle.watching());
        assert_eq!(battle.bots.len(), 2);
        assert_eq!(battle.bots[0].d, design);
        assert_eq!(battle.bots[1].d, Design { parts: [2, 2, 2, 0, 2], ..Design::target() });
        battle.tick = crate::sim::MAX_TICKS - 1;
        let bank = battle.bank;
        for i in [0, 1, 0, 1, 0, 1, 0, 1] {
            g.battle.as_mut().unwrap().bots[i].hp = 0;
            for _ in 0..125 {
                g.simulate(Cmd::default());
                assert_eq!(g.page, Page::Fight);
            }
            let battle = g.battle.as_ref().unwrap();
            assert_eq!(battle.bots[i].hp, battle.bots[i].max);
            assert_eq!(battle.bank, bank);
            assert!(battle.outcome.is_none());
        }
        g.go(Page::Pause);
        g.input(Key { down: true, ..Key::default() });
        g.input(Key { a: true, ..Key::default() });
        assert_eq!(g.page, Page::Fight);
        g.input(Key { start: true, ..Key::default() });
        assert_eq!((g.page, g.slot, g.candidate), (Page::Parts, 3, candidate));
        assert_eq!(g.preview(), design);
        assert_eq!(g.designer, equipped);
        assert_eq!((g.mode, g.map, g.watch), (MatchMode::Duo, 2, true));
        let stats = &g.garage.entries[0].stats;
        assert_eq!((stats.matches, stats.wins, stats.kills, stats.deaths), (0, 0, 0, 0));
        assert!(g.battle.is_none() && g.finish.is_none() && g.reward.is_none() && !g.dirty);
    }

    #[test]
    fn spectator_deploys_four_ai_and_ignores_player_input() {
        let mut g = Game::new(Garage::default(), 1);
        g.mode = MatchMode::Duo;
        g.watch = true;
        g.start();
        assert_eq!(g.page, Page::Fight);
        let b = g.battle.as_ref().unwrap();
        assert_eq!(b.bots.len(), 4);
        assert!(!b.training);
        assert_eq!(g.focus, 0);
        // Every slot, including the former player slot, is driven by AI.
        let start = (b.bots[0].x, b.bots[0].z);
        for _ in 0..120 {
            g.simulate(Cmd::default());
        }
        assert!(g.battle.as_ref().unwrap().outcome.is_none());
        let b = g.battle.as_ref().unwrap();
        assert!((b.bots[0].x - start.0).hypot(b.bots[0].z - start.1) > 1.);
        assert!(g.reward.is_none());
    }

    #[test]
    fn spectator_result_never_grants_livery_even_at_s_rank() {
        let mut g = Game::new(Garage::default(), 1);
        g.mode = MatchMode::Duo;
        g.watch = true;
        g.start();
        let b = g.battle.as_mut().unwrap();
        b.outcome = Some(Outcome::Winner(0));
        b.bots[0].contribution = 750.;
        b.bots[0].supports = 2;
        b.bots[0].spent = 1500;
        g.simulate(Cmd::default());
        assert_eq!(g.page, Page::Finish);
        for _ in 0..g.finish.as_ref().unwrap().duration() {
            g.simulate(Cmd::default());
        }
        g.input(Key { start: true, ..Key::default() });
        assert_eq!(g.page, Page::Results);
        assert!(g.reward.is_none());
        assert!(g.garage.unlocked.is_empty());
    }

    #[test]
    fn career_stats_record_garage_mech_even_when_ai_driven() {
        let mut g = Game::new(Garage::default(), 7);
        g.name_new_design(None, NamePrefill::First);
        g.typed = "统计机".into();
        g.save_name();
        let id = g.edit.expect("saved slot");
        // 2v2 spectator: the garage mech is piloted by AI but still counts.
        g.mode = MatchMode::Duo;
        g.watch = true;
        g.sources[0] = LineupSource::Hangar(id);
        g.sources[1] = LineupSource::Hangar(id);
        g.sources[2] = LineupSource::Random;
        g.sources[3] = LineupSource::Random;
        g.refresh_lineup();
        g.start();
        let b = g.battle.as_mut().unwrap();
        b.outcome = Some(Outcome::Winner(1));
        b.bots[0].kills = 1;
        b.bots[0].deaths = 1;
        b.bots[1].kills = 2;
        b.bots[1].deaths = 0;
        g.simulate(Cmd::default());
        let s = &g.garage.entries[0].stats;
        assert_eq!(s.matches, 2);
        assert_eq!(s.kills, 3);
        assert_eq!(s.deaths, 1);
        assert_eq!(s.wins, 0);
        // Random opponents have no slot and are not recorded.
        assert_eq!(g.garage.entries.len(), 1);
    }

    #[test]
    fn select_renames_the_selected_garage_mech() {
        let mut g = Game::new(Garage::default(), 1);
        g.name_new_design(None, NamePrefill::First);
        g.typed = "旧名".into();
        g.save_name();
        for _ in 0..8 {
            g.input(Key { down: true, ..Default::default() });
        }
        g.input(Key { a: true, ..Default::default() });
        assert_eq!(g.page, Page::Library);
        g.input(Key { select: true, ..Default::default() });
        assert_eq!(g.page, Page::Name);
        assert_eq!(g.rename_id, Some(g.garage.entries[0].id));
        g.typed = "新名".into();
        g.save_name();
        assert_eq!(g.page, Page::Library);
        assert_eq!(g.garage.entries[0].design.name, "新名");
        assert_eq!(g.rename_id, None);
    }

    #[test]
    fn existing_design_save_inherits_name() {
        let mut g = Game::new(Default::default(), 1);
        g.name_new_design(None, NamePrefill::First);
        g.typed = "苍隼".into();
        g.save_name();
        assert_eq!(g.page, Page::Desk);
        let id = g.edit.expect("first save sets edit");
        assert_eq!(g.garage.entries[0].design.name, "苍隼");

        // Load the existing design back from the hangar.
        for _ in 0..8 {
            g.input(Key { down: true, ..Default::default() });
        }
        assert_eq!(g.row, 8);
        g.input(Key { a: true, ..Default::default() });
        assert_eq!(g.page, Page::Library);
        g.input(Key { a: true, ..Default::default() });
        assert_eq!(g.page, Page::Desk);
        assert_eq!(g.edit, Some(id));
        assert_eq!(g.designer.name, "苍隼");

        // Save updates the same slot and keeps the original name.
        for _ in 0..6 {
            g.input(Key { down: true, ..Default::default() });
        }
        assert_eq!(g.row, 6);
        g.input(Key { a: true, ..Default::default() });
        assert_eq!(g.page, Page::Desk);
        assert_eq!(g.garage.entries.len(), 1);
        assert_eq!(g.garage.entries[0].id, id);
        assert_eq!(g.garage.entries[0].design.name, "苍隼");

        // Save As opens the naming page prefilled with the original name + V2.
        for _ in 0..7 {
            g.input(Key { down: true, ..Default::default() });
        }
        assert_eq!(g.row, 7);
        g.input(Key { a: true, ..Default::default() });
        assert_eq!(g.page, Page::Name);
        assert_eq!(g.typed, "苍隼V2");
        // Saving the copy binds the new slot; Save As again bumps V2 -> V3.
        g.input(Key { start: true, ..Default::default() });
        assert_eq!(g.page, Page::Desk);
        assert_eq!(g.garage.entries.len(), 2);
        for _ in 0..7 {
            g.input(Key { down: true, ..Default::default() });
        }
        g.input(Key { a: true, ..Default::default() });
        assert_eq!(g.page, Page::Name);
        assert_eq!(g.typed, "苍隼V3");
        g.input(Key { b: true, ..Default::default() });
        assert_eq!(g.page, Page::Desk);
        assert_eq!(g.row, 7);

        // Hangar Y copy of the V2 design also prefills V3.
        g.input(Key { down: true, ..Default::default() });
        assert_eq!(g.row, 8);
        g.input(Key { a: true, ..Default::default() });
        assert_eq!(g.page, Page::Library);
        g.input(Key { down: true, ..Default::default() });
        assert_eq!(g.row, 1);
        g.input(Key { y: true, ..Default::default() });
        assert_eq!(g.page, Page::Name);
        assert_eq!(g.typed, "苍隼V3");
    }

    #[test]
    fn first_save_prefills_random_callsign() {
        let mut g = Game::new(Default::default(), 7);
        assert!(g.edit.is_none());
        for _ in 0..6 {
            g.input(Key { down: true, ..Default::default() });
        }
        assert_eq!(g.row, 6);
        g.input(Key { a: true, ..Default::default() });
        assert_eq!(g.page, Page::Name);
        let names: Vec<String> = CALLSIGN_PREFIXES
            .iter()
            .flat_map(|p| CALLSIGN_ROLES.iter().map(move |r| format!("{p}{r}")))
            .collect();
        assert!(names.contains(&g.typed), "unexpected callsign {}", g.typed);
        assert_ne!(g.typed, Design::default().name);
        g.input(Key { start: true, ..Default::default() });
        assert_eq!(g.page, Page::Desk);
        assert_eq!(g.designer.name, g.typed);
        assert_eq!(g.garage.entries[0].design.name, g.typed);
    }

    #[test]
    fn versioned_name_bumps_trailing_suffix() {
        assert_eq!(versioned_name("苍隼"), "苍隼V2");
        assert_eq!(versioned_name("苍隼V1"), "苍隼V2");
        assert_eq!(versioned_name("苍隼V2"), "苍隼V3");
        assert_eq!(versioned_name("苍隼V9"), "苍隼V10");
        assert_eq!(versioned_name("苍隼V10"), "苍隼V11");
        assert_eq!(versioned_name("Vanguard"), "VanguardV2");
        // Long bases are trimmed so the suffix still fits NAME_LIMIT.
        let long = "一二三四五六七八九十";
        assert_eq!(versioned_name(&long.repeat(2)), format!("{long}V2"));
        let end = "一二三四五六七八九V10";
        let bumped = versioned_name(end);
        assert_eq!(bumped.chars().count(), NAME_LIMIT);
        assert!(bumped.ends_with("V11"));
    }

    #[test]
    fn random_design_only_uses_owned_liveries() {
        let mut g = Game::new(Default::default(), 1);
        // A fresh hangar only owns the standard finish.
        for _ in 0..100 {
            let d = g.random_design(false);
            assert_eq!(d.livery, 0);
        }
        g.garage.unlock(3);
        g.garage.unlock(14);
        let mut seen = std::collections::HashSet::new();
        for _ in 0..200 {
            let d = g.random_design(false);
            assert!(matches!(d.livery, 0 | 3 | 14));
            seen.insert(d.livery);
        }
        assert_eq!(seen.len(), 3);
    }

    #[test]
    fn bench_random_keeps_bound_design_name_and_slot() {
        let mut g = Game::new(Default::default(), 1);
        g.name_new_design(None, NamePrefill::First);
        g.typed = "苍隼".into();
        g.save_name();
        let id = g.edit.expect("first save sets edit");

        g.input(Key { y: true, ..Default::default() });
        assert_eq!(g.designer.name, "苍隼");
        assert_eq!(g.edit, Some(id));
        assert!(g.garage.owns(g.designer.livery));

        // Saving the randomized build updates the same slot under its name.
        for _ in 0..6 {
            g.input(Key { down: true, ..Default::default() });
        }
        assert_eq!(g.row, 6);
        g.input(Key { a: true, ..Default::default() });
        assert_eq!(g.page, Page::Desk);
        assert_eq!(g.garage.entries.len(), 1);
        assert_eq!(g.garage.entries[0].id, id);
        assert_eq!(g.garage.entries[0].design.name, "苍隼");
        assert_eq!(g.garage.entries[0].design.parts, g.designer.parts);
    }

    #[test]
    fn bench_uses_the_saved_name_only_when_the_design_matches_its_slot() {
        let mut g = Game::new(Garage::default(), 17);
        let start = Key { start: true, ..Key::default() };
        let launch = |g: &mut Game, expected: &str| {
            g.go(Page::Desk);
            g.input(start);
            let design = &g.battle.as_ref().unwrap().bots[0].d;
            assert_eq!(design.name, expected);
            assert_eq!(design.parts, g.designer.parts);
            assert_eq!(design.livery, g.designer.livery);
        };
        launch(&mut g, BENCH_BATTLE_NAME);

        let saved = Design { name: "苍隼".into(), ..g.designer.clone() };
        g.store(saved.clone(), None);
        launch(&mut g, "苍隼");
        g.designer.parts[4] = (g.designer.parts[4] + 1) % 6;
        launch(&mut g, BENCH_BATTLE_NAME);
        g.designer.parts = saved.parts;
        launch(&mut g, "苍隼");
        g.garage.unlock(1);
        g.designer.livery = 1;

        g.mode = MatchMode::Tournament;
        g.go(Page::Brief);
        g.pick(1, LineupSource::Hangar(g.edit.unwrap()));
        g.start();
        let cup = g.tournament.as_ref().unwrap();
        assert_eq!(cup.entrants[0].name, BENCH_BATTLE_NAME);
        assert_eq!(cup.entrants[0].livery, 1);
        assert_eq!(cup.entrants[1], saved);

        g.mode = MatchMode::Duel;
        g.store(g.designer.clone(), g.edit);
        launch(&mut g, "苍隼");
    }

    #[test]
    fn roster_sources_cycle_between_bench_saved_designs_and_random() {
        let mut g = Game::new(Garage::default(), 17);
        let saved = Design { name: "苍隼".into(), ..Design::from_code(2345) };
        let first = g.garage.store(Design::default(), None).unwrap();
        let second = g.garage.store(saved.clone(), None).unwrap();
        g.go(Page::Brief);
        assert_eq!((g.source_name(0), g.source_name(2)), ("工作台", "随机"));

        let cycle = Key { a: true, ..Key::default() };
        g.row = g.lineup_row() + 1;
        g.input(cycle);
        assert_eq!(g.lineup[2].name, BENCH_BATTLE_NAME);
        assert_eq!(g.lineup[2].parts, g.designer.parts);
        assert_eq!(g.source_name(2), "工作台");
        g.input(cycle);
        assert_eq!(g.sources[2], LineupSource::Hangar(first));
        g.input(cycle);
        assert_eq!(g.lineup[2], saved);
        g.input(cycle);
        assert_eq!(g.source_name(2), "随机");

        g.pick(2, LineupSource::Hangar(second));
        g.garage.entries.retain(|e| e.id != first);
        g.go(Page::Brief);
        assert_eq!(g.lineup[2], saved);
        g.garage.entries.clear();
        g.go(Page::Brief);
        assert_eq!(g.source_name(2), "随机");
        assert!(g.lineup[2].valid());
    }

    #[test]
    fn brief_vertical_navigation_and_horizontal_editing() {
        let mut g = Game::new(Garage::default(), 17);
        g.mode = MatchMode::Duel;
        g.go(Page::Brief);
        let first = g.lineup_row(); // 3
        let count = first + g.active_slots().len() + 1; // 3 + 2 + 1 = 6

        g.input(Key { right: true, ..Key::default() });
        assert_eq!((g.row, g.mode), (0, MatchMode::Duo));
        g.input(Key { left: true, ..Key::default() });
        assert_eq!((g.row, g.mode), (0, MatchMode::Duel));
        g.input(Key { up: true, ..Key::default() });
        assert_eq!(g.row, count - 1);
        g.input(Key { down: true, ..Key::default() });
        assert_eq!(g.row, 0);
        g.input(Key { down: true, right: true, ..Key::default() });
        assert_eq!((g.row, g.map), (1, 0));

        // L1/R1 always cycle the match mode even when focus is on another row.
        g.row = 1;
        g.input(Key { r: true, ..Key::default() });
        assert_eq!(g.mode, MatchMode::Duo);
        assert_eq!(g.row, 1);
        assert_eq!(g.map, 0);
        g.row = 2;
        g.input(Key { l: true, ..Key::default() });
        assert_eq!(g.mode, MatchMode::Duel);
        assert!(!g.watch);

        // Cycling into the tutorial hides rows; the cursor clamps to the
        // valid action row instead of pointing at a hidden slot.
        g.row = 2;
        g.input(Key { l: true, ..Key::default() }); // Duel -> Tutorial
        assert_eq!(g.mode, MatchMode::Tutorial);
        assert_eq!(g.row, 1);
        g.input(Key { r: true, ..Key::default() });
        assert_eq!(g.mode, MatchMode::Duel);
        assert_eq!(g.row, 1);

        // Right stick changes the highlighted map option, not the mode.
        g.row = 1;
        g.input(Key { rs_right: true, ..Key::default() });
        assert_eq!(g.map, 1);
        assert_eq!(g.mode, MatchMode::Duel);
        g.input(Key { rs_right: true, ..Key::default() });
        assert_eq!(g.map, 2);
        g.input(Key { rs_left: true, ..Key::default() });
        assert_eq!(g.map, 1);

        // A changes the highlighted map option as well.
        g.input(Key { a: true, ..Key::default() });
        assert_eq!(g.map, 2);

        // Bumpers keep cycling the mode while the map row has focus.
        g.input(Key { r: true, ..Key::default() });
        assert_eq!(g.mode, MatchMode::Duo);
        assert_eq!(g.row, 1);
        assert_eq!(g.map, 2);

        // The driver toggle flips once per A/right-stick press.
        g.input(Key { l: true, ..Key::default() });
        g.row = 2;
        g.input(Key { rs_right: true, ..Key::default() });
        assert!(g.watch);
        g.input(Key { a: true, ..Key::default() });
        assert!(!g.watch);

        // Right stick on the mode row cycles the mode.
        g.row = 0;
        g.input(Key { rs_right: true, ..Key::default() });
        assert_eq!(g.mode, MatchMode::Duo); // Duel -> Duo

        // A on a slot cycles its source; bumpers still cycle mode, and
        // horizontal input edits the same slot.
        g.row = first + 1;
        let slot = g.active_slots()[g.row - first];
        let source = g.sources[slot];
        g.input(Key { a: true, ..Key::default() });
        assert_ne!(g.sources[slot], source);
        assert_eq!(g.row, first + 1);
        let cycled = g.sources[slot];
        g.input(Key { r: true, ..Key::default() });
        assert_eq!(g.mode, MatchMode::Tournament);
        assert_eq!(g.sources[slot], cycled);
        g.input(Key { right: true, ..Key::default() });
        assert_eq!(g.row, first + 1);
        assert_ne!(g.sources[slot], cycled);
    }

    #[test]
    fn brief_random_keeps_player_name_only_for_own_slot() {
        let mut g = Game::new(Default::default(), 1);
        g.name_new_design(None, NamePrefill::First);
        g.typed = "苍隼".into();
        g.save_name();
        g.mode = MatchMode::Duel;
        g.go(Page::Brief);

        // The player slot is randomized with the bound name kept.
        g.row = g.lineup_row();
        g.input(Key { y: true, ..Default::default() });
        assert_eq!(g.lineup[0].name, "苍隼");
        assert!(g.garage.owns(g.lineup[0].livery));

        // The opponent slot gets its own random callsign.
        g.row = g.lineup_row() + 1;
        g.input(Key { y: true, ..Default::default() });
        assert_ne!(g.lineup[2].name, "苍隼");
        assert!(g.garage.owns(g.lineup[2].livery));
    }

    #[test]
    fn name_limit_backspace_and_cancel() {
        let mut g = Game::new(Default::default(), 1);
        g.name_new_design(None, NamePrefill::First);
        g.typed.clear();
        tap(&mut g, KB_BOTTOM_START); // 拼音
        for idx in [35usize, 17, 25, 20, 18] {
            tap(&mut g, idx); // nihao
        }
        tap(&mut g, KB_BOTTOM_START + 1); // 空格上屏
        assert_eq!(g.typed.chars().count(), 2);
        assert!(!g.ime.composing());
        // Backspace removes the last committed character once no reading is open.
        tap(&mut g, KB_BOTTOM_START + 2);
        assert_eq!(g.typed.chars().count(), 1);
        // X cancels an active composition without touching committed text.
        tap(&mut g, 35);
        let before = g.typed.clone();
        g.input(Key {
            x: true,
            ..Default::default()
        });
        assert!(!g.ime.composing());
        assert_eq!(g.typed, before);
        // Latin mode caps the name at NAME_LIMIT characters.
        tap(&mut g, KB_BOTTOM_START); // 切回 ABC
        assert_eq!(g.ime.mode(), Mode::Latin);
        for _ in 0..20 {
            tap(&mut g, 10); // q
        }
        assert_eq!(g.typed.chars().count(), NAME_LIMIT);
    }
}

#[cfg(test)]
mod bench_tests {
    use super::*;

    fn bench_garage(designer: Design, edit: Option<u32>, row: usize, turn: f32) -> Garage {
        let mut garage = Garage::default();
        garage.bench = Some(BenchState {
            designer,
            edit,
            row,
            turn,
        });
        garage
    }

    #[test]
    fn restores_the_last_workbench_on_launch() {
        let mut garage = Garage::default();
        let id = garage.store(Design::default(), None).unwrap();
        garage.bench = Some(BenchState {
            designer: Design {
                name: "赤岩试作".into(),
                parts: [5, 4, 3, 2, 1],
                livery: 0,
            },
            edit: Some(id),
            row: 6,
            turn: 2.5,
        });
        let g = Game::new(garage, 3);
        assert_eq!(g.page, Page::Desk);
        assert_eq!(g.designer.parts, [5, 4, 3, 2, 1]);
        assert_eq!(g.designer.name, "赤岩试作");
        assert_eq!(g.edit, Some(id));
        assert_eq!(g.row, 6);
        assert!((g.turn - 2.5).abs() < 1e-6);
    }

    #[test]
    fn missing_slot_and_out_of_range_focus_are_normalized() {
        let garage = bench_garage(Design::default(), Some(99), 42, f32::NAN);
        let g = Game::new(garage, 3);
        assert!(g.edit.is_none());
        assert_eq!(g.row, DESK_ROWS - 1);
        assert_eq!(g.turn, 0.);
    }

    #[test]
    fn invalid_blueprint_discards_the_saved_workbench() {
        let bad = Design {
            name: "越界机体".into(),
            parts: [6, 0, 0, 0, 0],
            livery: 0,
        };
        let garage = bench_garage(bad, None, 3, 1.);
        let g = Game::new(garage, 3);
        assert_eq!(g.designer, Design::default());
        assert!(g.garage.bench.is_none());
    }

    #[test]
    fn unowned_livery_discards_the_saved_workbench() {
        let mut garage = Garage::default();
        garage.unlocked = vec![3];
        let designer = Design {
            name: "涂装未拥有".into(),
            parts: [0, 0, 0, 0, 0],
            livery: 11,
        };
        garage.bench = Some(BenchState {
            designer,
            edit: None,
            row: 3,
            turn: 1.,
        });
        let g = Game::new(garage, 3);
        assert_eq!(g.designer.livery, Design::default().livery);
        assert!(g.garage.bench.is_none());
    }

    #[test]
    fn snapshot_only_exposed_while_on_the_desk() {
        let mut g = Game::new(Garage::default(), 3);
        assert!(g.bench_snapshot().is_some());
        g.go(Page::Brief);
        assert!(g.bench_snapshot().is_none());
    }
}
