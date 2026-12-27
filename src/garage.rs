use crate::parts::{Design, LIVERIES, Rng, valid_name};
use serde::{Deserialize, Serialize};
pub const CAPACITY: usize = 24;
#[derive(Serialize, Deserialize, Clone, Default)]
pub struct CareerStats {
    #[serde(default)]
    pub kills: u32,
    #[serde(default)]
    pub deaths: u32,
    #[serde(default)]
    pub wins: u32,
    #[serde(default)]
    pub matches: u32,
}
impl CareerStats {
    pub fn win_rate(&self) -> Option<f32> {
        (self.matches > 0).then(|| self.wins as f32 / self.matches as f32)
    }
}
#[derive(Serialize, Deserialize, Clone)]
pub struct Entry {
    pub id: u32,
    pub design: Design,
    #[serde(default)]
    pub stats: CareerStats,
}
/// The workbench state restored on launch: the assembly on the bench, the
/// garage slot it edits (if any), menu focus and orientation.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct BenchState {
    pub designer: Design,
    #[serde(default)]
    pub edit: Option<u32>,
    #[serde(default)]
    pub row: usize,
    #[serde(default)]
    pub turn: f32,
}
#[derive(Serialize, Deserialize, Clone)]
pub struct Garage {
    schema: u8,
    next: u32,
    pub entries: Vec<Entry>,
    #[serde(default)]
    pub unlocked: Vec<u8>,
    #[serde(default)]
    pub bench: Option<BenchState>,
}
impl Default for Garage {
    fn default() -> Self {
        Self {
            schema: 1,
            next: 1,
            entries: vec![],
            unlocked: vec![],
            bench: None,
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
            && a.unlocked.len() <= LIVERIES.len() - 1
            && a.unlocked
                .iter()
                .all(|i| (*i as usize) < LIVERIES.len() && *i != 0 && paints.insert(*i))
            && a.entries.len() <= CAPACITY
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
        if self.entries.len() >= CAPACITY {
            return Err("机库已满，请先删除一个设计");
        }
        let id = self.next;
        self.next = self.next.checked_add(1).ok_or("机位编号已满")?;
        self.entries.push(Entry { id, design: d, stats: CareerStats::default() });
        Ok(id)
    }
    pub fn rename(&mut self, id: u32, name: &str) -> Result<(), &'static str> {
        if !valid_name(name) {
            return Err("名称无效");
        }
        let Some(e) = self.entries.iter_mut().find(|e| e.id == id) else {
            return Err("机位不存在");
        };
        e.design.name = name.into();
        Ok(())
    }
    /// Fold one finished match into the slots backing the given entrant
    /// indices. Returns true when at least one slot changed.
    pub fn record_match(
        &mut self,
        ids: &[Option<u32>],
        training: bool,
        drill: bool,
        winner_team: Option<usize>,
        rows: &[(u16, u16, usize)],
    ) -> bool {
        if training || drill || winner_team.is_none() {
            return false;
        }
        let mut changed = false;
        for (i, (kills, deaths, team)) in rows.iter().enumerate() {
            let Some(id) = ids.get(i).copied().flatten() else {
                continue;
            };
            let won = winner_team.is_some_and(|t| *team == t);
            if self.record(id, *kills as u32, *deaths as u32, won) {
                changed = true;
            }
        }
        changed
    }
    /// Fold one completed match into a slot's career record.
    pub fn record(&mut self, id: u32, kills: u32, deaths: u32, won: bool) -> bool {
        let Some(e) = self.entries.iter_mut().find(|e| e.id == id) else {
            return false;
        };
        e.stats.kills = e.stats.kills.saturating_add(kills);
        e.stats.deaths = e.stats.deaths.saturating_add(deaths);
        e.stats.matches = e.stats.matches.saturating_add(1);
        if won {
            e.stats.wins = e.stats.wins.saturating_add(1);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn old_save_without_stats_defaults_and_keeps_id() {
        let mut g = Garage::default();
        let id = g.store(Design::default(), None).unwrap();
        let mut v: serde_json::Value =
            serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
        v["entries"][0].as_object_mut().unwrap().remove("stats");
        let parsed = Garage::parse(&serde_json::to_string(&v).unwrap()).unwrap();
        assert_eq!(parsed.entries[0].id, id);
        assert_eq!(parsed.entries[0].stats.matches, 0);
        assert_eq!(parsed.entries[0].stats.win_rate(), None);
    }
    #[test]
    fn bench_state_roundtrips_and_older_saves_default_to_none() {
        let mut g = Garage::default();
        g.bench = Some(BenchState {
            designer: Design::default(),
            edit: Some(1),
            row: 6,
            turn: 1.25,
        });
        let parsed = Garage::parse(&serde_json::to_string(&g).unwrap()).unwrap();
        assert_eq!(parsed.bench.as_ref().unwrap().row, 6);
        assert_eq!(parsed.bench.as_ref().unwrap().edit, Some(1));
        let old = serde_json::json!({
            "schema": 1,
            "next": 1,
            "entries": [],
            "unlocked": []
        })
        .to_string();
        assert!(Garage::parse(&old).unwrap().bench.is_none());
    }
    #[test]
    fn record_match_aggregates_and_rename_validates() {
        let mut g = Garage::default();
        let id = g.store(Design::default(), None).unwrap();
        let rows = vec![(2u16, 1u16, 0usize), (0, 2, 1)];
        assert!(g.record_match(&[Some(id), None], false, false, Some(0), &rows));
        let s = &g.entries[0].stats;
        assert_eq!((s.kills, s.deaths, s.wins, s.matches), (2, 1, 1, 1));
        assert!((s.win_rate().unwrap() - 1.).abs() < f32::EPSILON);
        assert!(g.rename(id, "新座驾").is_ok());
        assert_eq!(g.entries[0].design.name, "新座驾");
        assert!(g.rename(id, " ").is_err());
        // Training and trials never record.
        assert!(!g.record_match(&[Some(id)], true, false, Some(0), &[(1, 0, 0)]));
        assert_eq!(g.entries[0].stats.matches, 1);
    }
}
