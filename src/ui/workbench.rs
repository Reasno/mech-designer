use super::*;
use mech_designer::parts::Design;

const STEEL: u32 = 0x122a30;
const ABYSS: u32 = 0x0c1d23;
const PORCELAIN: u32 = 0xf5eadd;
const COPPER: u32 = 0xffbd7e;
const SILVER: u32 = 0xb3c9c8;
const SEAM: u32 = 0x537477;

impl Ui {
    fn bench_point(&self, x: f32, y: f32) -> r::Vector2 {
        r::Vector2 {
            x: self.ox + x * self.s,
            y: self.oy + y * self.s,
        }
    }

    fn bench_line(&self, a: (f32, f32), b: (f32, f32), width: f32, tint: u32) {
        unsafe {
            r::DrawLineEx(
                self.bench_point(a.0, a.1),
                self.bench_point(b.0, b.1),
                (width * self.s).max(1.),
                color(tint),
            )
        }
    }

    fn bench_wash(&self, y: i32, h: i32, top: u8, bottom: u8) {
        let pos = self.bench_point(0., y as f32);
        let mut a = color(ABYSS);
        let mut b = a;
        a.a = top;
        b.a = bottom;
        unsafe {
            r::DrawRectangleGradientV(
                pos.x.round() as i32,
                pos.y.round() as i32,
                (640. * self.s).ceil() as i32,
                (h as f32 * self.s).ceil() as i32,
                a,
                b,
            )
        }
    }

    fn bench_shelf(&self, x: i32, y: i32, w: i32, h: i32) {
        let p = self.bench_point(x as f32, y as f32);
        let mut fill = color(STEEL);
        fill.a = 224;
        unsafe {
            r::DrawRectangleRec(
                r::Rectangle {
                    x: p.x,
                    y: p.y,
                    width: w as f32 * self.s,
                    height: h as f32 * self.s,
                },
                fill,
            )
        }
        self.rect(x, y, w, 1, SEAM);
        self.rect(x, y + h - 1, w, 1, SEAM);
    }

    fn bench_focus(&self, x: i32, y: i32, w: i32, h: i32, progress: f32) {
        let x = x as f32;
        let y = y as f32;
        let w = w as f32;
        let h = h as f32;
        let a = self.bench_point(x, y);
        let b = self.bench_point(x + w - 10., y);
        let c = self.bench_point(x + w, y + 10.);
        let d = self.bench_point(x + w, y + h);
        let e = self.bench_point(x, y + h);
        unsafe {
            let bg = color(0x315254);
            r::DrawTriangle(a, e, d, bg);
            r::DrawTriangle(a, d, c, bg);
            r::DrawTriangle(a, c, b, bg);
        }
        self.rect(x as i32, y as i32, 3, h as i32, COPPER);
        self.bench_line(
            (x, y),
            (x + (w - 11.) * (0.35 + 0.65 * progress), y),
            1.,
            COPPER,
        );
        self.bench_line((x + w - 10., y), (x + w, y + 10.), 1., SEAM);
        self.bench_line((x + w - 6., y + h), (x + w, y + h), 1., COPPER);
    }

    fn bench_frame(&self) {
        self.bench_wash(0, 128, 232, 0);
        self.bench_wash(326, 122, 0, 245);
        self.rect(0, 0, 640, 2, SEAM);
        for (x, dx) in [(186, 1), (454, -1)] {
            self.rect(x + if dx < 0 { -17 } else { 0 }, 77, 18, 1, SEAM);
            self.rect(x, 77, 1, 19, SEAM);
            self.rect(x + if dx < 0 { -17 } else { 0 }, 355, 18, 1, SEAM);
            self.rect(x, 337, 1, 19, SEAM);
        }
    }

    pub(super) fn text_width(&self, text: &str, k: usize) -> i32 {
        let f = self.font_for(text, k);
        let chars = CString::new(text).unwrap();
        let w = unsafe { r::MeasureTextEx(f, chars.as_ptr(), f.baseSize as f32, 0.).x };
        (w / self.s).ceil() as i32
    }

    /// Lay the control groups out by measured width so long keyboard labels
    /// (e.g. "Space", "Bksp") never collide with the next group.
    fn bench_controls(&self, keys: &[(&str, &str)]) {
        self.rect(0, 445, 640, 35, ABYSS);
        self.rect(0, 445, 640, 1, SEAM);
        let groups: Vec<(String, String)> = keys
            .iter()
            .map(|(key, label)| (self.hints.render(key).into_owned(), (*label).to_string()))
            .collect();
        let widths: Vec<i32> = groups
            .iter()
            .map(|(key, label)| self.text_width(key, 2) + 8 + self.text_width(label, 0))
            .collect();
        let left = 14;
        let right = 626;
        let n = groups.len();
        let total: i32 = widths.iter().sum();
        let gap = if n > 1 {
            ((right - left - total) / (n as i32 - 1)).max(14)
        } else {
            0
        };
        let mut x = left;
        for ((key, label), width) in groups.iter().zip(widths.iter()) {
            self.txt(x, 451, key, 2, COPPER);
            self.txt(x + self.text_width(key, 2) + 8, 452, label, 0, PORCELAIN);
            x += *width + gap;
        }
    }

    fn part_icon(&self, slot: usize, x: i32, y: i32, tint: u32) {
        let shape: &[(i8, i8)] = match slot {
            0 => &[
                (2, 4),
                (7, 1),
                (13, 1),
                (18, 4),
                (16, 13),
                (10, 18),
                (4, 13),
                (2, 4),
                (10, 7),
                (18, 4),
            ],
            1 => &[
                (6, 2),
                (14, 2),
                (14, 8),
                (11, 12),
                (16, 16),
                (16, 18),
                (5, 18),
                (5, 16),
                (8, 11),
                (6, 7),
                (6, 2),
            ],
            2 => &[
                (11, 1),
                (3, 11),
                (9, 11),
                (7, 19),
                (17, 8),
                (11, 8),
                (13, 1),
                (11, 1),
            ],
            3 => &[
                (1, 6),
                (12, 6),
                (15, 3),
                (19, 3),
                (19, 9),
                (13, 9),
                (9, 13),
                (8, 17),
                (4, 17),
                (5, 11),
                (1, 11),
                (1, 6),
            ],
            4 => &[
                (10, 1),
                (13, 7),
                (19, 10),
                (13, 13),
                (10, 19),
                (7, 13),
                (1, 10),
                (7, 7),
                (10, 1),
            ],
            _ => &[
                (10, 2),
                (17, 10),
                (17, 15),
                (14, 18),
                (6, 18),
                (3, 15),
                (3, 10),
                (10, 2),
            ],
        };
        let p = |(a, b): (i8, i8)| ((x + a as i32) as f32, (y + b as i32) as f32);
        for span in shape.windows(2) {
            self.bench_line(p(span[0]), p(span[1]), 1.4, tint);
        }
    }

    pub(super) fn draw_workbench(&self, g: &Game, d: &Design, now: f32) {
        let item = if g.page == Page::Desk {
            g.row
        } else {
            g.candidate
        };
        let (page, last_item, since) = self.bench_selection.get();
        let since = if page == g.page && item == last_item {
            since
        } else {
            now
        };
        self.bench_selection.set((g.page, item, since));
        let phase = ((now - since) / 0.14).clamp(0., 1.);
        let focus = 1. - (1. - phase).powi(3);
        self.bench_frame();
        if g.page == Page::Desk {
            self.bench_desk(g, d, focus);
        } else {
            self.bench_parts(g, d, focus);
        }
    }

    fn bench_desk(&self, g: &Game, d: &Design, focus: f32) {
        self.rect(18, 16, 3, 34, COPPER);
        self.txt(29, 11, "机甲设计师", 4, PORCELAIN);
        self.txt(529, 20, "装配工位", 2, SILVER);
        self.rect(18, 59, 604, 1, SEAM);
        self.txt(20, 73, "装备", 2, PORCELAIN);
        self.txt(478, 73, "工位操作", 2, PORCELAIN);
        self.bench_shelf(17, 101, 153, 253);
        self.bench_shelf(472, 101, 151, 174);
        for slot in 0..6 {
            let y = 102 + slot as i32 * 42;
            let selected = g.row == slot;
            if selected {
                self.bench_focus(17, y, 153, 41, focus);
            } else if slot != 0 {
                self.rect(24, y, 137, 1, SEAM);
            }
            self.part_icon(slot, 25, y + 11, if selected { COPPER } else { SILVER });
            let (label, name) = if slot < 5 {
                (SLOTS[slot], d.p(slot).name.as_str())
            } else {
                ("涂装", LIVERIES[d.livery as usize].name.as_str())
            };
            self.txt(52, y, label, 0, if selected { COPPER } else { SILVER });
            self.txt(52, y + 18, name, 2, PORCELAIN);
        }
        for (i, name) in ["保存", "另存为", "我的机库", "开始对战"]
            .iter()
            .enumerate()
        {
            let y = 103 + i as i32 * 43;
            let selected = g.row == i + 6;
            if selected {
                self.bench_focus(472, y, 151, 40, focus);
            } else if i != 0 {
                self.rect(479, y, 136, 1, SEAM);
            }
            let tint = if selected { COPPER } else { SILVER };
            self.bench_line((481., y as f32 + 15.), (486., y as f32 + 20.), 1.5, tint);
            self.bench_line((486., y as f32 + 20.), (481., y as f32 + 25.), 1.5, tint);
            self.txt(494, y + 8, name, 2, PORCELAIN);
        }
        self.rect(279, 366, 82, 2, COPPER);
        self.centered(320, 374, &d.name, 3, PORCELAIN);
        let stats = format!("COST {}     耐久 {}", d.cost(), d.p(0).n("hp"));
        self.centered(
            320,
            405,
            if g.message.is_empty() {
                &stats
            } else {
                &g.message
            },
            1,
            COPPER,
        );
        self.bench_controls(&[
            ("方向", "选择"),
            ("@a@", "打开"),
            ("@y@", "随机"),
            ("@l1@/@r1@", "转台"),
            ("@start@", "试战"),
        ]);
    }

    fn bench_parts(&self, g: &Game, d: &Design, focus: f32) {
        let p = d.p(g.slot);
        self.rect(18, 16, 3, 34, COPPER);
        self.txt(29, 11, SLOTS[g.slot], 4, PORCELAIN);
        self.txt(
            430,
            20,
            &format!("部件   {:02} / {:02}", g.candidate + 1, DB.slots[g.slot].len()),
            2,
            SILVER,
        );
        self.rect(18, 59, 604, 1, SEAM);

        let stats = match g.slot {
            0 => vec![
                ("耐久", p.n("hp").to_string()),
                ("装甲", format!("{}%", p.n("armor"))),
                ("转向", format!("{}°/秒", p.n("turn"))),
                ("护盾容量", format!("{:.0}%", d.shield_capacity_scale() * 100.)),
            ],
            1 => vec![
                ("地速", format!("{:.1}", p.n("speed"))),
                ("侧步", format!("{:.2}H", p.n("step"))),
                ("落地", format!("{:.2}s", p.n("landing"))),
            ],
            2 => vec![
                ("喷射槽", p.n("tank").to_string()),
                ("回充", format!("{}/秒", p.n("charge"))),
                ("升空", format!("{:.1}s", p.n("tank") / p.n("rise_cost"))),
                ("冲刺", format!("{:.1}H/s", p.n("dash"))),
            ],
            3 => {
                let mut stats = vec![
                    ("主射威力", p.n("damage").to_string()),
                    ("副射威力", p.n("sub_damage").to_string()),
                    ("主射程", format!("{}H", p.n("range"))),
                ];
                if d.parts[3] == mech_designer::parts::HOOK_WEAPON {
                    stats.push(("钩索射程", format!("{}H", p.n("hook_range"))));
                }
                stats
            }
            _ => vec![
                ("起手", format!("{:.2}s", p.n("windup"))),
                ("冷却", format!("{:.1}s", p.n("cooldown"))),
            ],
        };
        self.bench_shelf(17, 101, 153, 57 + stats.len() as i32 * 36);
        self.txt(27, 109, &p.name, 3, PORCELAIN);
        self.rect(27, 143, 132, 1, SEAM);
        for (i, (key, value)) in stats.iter().enumerate() {
            let y = 155 + i as i32 * 36;
            self.txt(27, y, key, 0, SILVER);
            self.centered(129, y, value, 2, PORCELAIN);
            self.rect(27, y + 28, 132, 1, SEAM);
        }

        self.bench_shelf(472, 101, 151, 215);
        self.txt(484, 110, "整机 COST", 0, SILVER);
        self.txt(483, 133, &d.cost().to_string(), 4, PORCELAIN);
        let delta = d.cost() - g.designer.cost();
        if g.candidate == g.designer.parts[g.slot] as usize {
            self.txt(484, 170, "已装配", 2, SILVER);
        } else {
            self.txt(484, 170, &format!("{delta:+}"), 2, COPPER);
        }
        self.rect(484, 200, 126, 1, SEAM);
        if g.slot < 3 {
            let (title, first, second) = [
                [("侧面测距","绕侧保持视线","提前瞄准敌机"),("穿侧急停","绕过敌机换侧","松杆急停转身"),("交替走射","交替主射副射","另一侧提前回位"),("高肩撞击","冲刺右肩擦敌","自动横向撞开"),("盾压反推","@l1@ 正面挡重击","近身自动顶开"),("配重驻守","原地站稳抗击退","起步先提配重")],
                [("滑刃","侧步后继续滑行","提前留出空位"),("滚轮","同向滚动加速","急转损失速度"),("踏停","松杆立刻停步","适合掩体边缘"),("弹跃","着地瞬间再按 @b@","可接一次高跳"),("履带","停稳快速转向","反向须先刹停"),("浮行","离台缓慢滑落","按住 @l1@ 快降")],
                [("短推","双击 @b@ 短冲","迅速恢复操作"),("快充","落地停步松开 @b@","静止回充更快"),("折向","冲刺中横推摇杆","可折向一次"),("悬停","升空后松开 @b@","耗能短暂停高"),("双脉","冲刺后再按 @b@","接出第二拍"),("巡航","双击并按住 @b@","持续耗能加速")],
            ][g.slot][g.candidate];
            self.txt(484, 208, title, 2, COPPER);
            self.txt(484, 244, first, 0, PORCELAIN);
            self.txt(484, 273, second, 0, PORCELAIN);
        } else if g.slot == 3 {
            for (i, (key, action, cd)) in [("@a@", "main", "cooldown"), ("@r1@", "alt", "sub_cd")]
                .iter()
                .enumerate()
            {
                // Two weapon blocks plus the effect hint must fit inside the
                // right shelf (101..316), so the block pitch is 46 rather than 52.
                let y = 204 + i as i32 * 46;
                // Fit inside the shelf width: the keyboard label ("Space") is
                // wider than the pad glyph and must not push the move name out.
                self.text_in_width(
                    484,
                    y,
                    &format!("{key}  {}", p.txt(action)),
                    2,
                    PORCELAIN,
                    Some(127),
                );
                self.txt(484, y + 22, &format!("冷却 {:.2}s", p.n(cd)), 0, SILVER);
            }
            let shield = format!("附近友机盾 {:.0}", 64. * d.shield_capacity_scale());
            let hint = ["按机体重量定身","附近友机 +25%","敌速降至 38%","下次命中 +40%",&shield,"两波共 140","轻型敌机拉得更远"][g.candidate];
            self.text_in_width(484, 294, hint, 0, SILVER, Some(127));
        } else if g.slot == 4 {
            self.centered(320, 80, "大招预览", 0, SILVER);
            self.rect(186, 110, 268, 1, SEAM);
            self.rect(186, 350, 268, 1, SEAM);
            self.mark(g.candidate, 485, 208, 34, COPPER);
            self.txt(523, 215, "@r2@", 2, PORCELAIN);
            let effect = p.txt("effect");
            let (first, second) = effect.split_once('，').unwrap_or_else(|| {
                effect
                    .char_indices()
                    .nth(5)
                    .map_or((effect, ""), |(i, _)| effect.split_at(i))
            });
            self.text_in_width(484, 252, first, 0, PORCELAIN, Some(127));
            if !second.is_empty() {
                self.text_in_width(484, 277, second, 0, SILVER, Some(127));
            }
        }
        self.bench_shelf(17, 372, 606, 62);
        let candidates = &DB.slots[g.slot];
        let width = 606 / candidates.len() as i32;
        for (i, part) in candidates.iter().enumerate() {
            let x = 18 + width * i as i32;
            let selected = i == g.candidate;
            if selected {
                self.bench_focus(x, 373, width - 2, 59, focus);
            } else if i > 0 {
                self.rect(x, 383, 1, 39, SEAM);
            }
            self.txt(
                x + 9,
                378,
                &format!("{:02}", i + 1),
                0,
                if selected { COPPER } else { SILVER },
            );
            if i == g.designer.parts[g.slot] as usize {
                self.rect(x + width - 18, 384, 7, 7, COPPER);
            }
            self.centered(x + width / 2, 403, &part.name, if candidates.len() > 6 { 1 } else { 2 }, PORCELAIN);
        }
        let action = match g.slot {
            3 => "试射",
            4 => "试招",
            _ => "试驾",
        };
        let mut keys = vec![
            ("方向", "选件"),
            ("@a@", "装配"),
        ];
        if !action.is_empty() {
            keys.push(("@y@", action));
        }
        keys.push(if g.slot == 4 {
            ("@r2@", "重播")
        } else {
            ("@l1@/@r1@", "转台")
        });
        keys.push(("@b@", "取消"));
        self.bench_controls(&keys);
    }
}
