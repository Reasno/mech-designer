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
    clear_r(map, a, b, 0.)
}
pub fn clear_r(map: usize, a: [f32; 3], b: [f32; 3], r: f32) -> bool {
    let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let n = ((d[0].abs().max(d[1].abs()).max(d[2].abs())) / 0.20)
        .ceil()
        .max(1.) as usize;
    (1..=n).all(|i| {
        let t = i as f32 / n as f32;
        !solid(
            map,
            a[0] + t * d[0],
            a[1] + t * d[1],
            a[2] + t * d[2],
            r,
        )
    })
}
/// Box indices that block the segment at the sampled height.
fn blockers(map: usize, a: [f32; 3], b: [f32; 3]) -> Vec<usize> {
    let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let n = ((d[0].abs().max(d[1].abs()).max(d[2].abs())) / 0.20)
        .ceil()
        .max(1.) as usize;
    let mut hit = Vec::new();
    for i in 1..=n {
        let t = i as f32 / n as f32;
        let p = [
            a[0] + t * d[0],
            a[1] + t * d[1],
            a[2] + t * d[2],
        ];
        for (j, box_) in MAPS[map].iter().enumerate() {
            if box_[8] > 0. && solid(map, p[0], p[1], p[2], 0.) && !hit.contains(&j) {
                hit.push(j);
            }
        }
    }
    hit
}
/// Pick a reachable waypoint that clears the line of sight around cover.
/// `side` is the bot's current orbit direction; ties prefer that side.
pub fn flank_point(
    map: usize,
    fx: f32,
    fz: f32,
    fy: f32,
    tx: f32,
    tz: f32,
    ty: f32,
    side: f32,
) -> Option<[f32; 2]> {
    let y = fy.max(ty) + 0.6;
    let blockers = blockers(map, [fx, y, fz], [tx, y, tz]);
    if blockers.is_empty() {
        return None;
    }
    let dx = tx - fx;
    let dz = tz - fz;
    let len = dx.hypot(dz).max(0.001);
    let (px, pz) = (-dz / len, dx / len);
    let mut candidates: Vec<[f32; 2]> = Vec::new();
    for &j in &blockers {
        let b = &MAPS[map][j];
        let (cx, cz, hw, hd) = (b[0], b[1], b[2] * 0.5, b[3] * 0.5);
        for sx in [-1., 1.] {
            for sz in [-1., 1.] {
                candidates.push([cx + sx * (hw + 0.95), cz + sz * (hd + 0.95)]);
            }
        }
        for off in [hw + 1.1, hd + 1.1] {
            candidates.push([cx + px * off, cz + pz * off]);
            candidates.push([cx - px * off, cz - pz * off]);
        }
    }
    for off in [2.6, 3.6, 5.0, 6.5, 8.0] {
        candidates.push([tx + px * off, tz + pz * off]);
        candidates.push([tx - px * off, tz - pz * off]);
        candidates.push([(fx + tx) * 0.5 + px * off, (fz + tz) * 0.5 + pz * off]);
        candidates.push([(fx + tx) * 0.5 - px * off, (fz + tz) * 0.5 - pz * off]);
    }
    let reachable = |x: f32, z: f32| {
        if x < -13.2 || x > 13.2 || z < -10.2 || z > 10.2 {
            return false;
        }
        // Body clearance at both low and torso heights, with radius.
        let from_low = [fx, fy + 0.20, fz];
        let to_low = [x, fy + 0.20, z];
        let from_hi = [fx, fy + 0.77, fz];
        let to_hi = [x, fy + 0.77, z];
        let target = [tx, ty + 0.6, tz];
        clear_r(map, from_low, to_low, 0.18)
            && clear_r(map, from_hi, to_hi, 0.18)
            && clear_r(map, to_low, target, 0.0)
    };
    let mut best: Option<([f32; 2], f32)> = None;
    for c in candidates {
        if !reachable(c[0], c[1]) {
            continue;
        }
        let dist = (c[0] - fx).hypot(c[1] - fz);
        // Small preference for the bot's committed orbit side.
        let preferred = ((c[0] - fx) * px + (c[1] - fz) * pz).signum() == side.signum();
        let score = dist + if preferred { 0. } else { 1.2 };
        if best.map_or(true, |(_, s)| score < s) {
            best = Some((c, score));
        }
    }
    best.map(|(p, _)| p)
}
pub fn move_axis(map: usize, x: f32, y: f32, z: f32, dx: f32, dz: f32) -> (f32, f32) {
    let pass =
        |a: f32, b: f32| !solid(map, a, y + 0.20, b, 0.15) && !solid(map, a, y + 0.77, b, 0.15);
    let a = (x + dx).clamp(-13.6, 13.6);
    let a = if pass(a, z) { a } else { x };
    let b = (z + dz).clamp(-10.6, 10.6);
    (a, if pass(a, b) { b } else { z })
}
