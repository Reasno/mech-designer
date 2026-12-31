use serde::{Deserialize, Serialize};
use std::sync::LazyLock;
#[derive(Deserialize, Debug)]
pub struct Part {
    pub id: String,
    pub name: String,
    pub cost: i32,
    #[serde(flatten)]
    pub data: serde_json::Map<String, serde_json::Value>,
}
impl Part {
    pub fn n(&self, k: &str) -> f32 {
        self.data[k].as_f64().expect("numeric catalog field") as f32
    }
    pub fn txt(&self, k: &str) -> &str {
        self.data[k].as_str().unwrap()
    }
}
#[derive(Deserialize)]
pub struct Catalog {
    pub slots: Vec<Vec<Part>>,
}
pub static DB: LazyLock<Catalog> =
    LazyLock::new(|| serde_json::from_str(include_str!("../assets/data/parts.json")).unwrap());
#[derive(Deserialize)]
pub struct Livery {
    pub id: String,
    pub name: String,
    pub rarity: String,
    pub pattern: String,
    pub colors: [String; 4],
}
pub static LIVERIES: LazyLock<Vec<Livery>> = LazyLock::new(|| {
    serde_json::from_str::<serde_json::Value>(include_str!("../assets/data/liveries.json")).unwrap()
        ["liveries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| serde_json::from_value(v.clone()).unwrap())
        .collect()
});
pub const SLOTS: [&str; 5] = ["主干", "底盘", "动力", "武装", "大招"];
pub const HOOK_WEAPON: u8 = 6;
const ORIGINAL_DESIGN_COUNT: usize = 6usize.pow(5);
pub const DESIGN_COUNT: usize = ORIGINAL_DESIGN_COUNT + 6usize.pow(4);
/// 觉醒类型由主干（装甲舱）定位决定：轻型机动、中型射击、重型霸体。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BurstKind {
    Mobility,
    Shooting,
    Raging,
}
impl BurstKind {
    pub fn name(self) -> &'static str {
        match self {
            BurstKind::Mobility => "机动",
            BurstKind::Shooting => "射击",
            BurstKind::Raging => "霸体",
        }
    }
}
#[derive(Deserialize, Serialize, Clone, Debug, PartialEq, Eq)]
pub struct Design {
    pub name: String,
    pub parts: [u8; 5],
    #[serde(default)]
    pub livery: u8,
}
impl Default for Design {
    fn default() -> Self {
        Self {
            name: "自组机体".into(),
            parts: [0, 3, 1, 2, 1],
            livery: 0,
        }
    }
}
impl Design {
    pub fn control_duration_scale(&self) -> f32 {
        let weight = match self.burst_kind() {
            BurstKind::Mobility => 0.65,
            BurstKind::Shooting => 1.,
            BurstKind::Raging => 1.55,
        };
        weight * [1., 0.85, 0.78, 0.92, 0.72, 1.12][self.parts[2] as usize]
    }
    pub fn hook_pull_limit(&self) -> f32 {
        let limit = match self.burst_kind() {
            BurstKind::Mobility => 6.8,
            BurstKind::Shooting => 5.2,
            BurstKind::Raging => 2.6,
        };
        limit * [1., 1., 0.84, 0.78, 0.72, 0.94][self.parts[2] as usize]
    }
    pub fn shield_capacity_scale(&self) -> f32 {
        match self.burst_kind() {
            BurstKind::Mobility => 0.80,
            BurstKind::Shooting => 1.,
            BurstKind::Raging => 1.50,
        }
    }
    pub(crate) fn target() -> Self {
        Self {
            name: "训练靶机".into(),
            parts: [2, 2, 2, 3, 2],
            livery: 0,
        }
    }
    pub fn burst_kind(&self) -> BurstKind {
        match self.parts[0] {
            0 | 1 => BurstKind::Mobility,
            2 | 3 => BurstKind::Shooting,
            _ => BurstKind::Raging,
        }
    }
    /// The last mesh is the trim belonging to the core. The equipped technique
    /// is part of the blueprint/save code but has no geometry of its own.
    pub fn visual_parts(&self) -> [u8; 5] {
        let mut p = self.parts;
        p[4] = [1, 0, 2, 3, 5, 4][p[0] as usize];
        p
    }
    pub fn code(&self) -> usize {
        let [core, base, drive, weapon, skill] = self.parts.map(usize::from);
        let chassis = (core * 6 + base) * 6 + drive;
        if weapon == usize::from(HOOK_WEAPON) {
            ORIGINAL_DESIGN_COUNT + chassis * 6 + skill
        } else {
            (chassis * 6 + weapon) * 6 + skill
        }
    }
    pub fn from_code(n: usize) -> Self {
        let code = n % DESIGN_COUNT;
        let (chassis, weapon, skill) = if code < ORIGINAL_DESIGN_COUNT {
            (code / 36, (code / 6 % 6) as u8, code % 6)
        } else {
            let hook = code - ORIGINAL_DESIGN_COUNT;
            (hook / 6, HOOK_WEAPON, hook % 6)
        };
        Self {
            name: format!("机体-{code:04}"),
            parts: [(chassis / 36) as u8, (chassis / 6 % 6) as u8, (chassis % 6) as u8, weapon, skill as u8],
            livery: 0,
        }
    }
    pub fn p(&self, s: usize) -> &'static Part {
        &DB.slots[s][self.parts[s] as usize]
    }
    pub fn cost(&self) -> i32 {
        (0..5).map(|s| self.p(s).cost).sum()
    }
    pub fn valid(&self) -> bool {
        self.parts.iter().zip(&DB.slots).all(|(&i, slot)| usize::from(i) < slot.len())
            && (self.livery as usize) < LIVERIES.len()
            && valid_name(&self.name)
    }
}
pub fn valid_name(s: &str) -> bool {
    !s.trim().is_empty() && s.chars().count() <= 12 && s.chars().all(|c| !c.is_control())
}
pub fn hex_color(s: &str) -> u32 {
    let h = s.trim_start_matches('#');
    u32::from_str_radix(h, 16).unwrap_or(0xffffff)
}
pub struct Rng(pub u64);
impl Rng {
    pub fn next(&mut self) -> u32 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 32) as u32
    }
    pub fn random(&mut self) -> Design {
        let count = DESIGN_COUNT as u32;
        let cap = u32::MAX - u32::MAX % count;
        loop {
            let n = self.next();
            if n < cap {
                return Design::from_code((n % count) as usize);
            }
        }
    }
}
