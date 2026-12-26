use std::sync::LazyLock;
pub const NAMES: [&str; 3] = ["刻度试装台", "纸盒货港", "双层星轨展架"];
pub static MAPS: LazyLock<Vec<Vec<[f32; 9]>>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../assets/arenas/layout.json")).unwrap());
pub fn top(a: &[f32; 9], x: f32) -> f32 {
    a[6] + if a[7] == 0. {
        a[4]
    } else {
        (0.5 + (x - a[0]) * a[7] / a[2]).clamp(0., 1.) * a[4]
    }
}
pub fn floor(map: usize, x: f32, z: f32, feet: f32) -> f32 {
    let mut h = 0f32;
    for a in &MAPS[map] {
        if a[8] == 0. || (x - a[0]).abs() > a[2] * 0.5 || (z - a[1]).abs() > a[3] * 0.5 {
            continue;
        }
        let t = top(a, x);
        if t <= feet + 0.18 {
            h = h.max(t)
        }
    }
    h
}
pub fn solid(map: usize, x: f32, y: f32, z: f32, r: f32) -> bool {
    MAPS[map].iter().any(|a| {
        a[8] > 0.
            && (x - a[0]).abs() < a[2] * 0.5 + r
            && (z - a[1]).abs() < a[3] * 0.5 + r
            && y > a[6]
            && y < top(a, x) - 0.015
    })
}
pub fn clear(map: usize, a: [f32; 3], b: [f32; 3]) -> bool {
    let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let n = ((d[0].abs().max(d[1].abs()).max(d[2].abs())) / 0.20)
        .ceil()
        .max(1.) as usize;
    (1..=n).all(|i| {
        let t = i as f32 / n as f32;
        !solid(map, a[0] + t * d[0], a[1] + t * d[1], a[2] + t * d[2], 0.)
    })
}
pub fn move_axis(map: usize, x: f32, y: f32, z: f32, dx: f32, dz: f32) -> (f32, f32) {
    let pass =
        |a: f32, b: f32| !solid(map, a, y + 0.20, b, 0.15) && !solid(map, a, y + 0.77, b, 0.15);
    let a = (x + dx).clamp(-13.6, 13.6);
    let a = if pass(a, z) { a } else { x };
    let b = (z + dz).clamp(-10.6, 10.6);
    (a, if pass(a, b) { b } else { z })
}
