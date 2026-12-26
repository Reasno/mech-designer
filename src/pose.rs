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

pub fn technique(cast: &mech_designer::sim::Cast, tick: u32, alpha: f32) -> [f32; 5] {
    let age = cast.age(tick) as f32 + alpha;
    let warm = (age / cast.delay as f32).clamp(0., 1.);
    let settle = (1. - (age - cast.final_age() as f32).max(0.) / 9.).clamp(0., 1.);
    let mut pose = sample("guard", warm).map(|x| x * settle);
    for (i, at) in mech_designer::sim::Cast::offsets(cast.kind).iter().enumerate() {
        let offset = age - (cast.delay + at) as f32;
        let weight = if offset < 0. {
            0.
        } else {
            (1. - offset / 8.).max(0.)
        };
        let key = match (cast.kind, i) {
            (0, 0) => [-0.10, -0.03, 0.15, 0.12, -0.35],
            (0, _) => [0.32, 0.04, 0.30, -0.22, -0.65],
            (1, 0) => [-0.09, 0.025, 0.32, -0.20, 0.14],
            (1, 1) => [0.12, 0.035, -0.15, -0.15, 0.34],
            (1, _) => [-0.16, 0.025, -0.20, 0.32, 0.14],
            (2, 0) => [-0.14, 0., 0.17, -0.15, 0.25],
            (2, _) => [-0.26, -0.04, 0.35, -0.08, 0.42],
            (3, 0) => [0.28, -0.065, 0.34, -0.04, -0.55],
            (3, _) => [0.40, -0.09, 0.38, 0.34, -0.62],
            (4, 0) => [-0.12, -0.025, 0.28, 0.18, -0.20],
            (4, _) => [-0.16, 0.035, -0.18, -0.16, 0.78],
            (5, 0) => [0.19, -0.075, 0.32, 0.18, -0.26],
            _ => [-0.20, 0.035, -0.15, -0.20, 0.45],
        };
        for (value, delta) in pose.iter_mut().zip(key) {
            *value += delta * weight;
        }
    }
    pose
}
