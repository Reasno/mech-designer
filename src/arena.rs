use std::sync::LazyLock;
pub const NAMES: [&str; 3] = ["刻度试装台", "纸盒货港", "双层星轨展架"];
pub static MAPS: LazyLock<Vec<Vec<[f32; 9]>>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../assets/arenas/layout.json")).unwrap());
pub const COVER_HP: u16 = 120;
pub const CRATES: [[[f32; 9]; 2]; 3] = [
    [
        [-7.4, 2.8, 1.9, 1.0, 1.18, 1., 0., 0., 1.],
        [7.4, -2.8, 1.9, 1.0, 1.18, 1., 0., 0., 1.],
    ],
    [
        [-1.5, -7.0, 2.05, 1.18, 1.38, 1., 0., 0., 1.],
        [1.5, 7.0, 2.05, 1.18, 1.38, 1., 0., 0., 1.],
    ],
    [
        [-3.2, 2.8, 1.8, 1.08, 1.27, 1., 0., 0., 1.],
        [3.2, -2.8, 1.8, 1.08, 1.27, 1., 0., 0., 1.],
    ],
];
#[derive(Clone, Copy)]
pub struct Cover {
    pub hp: [u16; 2],
    pub broken_at: [u32; 2],
}
impl Default for Cover {
    fn default() -> Self {
        Self {
            hp: [COVER_HP; 2],
            broken_at: [0; 2],
        }
    }
}
impl Cover {
    pub fn layout(self, map: usize) -> usize {
        let mask = usize::from(self.hp[0] > 0) | (usize::from(self.hp[1] > 0) << 1);
        map + NAMES.len() * mask
    }
    pub fn strike(&mut self, id: usize, power: f32, tick: u32) {
        if self.hp[id] == 0 || power <= 0. {
            return;
        }
        self.hp[id] = self.hp[id].saturating_sub(power.round().max(1.) as u16);
        if self.hp[id] == 0 {
            self.broken_at[id] = tick;
        }
    }
    pub fn at(self, map: usize, p: [f32; 3], pad: f32) -> Option<usize> {
        CRATES[map].iter().enumerate().position(|(i, a)| {
            self.hp[i] > 0
                && (p[0] - a[0]).abs() <= a[2] * 0.5 + pad
                && (p[2] - a[1]).abs() <= a[3] * 0.5 + pad
                && p[1] >= -pad
                && p[1] <= a[4] + pad
        })
    }
    pub fn first_on_ray(self, map: usize, a: [f32; 3], b: [f32; 3]) -> Option<usize> {
        let distance = (a[0] - b[0]).hypot(a[1] - b[1]).hypot(a[2] - b[2]);
        let steps = (distance / 0.12).ceil().max(1.) as usize;
        for i in 1..=steps {
            let p = std::array::from_fn(|j| a[j] + (b[j] - a[j]) * i as f32 / steps as f32);
            if solid(map, p[0], p[1], p[2], 0.) {
                break;
            }
            if let Some(id) = self.at(map, p, 0.) {
                return Some(id);
            }
        }
        None
    }
}
pub static LAYOUTS: LazyLock<Vec<Vec<[f32; 9]>>> = LazyLock::new(|| {
    (0..4)
        .flat_map(|mask| {
            MAPS.iter().enumerate().map(move |(map, base)| {
                let mut layout = base.clone();
                layout.extend(
                    CRATES[map]
                        .iter()
                        .enumerate()
                        .filter(|(i, _)| mask & (1 << i) != 0)
                        .map(|(_, b)| *b),
                );
                layout
            })
        })
        .collect()
});
pub fn top(a: &[f32; 9], x: f32) -> f32 {
    a[6] + if a[7] == 0. {
        a[4]
    } else {
        (0.5 + (x - a[0]) * a[7] / a[2]).clamp(0., 1.) * a[4]
    }
}
pub fn floor(map: usize, x: f32, z: f32, feet: f32) -> f32 {
    let mut h = 0f32;
    for a in &LAYOUTS[map] {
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
    LAYOUTS[map].iter().any(|a| {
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
        !solid(map, a[0] + t * d[0], a[1] + t * d[1], a[2] + t * d[2], r)
    })
}
/// Clearance at the same two heights as movement collision.
pub fn walk_clear(map: usize, a: [f32; 2], b: [f32; 2], feet: f32) -> bool {
    [0.20, 0.77]
        .into_iter()
        .all(|h| clear_r(map, [a[0], feet + h, a[1]], [b[0], feet + h, b[1]], 0.22))
}

struct Lanes {
    points: Vec<[f32; 2]>,
    edges: Vec<Vec<(usize, f32)>>,
}

fn distance(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

impl Lanes {
    fn build(map: usize, feet: f32) -> Self {
        let mut points = Vec::new();
        for b in &LAYOUTS[map] {
            if b[8] == 0. || b[6] + b[4] <= feet + 0.20 || b[6] >= feet + 0.77 {
                continue;
            }
            for sx in [-1., 1.] {
                for sz in [-1., 1.] {
                    let p = [
                        b[0] + sx * (b[2] * 0.5 + 0.62),
                        b[1] + sz * (b[3] * 0.5 + 0.62),
                    ];
                    if p[0].abs() <= 13.4 && p[1].abs() <= 10.4 && walk_clear(map, p, p, feet) {
                        points.push(p);
                    }
                }
            }
        }
        let mut edges = vec![vec![]; points.len()];
        for (i, &a) in points.iter().enumerate() {
            for (j, &b) in points[..i].iter().enumerate() {
                if walk_clear(map, a, b, feet) {
                    let len = distance(a, b);
                    edges[i].push((j, len));
                    edges[j].push((i, len));
                }
            }
        }
        Self { points, edges }
    }
}

// Static geometry is shared by every bot and every replay.
static LANES: LazyLock<Vec<[Lanes; 2]>> = LazyLock::new(|| {
    (0..LAYOUTS.len())
        .map(|map| [Lanes::build(map, 0.), Lanes::build(map, 2.8)])
        .collect()
});

/// Return the first bend of the shortest walk to a corner with a firing lane.
pub fn flank_point(
    map: usize,
    from: [f32; 2],
    feet: f32,
    target: [f32; 3],
    side: f32,
    range: f32,
) -> Option<[f32; 2]> {
    let graph = &LANES[map][usize::from(feet >= 2.4)];
    let mut costs = vec![f32::INFINITY; graph.points.len()];
    let mut first = vec![0; costs.len()];
    let mut visited = vec![false; costs.len()];
    let (dx, dz) = (target[0] - from[0], target[2] - from[1]);
    for (i, &p) in graph.points.iter().enumerate() {
        let len = distance(from, p);
        if len > 0.30 && walk_clear(map, from, p, feet) {
            let cross = dx * (p[1] - from[1]) - dz * (p[0] - from[0]);
            costs[i] = len + if cross * side < 0. { 0.45 } else { 0. };
            first[i] = i;
        }
    }
    let mut best = None;
    let mut best_cost = f32::INFINITY;
    while let Some(i) = (0..costs.len())
        .filter(|&i| !visited[i] && costs[i] < best_cost)
        .min_by(|&i, &j| costs[i].total_cmp(&costs[j]))
    {
        visited[i] = true;
        let p = graph.points[i];
        let score = costs[i] + (distance(p, [target[0], target[2]]) - range).max(0.);
        if score < best_cost && clear(map, [p[0], feet + 0.62, p[1]], target) {
            best_cost = score;
            best = Some(graph.points[first[i]]);
        }
        for &(j, len) in &graph.edges[i] {
            if costs[i] + len < costs[j] {
                costs[j] = costs[i] + len;
                first[j] = first[i];
            }
        }
    }
    best
}
pub fn move_axis(map: usize, x: f32, y: f32, z: f32, dx: f32, dz: f32) -> (f32, f32) {
    let pass =
        |a: f32, b: f32| !solid(map, a, y + 0.20, b, 0.15) && !solid(map, a, y + 0.77, b, 0.15);
    let a = (x + dx).clamp(-13.6, 13.6);
    let a = if pass(a, z) { a } else { x };
    let b = (z + dz).clamp(-10.6, 10.6);
    (a, if pass(a, b) { b } else { z })
}
