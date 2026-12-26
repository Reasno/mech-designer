use crate::parts::{Design, LIVERIES, Rng, valid_name};
use serde::{Deserialize, Serialize};
#[derive(Serialize, Deserialize, Clone)]
pub struct Entry {
    pub id: u32,
    pub design: Design,
}
#[derive(Serialize, Deserialize, Clone)]
pub struct Garage {
    schema: u8,
    next: u32,
    pub entries: Vec<Entry>,
    pub seen: Vec<u8>,
    #[serde(default)]
    pub unlocked: Vec<u8>,
}
impl Default for Garage {
    fn default() -> Self {
        Self {
            schema: 1,
            next: 1,
            entries: vec![],
            seen: vec![0; 972],
            unlocked: vec![],
        }
    }
}
impl Garage {
    pub fn parse(s: &str) -> Option<Self> {
        if s.len() > 65536 {
            return None;
        }
        let a: Self = serde_json::from_str(s).ok()?;
        let mut ids = std::collections::HashSet::new();
        let mut paints = std::collections::HashSet::new();
        (a.schema == 1
            && a.seen.len() == 972
            && a.unlocked.len() <= LIVERIES.len() - 1
            && a.unlocked
                .iter()
                .all(|i| (*i as usize) < LIVERIES.len() && *i != 0 && paints.insert(*i))
            && a.entries.len() <= 24
            && a.entries
                .iter()
                .all(|e| e.id > 0 && e.id < a.next && e.design.valid() && ids.insert(e.id)))
        .then_some(a)
    }
    pub fn owns(&self, livery: u8) -> bool {
        livery == 0 || self.unlocked.contains(&livery)
    }
    pub fn unlock(&mut self, livery: u8) {
        if livery != 0 && (livery as usize) < LIVERIES.len() && !self.unlocked.contains(&livery) {
            self.unlocked.push(livery);
        }
    }
    pub fn grant_random(&mut self, rng: &mut Rng) -> Option<u8> {
        let locked: Vec<u8> = (0..LIVERIES.len() as u8)
            .filter(|i| !self.owns(*i))
            .collect();
        if locked.is_empty() {
            return None;
        }
        let id = locked[(rng.next() as usize) % locked.len()];
        self.unlock(id);
        Some(id)
    }
    pub fn store(&mut self, d: Design, replace: Option<u32>) -> Result<u32, &'static str> {
        if !d.valid() || !valid_name(&d.name) {
            return Err("名称或配置无效");
        }
        if let Some(id) = replace {
            if let Some(e) = self.entries.iter_mut().find(|e| e.id == id) {
                e.design = d;
                return Ok(id);
            }
            return Err("机位不存在");
        }
        if self.entries.len() >= 24 {
            return Err("机库已满，请选择替换机位");
        }
        let id = self.next;
        self.next = self.next.checked_add(1).ok_or("机位编号已满")?;
        self.entries.push(Entry { id, design: d });
        Ok(id)
    }
    pub fn discover(&mut self, d: &Design) {
        let n = d.code();
        self.seen[n / 8] |= 1 << (n % 8)
    }
    pub fn catalog(&self) -> Vec<usize> {
        self.seen
            .iter()
            .enumerate()
            .flat_map(|(i, b)| {
                (0..8)
                    .filter(move |p| b & (1 << p) != 0)
                    .map(move |p| 8 * i + p)
            })
            .collect()
    }
}
