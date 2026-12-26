use std::{collections::BTreeMap, sync::LazyLock};
static CLIPS: LazyLock<BTreeMap<String, Vec<[f32; 6]>>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../assets/data/motion.json")).unwrap());
pub fn sample(name: &str, phase: f32) -> [f32; 5] {
    let clip = &CLIPS[name];
    let t = phase.clamp(0., 1.);
    let i = clip.partition_point(|p| p[0] < t).clamp(1, clip.len() - 1);
    let a = clip[i - 1];
    let b = clip[i];
    let u = (t - a[0]) / (b[0] - a[0]);
    std::array::from_fn(|k| a[k + 1] + (b[k + 1] - a[k + 1]) * u)
}
