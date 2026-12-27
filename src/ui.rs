use crate::model::color;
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
    pub fn load(root: &Path) -> Self {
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
        let f = self.font_for(text, k);
        let s = CString::new(text).unwrap();
        unsafe {
            r::DrawTextEx(
                f,
                s.as_ptr(),
                r::Vector2 {
                    x: (self.ox + x as f32 * self.s).round(),
                    y: (self.oy + y as f32 * self.s).round(),
                },
                f.baseSize as f32,
                0.,
                color(c),
            )
        }
    }
    pub fn centered(&self, x: i32, y: i32, text: &str, k: usize, c: u32) {
        let f = self.font_for(text, k);
        let a = CString::new(text).unwrap();
        let size = unsafe { r::MeasureTextEx(f, a.as_ptr(), f.baseSize as f32, 0.) };
        self.txt(x - (size.x / self.s * 0.5) as i32, y, text, k, c)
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
        self.txt(14, 450, s, 0, INK)
    }
    fn line(&self, x: i32, y: i32, w: i32, label: &str, sel: bool) {
        if sel {
            self.rect(x, y, w, 33, MINT);
            self.rect(x, y, 4, 33, 0xc59562);
            self.rect(x+w-13,y+4,8,2,0x92beab);
            self.rect(x+w-7,y+4,2,7,0x92beab);
        } else {
            self.rect(x + 6, y + 32, w - 12, 1, RULE);
        }
        self.txt(
            x + 12,
            y + 4,
            label,
            if sel { 2 } else { 1 },
            if sel { INK } else { PAPER },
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
    pub fn draw(&self, g: &Game, now: f32, results_armed: bool) {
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
                        "已拥有 · A 装上"
                    } else {
                        "未解锁 · S 级奖励"
                    },
                    0,
                    MINT,
                );
                self.rect(248, 323, 378, 42, DEEP);
                self.txt(
                    258,
                    333,
                    if owned {
                        "装配预览"
                    } else {
                        "当前装配"
                    },
                    0,
                    0xc3d0bd,
                );
                self.txt(364, 330, &d.name, 2, INK);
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
                    "方向键 选色   L/R 转台   A 装上   B 返回"
                } else {
                    &g.message
                })
            }
            Page::Library | Page::Codex => {
                let book = g.page == Page::Codex;
                let total = if book {
                    g.code_list.len()
                } else {
                    g.garage.entries.len()
                };
                self.band(
                    if book {
                        "已发现装配"
                    } else {
                        "我的机库"
                    },
                    &format!("{} / {}", total, if book { 7776 } else { 24 }),
                );
                self.rect(0, 56, 254, 388, INK);
                if total == 0 {
                    self.txt(
                        12,
                        110,
                        if book {
                            "完成首次出战即可点亮"
                        } else {
                            "保存后在这里选择设计"
                        },
                        0,
                        DIM,
                    )
                }
                for i in (g.row / 8 * 8)..(g.row / 8 * 8 + 8).min(total) {
                    let n = if book {
                        format!("样机-{:04}", g.code_list[i])
                    } else {
                        g.garage.entries[i].design.name.clone()
                    };
                    self.line(8, 74 + (i % 8) as i32 * 44, 238, &n, i == g.row)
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
                    for (row, label) in [
                        format!("{} / {}", d.p(0).name, d.p(1).name),
                        format!("{} / {}", d.p(2).name, d.p(3).name),
                        d.p(4).name.clone(),
                    ]
                    .iter()
                    .enumerate()
                    {
                        self.txt(268, 341 + row as i32 * 30, label, 0, PAPER)
                    }
                }
                self.foot(if book {
                    "A 收藏并命名   L/R 转台   B 返回"
                } else if g.pending == 2 {
                    "机库已满   A 选择要替换的设计   B 返回"
                } else {
                    "A 载入   X 删除   Y 另存   B 返回"
                })
            }
            Page::Name => {
                self.band("命名设计", "设计铭牌");
                // Name field: committed text plus the live pinyin reading.
                self.rect(24, 62, 592, 46, HAZE);
                self.txt(36, 74, &g.typed, 1, PAPER);
                let mut tx = 36;
                if !g.typed.is_empty() {
                    let f = self.font_for(&g.typed, 1);
                    let c = CString::new(g.typed.as_str()).unwrap();
                    let w = unsafe {
                        r::MeasureTextEx(f, c.as_ptr(), self.fonts[1].baseSize as f32, 0.).x
                    };
                    tx += (w / self.s) as i32;
                }
                if g.ime.composing() {
                    self.txt(tx + 2, 74, g.ime.reading(), 1, BRASS);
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
                    self.txt(
                        x + 10,
                        123,
                        &cand.text,
                        1,
                        if focused { INK } else { PAPER },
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
                        KbKey::Random => "随机",
                        KbKey::Save => "保存",
                        KbKey::Char(_) => "",
                    };
                    self.kb_key(bx[i], 356, bw[i], 44, g.kb == KB_BOTTOM_START + i, label);
                }
                self.foot(
                    "A选择 空格上屏 L/R选词 L2/R2翻页 X取消 SELECT切语言 Y随机 START保存 B返回",
                )
            }
            Page::Confirm => {
                self.band("确认机位", "模型制作工作台");
                self.rect(38, 170, 564, 125, INK);
                self.txt(
                    59,
                    194,
                    if g.pending == 1 {
                        "删除此设计？"
                    } else {
                        "用当前配置替换此设计？"
                    },
                    4,
                    PAPER,
                );
                self.txt(59, 251, "A 确认   B 返回", 1, BRASS)
            }
            Page::Brief => {
                self.band("对战准备", "桌面竞技联赛");
                self.rect(0, 56, 640, 388, INK);
                let tutorial = g.mode == MatchMode::Tutorial;
                let practice = g.mode == MatchMode::Training;
                let spectator = g.mode == MatchMode::Spectate;
                let map = if tutorial { tutorial::MAP } else { g.map };
                self.blit(self.posters,[0.,map as f32*110.,704.,110.],[0.,56.,640.,86.],0xffffff);
                self.rect(13,99,198,35,DEEP);
                self.rect(13,99,4,35,0xd1a274);
                self.txt(22,103,&format!("0{}  {}",map+1,arena::NAMES[map]),2,INK);
                let slots = g.active_slots();
                self.line(
                    22,
                    147,
                    596,
                    match g.mode {
                        MatchMode::Tutorial => "赛制       教学模式",
                        MatchMode::Training => "赛制       训练模式",
                        MatchMode::Duel => "赛制       1v1  单机对决",
                        MatchMode::Duo => "赛制       2v2  双机协作",
                        MatchMode::Spectate => "赛制       旁观模式  AI 2v2",
                    },
                    g.row == 0,
                );
                if tutorial {
                    self.line(22, 182, 596, "开始教学", g.row == 1);
                    self.txt(25, 239, &format!("驾驶{}，跟着提示逐项练习。", DB.presets[0].name), 2, PAPER);
                    self.txt(25, 274, "两台靶机保持静止，无限时。", 1, DIM);
                    self.foot("左右 切换赛制   START 开始教学   B 返回");
                    return;
                }
                self.line(
                    22,
                    182,
                    596,
                    &format!("场地       {}", arena::NAMES[g.map]),
                    g.row == 1,
                );
                for (n, &i) in slots.iter().enumerate() {
                    let who = if spectator {
                        ["青方甲", "青方乙", "赤方甲", "赤方乙"][i]
                    } else {
                        ["亲驾", "僚机", "对手一", "对手二"][i]
                    };
                    let d = &g.lineup[i];
                    self.line(
                        22,
                        218 + n as i32 * 35,
                        596,
                        &format!(
                            "{}   {}   {}    {}",
                            who,
                            g.source_name(i),
                            d.name,
                            d.cost()
                        ),
                        g.row == n + 2,
                    )
                }
                self.line(
                    22,
                    362,
                    596,
                    if practice {
                        "开始训练"
                    } else if spectator {
                        "开始观战"
                    } else {
                        "出击"
                    },
                    g.row == 2 + slots.len(),
                );
                if practice {
                    self.txt(25, 398, "两台对手静止不动，不会还手或被击坠，无限时。", 1, BRASS);
                    self.foot("左右 切换   Y 抽取机体   START 开始训练   B 返回")
                } else if spectator {
                    self.txt(25, 398, "四台机体由 AI 驾驶；L1 / R1 切换机体，右摇杆转动镜头。", 1, BRASS);
                    self.foot("左右 切换   Y 抽取机体   START 开始观战   B 返回")
                } else {
                    self.txt(25, 398, "队伍战力 6,000   限时 180 秒", 1, BRASS);
                    self.foot("左右 切换   Y 抽取机体   START 出击   B 返回")
                }
            }
            Page::Finish => {
                use mech_designer::{flow::{FINISH_TICKS, IMPACT_SHOT_TICKS}, sim::Outcome};
                let shot = g.finish.as_ref().unwrap();
                let b = g.battle.as_ref().unwrap();
                let subject = &b.bots[shot.hero];
                let impact = shot.impact.is_some() && shot.ticks < IMPACT_SHOT_TICKS;
                let (title, hue) = if impact {
                    ("终结一击", 0xffcb90)
                } else {
                    match b.outcome.unwrap() {
                        Outcome::Draw => ("平局", 0xffcb90),
                        Outcome::Winner(0) if g.mode != mech_designer::flow::MatchMode::Spectate =>
                            ("我方胜利", 0x77e4ca),
                        Outcome::Winner(1) if g.mode != mech_designer::flow::MatchMode::Spectate =>
                            ("对方胜利", 0xffa389),
                        Outcome::Winner(0) => ("青队胜利", 0x77e4ca),
                        Outcome::Winner(_) => ("赤队胜利", 0xffa389),
                    }
                };
                self.rect(0, 0, 640, 41, DEEP);
                self.rect(0, 422, 640, 58, DEEP);
                self.rect(19, 438, 3, 25, hue);
                self.txt(29, 433, title, 3, hue);
                if !impact {
                    self.txt(144, 436, &subject.d.name, 2, 0xf6e7ca);
                }
                self.rect(0, 477, 640 * shot.ticks as i32 / FINISH_TICKS as i32, 3, hue);
            }
            Page::Fight | Page::Pause | Page::TrainingComplete => {
                self.combat_hud(g);
                if g.page == Page::TrainingComplete {
                    self.rect(139, 136, 362, 200, INK);
                    self.rect(139, 136, 362, 4, BRASS);
                    self.centered(320, 160, "教学完成", 4, PAPER);
                    self.centered(320, 220, "已完成全部操作练习", 1, DIM);
                    self.centered(320, 280, "A 返回对战准备    Y 重新教学", 1, PAPER);
                } else if g.page == Page::Pause {
                    self.rect(139, 122, 362, 230, INK);
                    self.centered(320, 135, "暂停", 4, PAPER);
                    let options = if g.tutorial.is_some() {
                        ["继续教学", "返回对战准备", "保存并退出"]
                    } else if g.mode == MatchMode::Spectate {
                        ["继续观战", "调整阵容", "保存并退出"]
                    } else {
                        ["继续对战", "返回工作台", "保存并退出"]
                    };
                    for (i, n) in options.iter().enumerate() {
                        self.line(158, 188 + i as i32 * 46, 324, n, g.row == i)
                    }
                } else if let Some(tutorial) = &g.tutorial {
                    let lesson = tutorial.lesson;
                    let (title, prompt) = lesson.prompt();
                    self.rect(83, 66, 474, 86, DEEP);
                    self.rect(83, 66, 4, 86, BRASS);
                    self.txt(
                        97,
                        73,
                        &format!("{:02}/{:02}  {}", lesson.number(), Lesson::ALL.len(), title),
                        2,
                        INK,
                    );
                    self.txt(97, 103, prompt, 0, INK);
                    self.txt(97, 126, &format!("键盘  {}", lesson.keyboard()), 0, 0xc5d6c7);
                }
            }
            Page::Results | Page::ConfirmRematch => {
                let confirming = g.page == Page::ConfirmRematch;
                let b = g.battle.as_ref().unwrap();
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
                let spectator = g.mode == MatchMode::Spectate;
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
                    self.txt(88, 126, "AI 2v2 观战结束", 0, 0xc7d5c3);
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
                    self.txt(280, 404, "四台机体全程由 AI 驾驶", 0, DIM);
                } else if let Some(id) = g.reward {
                    let l = &LIVERIES[id as usize];
                    self.swatch(id as usize, 273, 329, 98, 98);
                    self.txt(383, 329, "S 级奖励 · 已收藏", 0, BRASS);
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
                let (start, step) = (323, 38);
                let slots = g.active_slots();
                let names = ["同阵容再战", "调整阵容", "返回工作台"];
                let choice = if confirming { Some(0) } else { g.result_choice() };
                let base = choice.unwrap_or(0) / 3 * 3;
                for i in base..(base + 3).min(g.result_count()) {
                    let n = if i < 3 {
                        names[i].into()
                    } else {
                        format!("收藏：{}", g.lineup[slots[i - 3]].name)
                    };
                    self.line(10, start + ((i - base) * step) as i32, 237, &n, choice == Some(i))
                }
                if confirming {
                    self.rect(123, 126, 394, 225, DEEP);
                    self.rect(126, 129, 388, 219, INK);
                    self.rect(126, 129, 388, 4, BRASS);
                    self.centered(320, 147, "确认再战？", 4, PAPER);
                    self.centered(320, 196, "沿用本场阵容和场地", 1, DIM);
                    self.line(148, 239, 344, "返回结算", g.row == 0);
                    self.line(148, 286, 344, "开始下一局", g.row == 1);
                    self.foot("上下 选择   START 确认   B 取消")
                } else if !results_armed {
                    self.foot("松开按键后继续")
                } else if g.mode == mech_designer::flow::MatchMode::Spectate {
                    self.foot("上下 选择   START 结束结算")
                } else {
                    self.foot("上下 选择   A 收藏   START 结束结算")
                }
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
