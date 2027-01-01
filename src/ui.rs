use crate::model::color;
mod competition;
pub(crate) use competition::LAST_STANDING_COLORS;
mod instruments;
mod workbench;
use mech_designer::{
    arena,
    flow::{Game, KB_BOTTOM, KB_BOTTOM_START, KB_ROWS, KbKey, MatchMode, NAME_LIMIT, Page},
    parts::{DB, LIVERIES, SLOTS, hex_color},
    sim::{Outcome, score},
    tutorial::{self, Lesson},
};
use raylib_sys as r;
use std::{ffi::CString, path::Path};
const INK: u32 = 0xf0eadc; // sheet stock
const DEEP: u32 = 0x203d3c;
const RULE: u32 = 0xc8c1ad;
const HAZE: u32 = 0xe4ddca;
const PAPER: u32 = 0x243c3b;
const DIM: u32 = 0x53655d;
const MINT: u32 = 0x32665f;
const BRASS: u32 = 0x915230;
pub struct Ui {
    pub hints: crate::input_hints::InputHints,
    pub s: f32,
    pub ox: f32,
    pub oy: f32,
    fonts: Vec<r::Font>,
    interface: std::collections::HashSet<char>,
    font_paths: Vec<CString>,
    extra: std::cell::RefCell<Vec<Option<(std::collections::BTreeSet<char>, r::Font)>>>,
    swatches: r::Texture2D,
    marks: r::Texture2D,
    instruments: r::Texture2D,
    posters:r::Texture2D,
    pub size: (i32, i32),
    bench_selection: std::cell::Cell<(Page, usize, f32)>,
}
impl Ui {
    pub fn load(root: &Path, config: &gizlet_device_input::InputConfig) -> Self {
        let w = unsafe { r::GetScreenWidth() };
        let h = unsafe { r::GetScreenHeight() };
        let s = (w as f32 / 640.).min(h as f32 / 480.).max(0.1);
        let repertoire = std::fs::read_to_string(root.join("fonts/interface.txt"))
            .expect("interface repertoire");
        let mut chars = repertoire.chars().map(|c| c as i32).collect::<Vec<_>>();
        let mut fonts = vec![];
        let mut font_paths = vec![];
        for (pt, bold) in [
            (20, false),
            (22, false),
            (22, true),
            (26, true),
            (32, true),
            (48, true),
        ] {
            let name = if bold {
                "GizletSans-Bold.ttf"
            } else {
                "GizletSans-Regular.ttf"
            };
            let p = std::env::var_os("GIZLET_FONT_DIR")
                .map(std::path::PathBuf::from)
                .map(|p| p.join(name))
                .filter(|p| p.is_file())
                .unwrap_or_else(|| root.join("fonts").join(name));
            let c = CString::new(p.to_string_lossy().as_bytes()).unwrap();
            let f = unsafe {
                r::LoadFontEx(
                    c.as_ptr(),
                    (pt as f32 * s).round().max(1.) as i32,
                    chars.as_mut_ptr(),
                    chars.len() as i32,
                )
            };
            assert!(f.texture.id != 0);
            fonts.push(f);
            font_paths.push(c);
        }
        Self {
            hints: crate::input_hints::InputHints::new(config),
            s,
            ox: (w as f32 - 640. * s) * 0.5,
            oy: (h as f32 - 480. * s) * 0.5,
            fonts,
            interface: repertoire.chars().collect(),
            font_paths,
            extra: std::cell::RefCell::new(vec![None; 6]),
            swatches: crate::model::texture(&root.join("textures/enamel-book.png")),
            marks: crate::model::texture(&root.join("textures/technique-marks.png")),
            instruments: crate::model::texture(&root.join("textures/combat-instruments.png")),
            posters:crate::model::texture(&root.join("textures/league-posters.png")),
            size: (w, h),
            bench_selection: std::cell::Cell::new((Page::Desk, usize::MAX, 0.)),
        }
    }
    pub fn resize(&mut self, w: i32, h: i32) {
        if (w, h) == self.size || w <= 0 || h <= 0 {
            return;
        }
        let s = (w as f32 / 640.).min(h as f32 / 480.).max(0.1);
        for f in self.fonts.drain(..) {
            unsafe {
                r::UnloadFont(f);
            }
        }
        for (_, f) in self.extra.get_mut().drain(..).flatten() {
            unsafe {
                r::UnloadFont(f);
            }
        }
        let paths: Vec<*const std::os::raw::c_char> =
            self.font_paths.iter().map(|c| c.as_ptr()).collect();
        let mut codes = self.interface.iter().map(|c| *c as i32).collect::<Vec<_>>();
        let mut fonts = vec![];
        for (i, pt) in [20, 22, 22, 26, 32, 48].into_iter().enumerate() {
            let f = unsafe {
                r::LoadFontEx(
                    paths[i],
                    (pt as f32 * s).round().max(1.) as i32,
                    codes.as_mut_ptr(),
                    codes.len() as i32,
                )
            };
            assert!(f.texture.id != 0);
            fonts.push(f);
        }
        self.fonts = fonts;
        self.extra = std::cell::RefCell::new(vec![None; 6]);
        self.s = s;
        self.ox = (w as f32 - 640. * s) * 0.5;
        self.oy = (h as f32 - 480. * s) * 0.5;
        self.size = (w, h);
    }
    pub fn rect(&self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        unsafe {
            r::DrawRectangle(
                (self.ox + x as f32 * self.s).round() as i32,
                (self.oy + y as f32 * self.s).round() as i32,
                (w as f32 * self.s).ceil() as i32,
                (h as f32 * self.s).ceil() as i32,
                color(c),
            )
        }
    }
    fn font_for(&self, text: &str, k: usize) -> r::Font {
        if text.chars().all(|c| self.interface.contains(&c)) {
            return self.fonts[k];
        }
        let mut cache = self.extra.borrow_mut();
        if let Some((chars, font)) = &cache[k] {
            if text.chars().all(|c| chars.contains(&c)) {
                return *font;
            }
        }
        let mut chars = std::collections::BTreeSet::new();
        if let Some((old, font)) = cache[k].take() {
            if old.len() + text.chars().count() < 256 {
                chars = old;
            }
            unsafe {
                r::UnloadFont(font);
            }
        }
        chars.extend(text.chars());
        let mut codes = chars.iter().map(|c| *c as i32).collect::<Vec<_>>();
        let font = unsafe {
            r::LoadFontEx(
                self.font_paths[k].as_ptr(),
                self.fonts[k].baseSize,
                codes.as_mut_ptr(),
                codes.len() as i32,
            )
        };
        cache[k] = Some((chars, font));
        font
    }
    pub fn txt(&self, x: i32, y: i32, text: &str, k: usize, c: u32) {
        self.text_in_width(x, y, text, k, c, None);
    }
    fn text_in_width(&self, x: i32, y: i32, text: &str, k: usize, c: u32, width: Option<i32>) {
        let text = self.hints.render(text);
        let f = self.font_for(&text, k);
        let s = CString::new(text.as_ref()).unwrap();
        unsafe {
            let size = f.baseSize as f32;
            let size = width.map_or(size, |width| {
                let measured = r::MeasureTextEx(f, s.as_ptr(), size, 0.).x;
                size * (width as f32 * self.s / measured.max(1.)).min(1.)
            });
            r::DrawTextEx(
                f,
                s.as_ptr(),
                r::Vector2 {
                    x: (self.ox + x as f32 * self.s).round(),
                    y: (self.oy + y as f32 * self.s).round(),
                },
                size,
                0.,
                color(c),
            )
        }
    }
    pub fn centered(&self, x: i32, y: i32, text: &str, k: usize, c: u32) {
        let text = self.hints.render(text);
        let f = self.font_for(&text, k);
        let a = CString::new(text.as_ref()).unwrap();
        let size = unsafe { r::MeasureTextEx(f, a.as_ptr(), f.baseSize as f32, 0.) };
        self.txt(x - (size.x / self.s * 0.5) as i32, y, &text, k, c)
    }
    fn swatch(&self, id: usize, x: i32, y: i32, w: i32, h: i32) {
        unsafe {
            r::DrawTexturePro(
                self.swatches,
                r::Rectangle {
                    x: (id % 4 * 192 + 1) as f32,
                    y: (id / 4 * 192 + 1) as f32,
                    width: 190.,
                    height: 190.,
                },
                r::Rectangle {
                    x: self.ox + x as f32 * self.s,
                    y: self.oy + y as f32 * self.s,
                    width: w as f32 * self.s,
                    height: h as f32 * self.s,
                },
                r::Vector2 { x: 0., y: 0. },
                0.,
                color(0xffffff),
            );
        }
    }
    fn band(&self, title: &str, tag: &str) {
        self.rect(0, 0, 640, 55, DEEP);
        self.rect(0,0,640,2,0xcbab7d);
        for i in 0..19{self.rect(278+i*8,42,2,if i%3==0{8}else{4},0x526e65);}
        self.rect(16, 15, 4, 27, 0xc59462);
        self.rect(23, 15, 2, 17, 0xe8d5b8);
        self.txt(35, 9, title, 4, INK);
        self.txt(453, 19, tag, 0, 0xc6d6c5);
        self.rect(0, 53, 640, 3, 0xbc9872);
    }
    fn foot(&self, s: &str) {
        self.rect(0, 444, 640, 36, DEEP);
        self.rect(0, 444, 640, 1, 0x95a79b);
        self.text_in_width(14, 450, s, 0, INK, Some(612))
    }
    fn line(&self, x: i32, y: i32, w: i32, label: &str, sel: bool, h: i32) {
        if sel {
            self.rect(x, y, w, h, MINT);
            self.rect(x, y, 4, h, 0xc59562);
            self.rect(x+w-13,y+4,8,2,0x92beab);
            self.rect(x+w-7,y+4,2,7,0x92beab);
        } else {
            self.rect(x + 6, y + h - 1, w - 12, 1, RULE);
        }
        self.text_in_width(
            x + 12,
            y + 4,
            label,
            if sel { 2 } else { 1 },
            if sel { INK } else { PAPER },
            Some(w - 24),
        );
    }
    fn kb_key(&self, x: i32, y: i32, w: i32, h: i32, focused: bool, label: &str) {
        if focused {
            self.rect(x, y, w, h, MINT);
        } else {
            self.rect(x, y, w, h, HAZE);
        }
        let color = if focused { INK } else { PAPER };
        let f = self.font_for(label, 1);
        let c = CString::new(label).unwrap();
        let width_px = unsafe { r::MeasureTextEx(f, c.as_ptr(), f.baseSize as f32, 0.).x };
        let tx = x + (w - (width_px / self.s) as i32) / 2;
        let glyph = (self.fonts[1].baseSize as f32 / self.s) as i32;
        let ty = y + (h - glyph) / 2;
        self.txt(tx, ty, label, 1, color);
    }
    fn livery_lock(&self) {
        let gold = 0xffd498;
        let panel = 0x172e32;
        self.rect(248, 68, 378, 296, panel);
        self.rect(248, 68, 378, 2, 0x8c715d);
        self.rect(248, 362, 378, 2, 0x8c715d);
        let point = |x: f32, y: f32| r::Vector2 {
            x: self.ox + x * self.s,
            y: self.oy + y * self.s,
        };
        unsafe {
            r::DrawRing(point(437., 159.), 33. * self.s, 46. * self.s, 180., 360., 36, color(gold));
        }
        self.rect(391, 159, 13, 24, gold);
        self.rect(470, 159, 13, 24, gold);
        self.rect(374, 178, 126, 76, gold);
        unsafe {
            r::DrawCircleV(point(437., 211.), 10. * self.s, color(panel));
        }
        self.rect(432, 213, 10, 19, panel);
        self.centered(437, 270, "未解锁", 4, gold);
        self.centered(437, 310, "选择「玩家驾驶」参赛", 1, 0xc3d0bd);
        self.centered(437, 335, "取得 S 级可随机解锁", 1, 0xc3d0bd);
    }
    pub fn draw(&self, g: &Game, now: f32) {
        let d = g.preview();
        if !matches!(g.page, Page::Desk | Page::Parts) && self.bench_selection.get().0 != g.page {
            self.bench_selection.set((g.page, 0, now));
        }
        match g.page {
            Page::Desk | Page::Parts => self.draw_workbench(g, &d, now),
            Page::Paint => {
                let id = g.paint;
                let livery = &LIVERIES[id];
                let owned = g.garage.owns(id as u8);
                let applied = g.designer.livery as usize == id;
                self.band(
                    "外观涂装",
                    &format!("{}/{} 已解锁", 1 + g.garage.unlocked.len(), LIVERIES.len()),
                );
                self.rect(0, 56, 235, 314, INK);
                self.txt(
                    17,
                    68,
                    &format!("色样  {:02} / {:02}", id + 1, LIVERIES.len()),
                    0,
                    DIM,
                );
                self.rect(16, 99, 194, 127, HAZE);
                self.swatch(id, 16, 99, 126, 126);
                for (k, c) in livery.colors.iter().enumerate() {
                    self.rect(151, 103 + k as i32 * 30, 50, 23, hex_color(c));
                }
                self.txt(16, 239, &livery.name, 4, PAPER);
                self.txt(17, 282, &livery.rarity, 2, BRASS);
                self.rect(17, 317, 191, 1, RULE);
                self.txt(
                    17,
                    330,
                    if applied {
                        "使用中"
                    } else if owned {
                        "已拥有 · @a@ 装上"
                    } else {
                        "未解锁 · S 级奖励"
                    },
                    0,
                    MINT,
                );
                if owned {
                    self.rect(248, 323, 378, 42, DEEP);
                    self.txt(258, 333, "装配预览", 0, 0xc3d0bd);
                    self.txt(364, 330, &d.name, 2, INK);
                } else {
                    self.livery_lock();
                }
                self.rect(0, 370, 640, 74, INK);
                self.rect(12, 373, 616, 1, RULE);
                for j in 0..LIVERIES.len() {
                    let x = 15 + j as i32 * 41;
                    if j == id {
                        self.rect(x - 3, 381, 40, 52, DEEP);
                    }
                    self.swatch(j, x, 384, 34, 34);
                    self.rect(
                        x,
                        422,
                        34,
                        4,
                        if j == id {
                            0xd59a62
                        } else if g.garage.owns(j as u8) {
                            MINT
                        } else {
                            RULE
                        },
                    );
                }
                self.foot(if g.message.is_empty() {
                    if owned {
                        "@left@/@right@ 选色   @l1@/@r1@ 转台   @a@ 装上   @b@ 返回"
                    } else {
                        "@left@/@right@ 选色   @b@ 返回"
                    }
                } else {
                    &g.message
                })
            }
            Page::Library => {
                let total = g.garage.entries.len();
                self.band("我的机库", &format!("{} / {}", total, mech_designer::garage::CAPACITY));
                self.rect(0, 56, 254, 388, INK);
                if total == 0 {
                    self.txt(
                        12,
                        110,
                        "保存后在这里选择设计",
                        0,
                        DIM,
                    )
                }
                for i in (g.row / 8 * 8)..(g.row / 8 * 8 + 8).min(total) {
                    let e = &g.garage.entries[i];
                    let y = 74 + (i % 8) as i32 * 44;
                    self.line(8, y, 238, &e.design.name, i == g.row, 42);
                    let rate = e
                        .stats
                        .win_rate()
                        .map(|r| format!("{}%", (r * 100.).round()))
                        .unwrap_or_else(|| "无".into());
                    let sub = format!(
                        "击坠 {}  被击坠 {}  胜率 {}",
                        e.stats.kills, e.stats.deaths, rate
                    );
                    self.text_in_width(
                        20,
                        y + 23,
                        &sub,
                        0,
                        if i == g.row { 0xcfe0d3 } else { DIM },
                        Some(200),
                    );
                }
                if total > 0 {
                    self.rect(258, 298, 375, 141, INK);
                    self.txt(
                        268,
                        304,
                        &format!("COST {}   耐久 {}", d.cost(), d.p(0).n("hp")),
                        2,
                        MINT,
                    );
                    let rows = [
                        format!("{} / {}", d.p(0).name, d.p(1).name),
                        format!("{} / {}", d.p(2).name, d.p(3).name),
                        d.p(4).name.clone(),
                        format!("涂装  {}", LIVERIES[d.livery as usize].name),
                    ];
                    for (row, label) in rows.iter().enumerate() {
                        self.txt(
                            268,
                            330 + row as i32 * 21,
                            label,
                            0,
                            if row == 3 { MINT } else { PAPER },
                        );
                    }
                    let s = &g.garage.entries[g.row].stats;
                    let rate = s
                        .win_rate()
                        .map(|r| format!("{:.0}%", r * 100.))
                        .unwrap_or_else(|| "无".into());
                    self.txt(
                        268,
                        418,
                        &format!(
                            "生涯 {} 场  胜率 {}  击坠 {}  被击坠 {}",
                            s.matches, rate, s.kills, s.deaths
                        ),
                        0,
                        MINT,
                    );
                }
                self.foot(if g.message.is_empty() {
                    "@a@ 载入   @x@ 删除   @y@ 复制   @select@ 改名   @b@ 返回"
                } else {
                    &g.message
                })
            }
            Page::Name => {
                self.band("命名设计", "设计铭牌");
                // Name field: committed text plus the live pinyin reading.
                self.rect(24, 62, 592, 46, HAZE);
                let composing = g.ime.composing();
                let typed_cap = if composing { 388 } else { 568 };
                self.text_in_width(36, 74, &g.typed, 1, PAPER, Some(typed_cap));
                let mut tx = 36;
                if !g.typed.is_empty() {
                    let f = self.font_for(&g.typed, 1);
                    let c = CString::new(g.typed.as_str()).unwrap();
                    let w = unsafe {
                        r::MeasureTextEx(f, c.as_ptr(), self.fonts[1].baseSize as f32, 0.).x
                    };
                    tx += (w / self.s) as i32;
                    tx = tx.min(36 + typed_cap);
                }
                if composing {
                    let reading_cap = (424 - tx - 2).max(24);
                    self.text_in_width(tx + 2, 74, g.ime.reading(), 1, BRASS, Some(reading_cap));
                    let start = g.ime.page_start();
                    let pages = (g.ime.choices().len() + 4) / 5;
                    self.txt(430, 76, &format!("{}/{}", start / 5 + 1, pages), 0, BRASS);
                }
                self.txt(
                    556,
                    76,
                    &format!("{}/{}", g.typed.chars().count(), NAME_LIMIT),
                    0,
                    DIM,
                );
                // Mode chip and candidate strip (five per page).
                self.rect(24, 114, 58, 40, DEEP);
                self.centered(53, 123, g.ime.mode().label(), 1, INK);
                let page = g.ime.page();
                let page_start = g.ime.page_start();
                let selected = g.ime.selected();
                for (i, cand) in page.iter().enumerate() {
                    let x = 90 + i as i32 * 104;
                    let focused = page_start + i == selected;
                    self.rect(x, 114, 100, 40, if focused { MINT } else { HAZE });
                    self.text_in_width(
                        x + 10,
                        123,
                        &cand.text,
                        1,
                        if focused { INK } else { PAPER },
                        Some(80),
                    );
                }
                // Four letter rows, ten keys each.
                for row in 0..4 {
                    for col in 0..10 {
                        let idx = row * 10 + col;
                        let key = KB_ROWS[row][col];
                        let label = match key {
                            KbKey::Char(s) => s,
                            _ => "",
                        };
                        self.kb_key(
                            24 + col as i32 * 59,
                            160 + row as i32 * 49,
                            54,
                            44,
                            g.kb == idx,
                            label,
                        );
                    }
                }
                // Bottom action row.
                let bx = [24, 121, 276, 373, 470];
                let bw = [92, 150, 92, 92, 139];
                for (i, key) in KB_BOTTOM.iter().enumerate() {
                    let label = match key {
                        KbKey::Mode => g.ime.mode().label(),
                        KbKey::Space => "空格",
                        KbKey::Back => "退格",
                        KbKey::Random => "随机机名",
                        KbKey::Save => "保存",
                        KbKey::Char(_) => "",
                    };
                    self.kb_key(bx[i], 356, bw[i], 44, g.kb == KB_BOTTOM_START + i, label);
                }
                self.foot(if g.message.is_empty() {
                    "@a@选择 空格上屏 @l1@/@r1@选词 @l2@/@r2@翻页 @x@取消 @select@切语言 @y@随机 @start@保存 @b@返回"
                } else {
                    &g.message
                })
            }
            Page::Confirm => {
                self.band("确认机位", "模型制作工作台");
                self.rect(38, 170, 564, 125, INK);
                self.txt(
                    59,
                    194,
"删除这个设计？",
                    4,
                    PAPER,
                );
                self.txt(59, 251, "@a@ 确认   @b@ 返回", 1, BRASS)
            }
            Page::Brief => self.competition_setup(g),
            Page::Bracket => self.competition_bracket(g),
            Page::Finish => {
                use mech_designer::{flow::replay::Angle, sim::Outcome};
                let shot = g.finish.as_ref().unwrap();
                let b = g.battle.as_ref().unwrap();
                let subject = &b.bots[shot.hero];
                let replay = shot.replay_at(0.);
                let cup_result = g.tournament.as_ref().and_then(|cup| {
                    cup.results.iter().flatten().last().map(|result| (cup, result))
                });
                let (title, hue) = if replay.is_some() {
                    ("终结一击", 0xffcb90)
                } else if let Some((cup, result)) = cup_result {
                    (if result.tiebreak { "平局判定" } else if cup.champion().is_some() { "夺冠" } else { "晋级" }, 0xffcb90)
                } else if b.last_standing {
                    match b.outcome.unwrap() {
                        Outcome::Winner(id) => ("最后幸存", LAST_STANDING_COLORS[id]),
                        Outcome::Draw => ("无人幸存", 0xffcb90),
                    }
                } else {
                    match b.outcome.unwrap() {
                        Outcome::Draw => ("平局", 0xffcb90),
                        Outcome::Winner(0) if !g.watching() =>
                            ("我方胜利", 0x77e4ca),
                        Outcome::Winner(1) if !g.watching() =>
                            ("对方胜利", 0xffa389),
                        Outcome::Winner(0) => ("青队胜利", 0x77e4ca),
                        Outcome::Winner(_) => ("赤队胜利", 0xffa389),
                    }
                };
                self.rect(0, 0, 640, 41, DEEP);
                if let Some(moment) = replay {
                    let angle = match moment.angle {
                        Angle::Side => "01 / 02   侧面",
                        Angle::Close => "02 / 02   近景",
                    };
                    self.rect(18, 7, 135, 27, 0xffdfac);
                    self.centered(85, 10, "慢动作回放", 2, 0x172e32);
                    self.txt(497, 10, angle, 1, 0xffdfac);
                } else if shot.ticks == shot.duration() {
                    self.rect(191, 5, 258, 31, 0xffdfac);
                    self.centered(320, 9, if cup_result.is_some() { "按 @start@ 查看对阵" } else { "按 @start@ 查看结算" }, 3, 0x172e32);
                }
                self.rect(0, 422, 640, 58, DEEP);
                self.rect(19, 438, 3, 25, hue);
                self.txt(29, 433, title, 3, hue);
                if replay.is_none() && !(b.last_standing && b.outcome == Some(Outcome::Draw)) {
                    let name = cup_result.map_or(&subject.d.name, |(cup, res)| &cup.entrants[res.winner].name);
                    self.txt(144, 436, name, 2, 0xf6e7ca);
                }
                self.rect(0, 477, 640 * shot.ticks as i32 / shot.duration() as i32, 3, hue);
            }
            Page::Fight | Page::Pause | Page::TrainingComplete => {
                self.combat_hud(g);
                if g.page == Page::TrainingComplete {
                    self.rect(139, 136, 362, 200, INK);
                    self.rect(139, 136, 362, 4, BRASS);
                    self.centered(320, 160, "教学完成", 4, PAPER);
                    self.centered(320, 220, "已完成全部操作练习", 1, DIM);
                    self.centered(320, 280, "@a@ 返回对战准备    @y@ 重新教学", 1, PAPER);
                } else if g.page == Page::Pause && g.battle.as_ref().is_some_and(|b| b.drill) {
                    self.rect(139, 122, 362, 230, INK);
                    self.centered(320, 135, "暂停", 4, PAPER);
                    self.centered(320, 218, "@a@ 继续预览", 1, PAPER);
                    self.centered(320, 270, "@start@ 退出预览", 1, PAPER);
                } else if g.page == Page::Pause {
                    self.rect(139, 122, 362, 230, INK);
                    self.centered(320, 135, "暂停", 4, PAPER);
                    let options = if g.tutorial.is_some() {
                        ["继续教学", "返回对战准备", "保存并退出"]
                    } else if g.tournament.is_some() {
                        ["继续本场", "返回锦标赛对阵", "保存并退出"]
                    } else if g.watching() {
                        ["继续观战", "调整阵容", "保存并退出"]
                    } else {
                        ["继续对战", "返回工作台", "保存并退出"]
                    };
                    for (i, n) in options.iter().enumerate() {
                        self.line(158, 188 + i as i32 * 46, 324, n, g.row == i, 33)
                    }
                } else if let Some(tutorial) = &g.tutorial {
                    let lesson = tutorial.lesson;
                    let (title, prompt) = tutorial.prompt();
                    self.rect(83, 66, 474, 86, DEEP);
                    self.rect(83, 66, 4, 86, BRASS);
                    self.txt(
                        97,
                        73,
                        &format!("{:02}/{:02}  {}", lesson.number(), Lesson::ALL.len(), title),
                        2,
                        INK,
                    );
                    let prompt = if self.hints.keyboard_active && lesson == Lesson::Move {
                        "按 @up@/@down@/@left@/@right@ 移动机体。"
                    } else {
                        prompt
                    };
                    self.text_in_width(97, 103, prompt, 0, INK, Some(446));
                }
            }
            Page::Results => {
                let b = g.battle.as_ref().unwrap();
                if b.last_standing {
                    self.last_standing_results(g, b);
                    return;
                }
                let m = &b.bots[0];
                let end = b.outcome.unwrap();
                let grade = score(
                    end,
                    0,
                    m.contribution,
                    m.supports,
                    m.spent,
                    b.bots.len() == 4,
                );
                let spectator = g.watching();
                self.band(
                    if spectator { "观战结算" } else { "本场鉴定" },
                    "桌面竞技联赛",
                );
                self.rect(0, 56, 258, 388, INK);
                if spectator {
                    let mut jade_kills = 0;
                    let mut peach_kills = 0;
                    for u in &b.bots {
                        if u.team == 0 {
                            jade_kills += u.kills;
                        } else {
                            peach_kills += u.kills;
                        }
                    }
                    self.rect(14, 68, 229, 87, DEEP);
                    let verdict = match end {
                        Outcome::Winner(0) => "青方胜利",
                        Outcome::Winner(1) => "赤方胜利",
                        _ => "平局",
                    };
                    let verdict_col = match end {
                        Outcome::Winner(1) => 0xe4b47d,
                        _ => 0x8de3cd,
                    };
                    self.centered(129, 84, verdict, 4, verdict_col);
                    self.centered(129, 126, if b.bots.len() == 4 { "AI 2v2 观战结束" } else { "AI 1v1 观战结束" }, 0, INK);
                    for (i, (label, value)) in [
                        ("青方击坠", jade_kills.to_string()),
                        ("赤方击坠", peach_kills.to_string()),
                        ("剩余战力", format!("{} : {}", b.bank[0], b.bank[1])),
                    ]
                    .iter()
                    .enumerate()
                    {
                        let y = 170 + i as i32 * 40;
                        self.txt(18, y, label, 0, PAPER);
                        self.txt(136, y, value, 0, MINT);
                        self.rect(18, y + 24, 217, 2, RULE);
                    }
                    self.txt(16, 291, "观战模式不发放涂装奖励", 0, DIM);
                } else {
                    self.rect(14, 68, 229, 87, DEEP);
                    self.centered(53, 77, &grade.rank.to_string(), 5, 0xedc394);
                    self.txt(
                        89,
                        75,
                        match end {
                            Outcome::Winner(0) => "我方胜利",
                            Outcome::Draw => "平局",
                            _ => "我方落败",
                        },
                        3,
                        INK,
                    );
                    self.txt(90, 116, &format!("鉴定  {} 分", grade.total), 0, 0xc7d5c3);
                    for (i, (label, n, max)) in [
                        ("团队结果", grade.result, 35),
                        ("有效贡献", grade.impact, 45),
                        ("战损控制", grade.economy, 20),
                    ]
                    .iter()
                    .enumerate()
                    {
                        let y = 165 + i as i32 * 34;
                        self.txt(18, y, label, 0, PAPER);
                        self.txt(136, y, &format!("{} / {}", n, max), 0, MINT);
                        self.rect(18, y + 24, 217, 2, RULE);
                        self.rect(18, y + 24, 217 * (*n as i32) / (*max as i32), 2, BRASS);
                    }
                    self.txt(
                        16,
                        267,
                        &format!("击坠 {}  支援 {}", m.kills, m.supports),
                        0,
                        DIM,
                    );
                    self.txt(16, 291, &format!("战损 {}", m.spent), 0, DIM);
                }
                self.rect(265, 321, 364, 114, INK);
                if spectator {
                    self.txt(280, 335, "观战记录", 3, PAPER);
                    self.txt(
                        280,
                        380,
                        &format!("剩余战力   {} : {}", b.bank[0], b.bank[1]),
                        1,
                        DIM,
                    );
                    self.txt(280, 404, "双方全程由 AI 驾驶", 0, DIM);
                } else if let Some(id) = g.reward {
                    let l = &LIVERIES[id as usize];
                    self.swatch(id as usize, 273, 329, 98, 98);
                    self.txt(383, 329, "S 级奖励 · 已解锁", 0, BRASS);
                    self.txt(382, 358, &l.name, 4, PAPER);
                    self.txt(384, 405, &l.rarity, 0, MINT);
                } else {
                    self.txt(
                        280,
                        335,
                        if grade.rank == 'S' {
                            "全部涂装已收集"
                        } else {
                            "对战记录"
                        },
                        3,
                        PAPER,
                    );
                    self.txt(
                        280,
                        386,
                        &format!("双方剩余   {} : {}", b.bank[0], b.bank[1]),
                        1,
                        DIM,
                    );
                }
                self.result_menu(g.row);
            }
        }
    }
}
impl Drop for Ui {
    fn drop(&mut self) {
        unsafe {
            r::UnloadTexture(self.swatches);
            r::UnloadTexture(self.marks);
            r::UnloadTexture(self.instruments);
            r::UnloadTexture(self.posters);
        }
        for f in self.fonts.drain(..) {
            unsafe { r::UnloadFont(f) }
        }
        for (_, f) in self.extra.get_mut().drain(..).flatten() {
            unsafe {
                r::UnloadFont(f);
            }
        }
    }
}
