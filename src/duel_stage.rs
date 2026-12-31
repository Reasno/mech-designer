use crate::model::{color, v};
use mech_designer::arena;
use raylib_sys as r;
pub fn panorama(t: r::Texture2D, cam: r::Camera3D, map: usize) {
    unsafe {
        let w = r::GetScreenWidth() as f32;
        let h = r::GetScreenHeight() as f32;
        let d = v(
            cam.target.x - cam.position.x,
            cam.target.y - cam.position.y,
            cam.target.z - cam.position.z,
        );
        let yaw = d.x.atan2(d.z) / std::f32::consts::TAU;
        let size = (w * 2.06).max(h * 2.8);
        let texh = size * 0.25;
        let horizon = h
            * (0.5 + (d.y / d.x.hypot(d.z).max(0.01)) / (2. * (cam.fovy.to_radians() * 0.5).tan()));
        let x = (w * 0.5 - size * (0.47 + map as f32 * 0.27 - yaw)).rem_euclid(size) - size;
        let y = horizon - texh * 0.79;
        for j in 0..2 {
            r::DrawTexturePro(
                t,
                r::Rectangle {
                    x: 0.,
                    y: 0.,
                    width: t.width as f32,
                    height: t.height as f32,
                },
                r::Rectangle {
                    x: x + size * j as f32,
                    y,
                    width: size,
                    height: texh,
                },
                r::Vector2 { x: 0., y: 0. },
                0.,
                color([0xd1e1d7, 0xe2d5c8, 0xcacee4][map]),
            );
        }
    }
}
type P = [f32; 3];
fn vecsub(a: P, b: P) -> P {
    std::array::from_fn(|j| a[j] - b[j])
}
fn cross(a: P, b: P) -> P {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn norm(v: P) -> P {
    let l = v.iter().map(|k| k * k).sum::<f32>().sqrt().max(0.00001);
    v.map(|k| k / l)
}
#[derive(Default)]
struct Kit {
    v: Vec<f32>,
    colors: Vec<u8>,
}
pub struct Set {
    mesh: r::Mesh,
    mat: r::Material,
}
impl Set {
    pub fn submitted_vertices(&self) -> u32 {
        self.mesh.vertexCount as u32
    }
    pub fn draw(&self) {
        self.draw_at(0.,0.,0.);
    }
    pub fn draw_at(&self,x:f32,y:f32,z:f32) {
        unsafe {
            let mut m: r::Matrix = std::mem::zeroed();
            m.m0 = 1.;
            m.m5 = 1.;
            m.m10 = 1.;
            m.m15 = 1.;
            m.m12=x;m.m13=y;m.m14=z;
            r::DrawMesh(self.mesh, self.mat, m)
        }
    }
}

/// Interlocking enclosure, panel recesses and replaceable copper catches.
/// Each damage stage is one static uploaded mesh shared by both barricades.
pub fn breakwater(map:usize,stage:usize,shader:r::Shader)->Set {
    let mut k=Kit::default();
    let [_,_,w,d,h,..]=arena::CRATES[map][0];
    let paint=[0x497678,0xad7953,0x70758b][map];
    let lip=[0x92bbac,0xd5ad79,0xb2c4c8][map];
    if stage==2 {
        k.block(0.,0.012,0.,w*0.91,0.023,d*0.78,0x4b4942);
        for i in 0..5 {let f=i as f32;
            k.block((f-2.)*0.16,0.033,(f*2.2).sin()*0.18,0.22,0.035,0.12,if i%2==0 {paint}else{0xaf8b61});
        }
        return k.upload(shader);
    }
    k.block(0.,h*0.48,0.,w*0.94,h*0.90,d*0.92,0x333f41);
    k.block(0.,h*0.95,0.,w*0.96,h*0.10,d*0.96,lip);
    for s in [-1.,1.] {
        k.block(s*w*0.40,0.078,0.,w*0.16,0.155,d,0x3e4846);
        k.block(s*w*0.47,h*0.51,0.,w*0.06,h*0.88,d*0.86,paint);
        let face=s*d*0.478;
        for side in [-1.,1.] {
            let x=side*w*0.231;
            k.block(x,h*0.49,face,w*0.423,h*0.72,0.048,paint);
            k.block(x,h*0.77,face+s*0.028,w*0.39,0.035,0.021,lip);
            k.block(x,h*0.30,face+s*0.031,w*0.23,0.11,0.024,0x414d4e);
            for j in 0..4 {
                k.block(x+w*(j as f32-1.5)*0.048,h*0.31,face+s*0.048,0.036,0.085,0.018,lip);
            }
        }
        k.block(0.,h*0.54,face+s*0.034,w*0.071,h*0.77,0.045,0x5c5042);
        for j in [0.30,0.71] {
            k.block(0.,h*j,face+s*0.067,w*0.138,0.10,0.061,0xe4ae68);
            k.block(0.,h*j,face+s*0.103,w*0.065,0.037,0.012,0x5a4433);
        }
        if stage==1 {
            let line=[[-0.44,0.81],[-0.25,0.64],[-0.31,0.53],[-0.12,0.40],[-0.18,0.33],[0.06,0.22]];
            for q in line.windows(2) {
                k.spar([q[0][0]*w,q[0][1]*h,face+s*0.065],[q[1][0]*w,q[1][1]*h,face+s*0.065],
                    0.042,0.02,0x302c28);
            }
        }
    }
    k.upload(shader)
}
impl Kit {
    fn prism(&mut self, p: P, axes: [P; 3], c: u32) {
        let at = |a: [f32; 3]| -> P {
            std::array::from_fn(|j| {
                p[j] + a[0] * axes[0][j] + a[1] * axes[1][j] + a[2] * axes[2][j]
            })
        };
        for (ax, b, cross_ax) in [(0, 1, 2), (1, 2, 0), (2, 0, 1)] {
            for sign in [-1., 1.] {
                let corner = |x: f32, y: f32| {
                    let mut a = [0.; 3];
                    a[ax] = sign;
                    a[b] = x * sign;
                    a[cross_ax] = y;
                    at(a)
                };
                let (a, b, cc, d) = (
                    corner(-1., -1.),
                    corner(1., -1.),
                    corner(1., 1.),
                    corner(-1., 1.),
                );
                let n = norm(cross(vecsub(b, a), vecsub(cc, a)));
                let f = (0.86 - 0.16 * n[0] + 0.13 * n[1] - 0.06 * n[2]).clamp(0.67, 1.12);
                let tint = [
                    ((c >> 16 & 255) as f32 * f).min(255.) as u8,
                    ((c >> 8 & 255) as f32 * f).min(255.) as u8,
                    ((c & 255) as f32 * f).min(255.) as u8,
                    255,
                ];
                for v in [a, b, cc, a, cc, d] {
                    self.v.extend(v);
                    self.colors.extend(tint);
                }
            }
        }
    }
    fn block(&mut self, x: f32, y: f32, z: f32, w: f32, h: f32, d: f32, c: u32) {
        self.prism(
            [x, y, z],
            [[w * 0.5, 0., 0.], [0., h * 0.5, 0.], [0., 0., d * 0.5]],
            c,
        )
    }
    fn spar(&mut self, a: P, b: P, w: f32, depth: f32, c: u32) {
        let dir = vecsub(b, a);
        let n = norm(dir);
        let right = norm(cross(
            if n[1].abs() > 0.95 {
                [1., 0., 0.]
            } else {
                [0., 1., 0.]
            },
            n,
        ));
        let up = cross(n, right);
        self.prism(
            std::array::from_fn(|i| (a[i] + b[i]) * 0.5),
            [
                right.map(|x| x * w * 0.5),
                up.map(|x| x * depth * 0.5),
                dir.map(|x| x * 0.5),
            ],
            c,
        );
    }
    fn landmarks(&mut self, map: usize) {
        use std::f32::consts::TAU;
        for side in [-1., 1.] {
            for end in [-1., 1.] {
                let (x, z) = (side * (10.2 + end * 1.3), end * (17.2 + side * 1.3));
                if map == 0 {
                    self.block(x, 0.02, z, 2.7, 0.6, 1.1, 0x456c68);
                    for s in [-1., 1.] {
                        self.spar(
                            [x + s * 1.26, 0.22, z],
                            [x + s * 0.22, 2.42, z],
                            0.21,
                            0.25,
                            0x809d85,
                        );
                    }
                    let ring = |i: usize| {
                        let a = TAU * i as f32 / 24.;
                        [x + 1.11 * a.cos(), 2.72 + 1.11 * a.sin(), z]
                    };
                    for j in 0..24 {
                        self.spar(ring(j), ring(j + 1), 0.085, 0.085, 0xc0a072);
                    }
                    self.spar(
                        [x - 0.82, 2.39, z],
                        [x + 0.76, 3.18, z],
                        0.11,
                        0.09,
                        0x93b8a5,
                    );
                } else if map == 1 {
                    let h = 4.4 + side * end * 0.8;
                    self.block(x, 0.1, z, 3.3, 0.8, 1.4, 0x765c56);
                    for s in [-1., 1.] {
                        self.spar(
                            [x + s * 1.35, 0.4, z],
                            [x + s * 0.69, h, z],
                            0.23,
                            0.32,
                            0x9e7967,
                        );
                    }
                    self.spar(
                        [x - 1.15, 1.1, z],
                        [x + 0.81, h - 0.50, z],
                        0.13,
                        0.14,
                        0xad8066,
                    );
                    for level in [0., 0.48] {
                        self.spar(
                            [x - 1.41, h + level, z],
                            [x + 4.1, h + 0.91 + level, z],
                            0.19,
                            0.18,
                            0x97725e,
                        );
                    }
                    for j in 0..6 {
                        let k = j as f32 / 6.;
                        self.spar(
                            [x - 1.41 + 5.51 * k, h + 0.91 * k, z],
                            [x - 0.49 + 5.51 * k, h + 0.63 + 0.91 * k, z],
                            0.09,
                            0.09,
                            0xb08b71,
                        );
                    }
                    self.spar(
                        [x + 3.61, h + 0.84, z],
                        [x + 3.61, h - 0.72, z],
                        0.045,
                        0.045,
                        0x5e5750,
                    );
                    self.block(x + 3.61, h - 0.93, z, 0.88, 0.40, 0.53, 0xb09773);
                } else {
                    self.block(x, 0.12, z, 3.1, 0.68, 1.7, 0x454e79);
                    let ring = |i: usize, r: f32| {
                        let a = TAU * i as f32 / 40.;
                        [
                            x + r * (a.cos() + 0.33 * a.sin()),
                            2.36 + 0.8 * r * a.sin(),
                            z + 0.48 * r * a.cos(),
                        ]
                    };
                    for j in 0..40 {
                        self.spar(
                            ring(j, 2.95),
                            ring(j + 1, 2.95),
                            0.115,
                            0.10,
                            if j % 8 == 0 { 0xa4cfcc } else { 0x7988b2 },
                        );
                    }
                    for j in 4..30 {
                        self.spar(ring(j, 2.46), ring(j + 1, 2.46), 0.07, 0.08, 0x8f91b4);
                    }
                }
            }
        }
    }
    fn upload(self, shader: r::Shader) -> Set {
        unsafe {
            let mut m: r::Mesh = std::mem::zeroed();
            m.vertexCount = (self.v.len() / 3) as i32;
            m.triangleCount = m.vertexCount / 3;
            m.vertices = crate::model::copy_alloc(&self.v);
            m.colors = crate::model::copy_alloc(&self.colors);
            r::UploadMesh(&mut m, false);
            let mut mat = r::LoadMaterialDefault();
            mat.shader = shader;
            Set { mesh: m, mat }
        }
    }
}
pub fn contact(x: f32, y: f32, z: f32, lift: f32) {
    let spread = 1. + lift.clamp(0., 3.) * 0.22;
    let opacity = (0.56 - lift * 0.09).clamp(0.18, 0.56);
    unsafe {
        r::rlBegin(4);
        for k in 0..24 {
            let a = k as f32 * std::f32::consts::TAU / 24.;
            let b = a + std::f32::consts::TAU / 24.;
            for (angle, rad, alpha) in [
                (a, 0., 1.),
                (a, 0.62, 0.59),
                (b, 0.62, 0.59),
                (a, 0.62, 0.59),
                (a, 1., 0.),
                (b, 1., 0.),
                (a, 0.62, 0.59),
                (b, 1., 0.),
                (b, 0.62, 0.59),
            ] {
                r::rlColor4ub(15, 29, 30, (255. * opacity * alpha) as u8);
                r::rlTexCoord2f(0., 0.);
                r::rlVertex3f(
                    x + rad * angle.sin() * 0.52 * spread,
                    y + 0.018,
                    z + rad * angle.cos() * 0.38 * spread,
                );
            }
        }
        r::rlEnd();
    }
}
pub fn scenery(map: usize, shader: r::Shader) -> Set {
    let mut kit = Kit::default();
    let light = [0x89c4aa, 0xe6af79, 0x95b7d7][map];
    for s in [-1., 1.] {
        // Signal pylons sit beyond the playable edge, with lit inset cap bands.
        for j in -3..=3 {
            let x = j as f32 * 4.15;
            let z = s * 11.82;
            let h = if j % 3 == 0 { 1.22 } else { 0.56 };
            kit.block(x, h * 0.5 - 0.26, z, 0.32, h, 0.30, 0x334b49);
            kit.block(x, h - 0.26, z, 0.37, 0.09, 0.34, light);
        }
        kit.block(0., -0.15, s * 11.65, 28.4, 0.38, 0.36, 0x3f5350);
        kit.block(s * 14.53, -0.13, 0., 0.46, 0.42, 22.8, 0x354c49);
    }
    for a in arena::MAPS[map]
        .iter()
        .filter(|a| a[8] > 0. && a[7] == 0. && a[4] > 0.7 && a[2] >= 1. && a[3] >= 1.)
    {
        let (x, z, w, d, h) = (a[0], a[1], a[2], a[3], a[4]);
        let y = a[6];
        let mid = y + h * 0.5;
        for s in [-1., 1.] {
            let front = z + s * (d * 0.5 + 0.012);
            kit.block(x, y + h * 0.80, front, w * 0.93, 0.055, 0.025, 0x3c4d49);
            kit.block(
                x + w * 0.24,
                y + h * 0.80,
                front + s * 0.02,
                w * 0.28,
                0.041,
                0.023,
                light,
            );
            kit.block(
                x - w * 0.16,
                y + h * 0.48,
                front + s * 0.02,
                w * 0.34,
                h * 0.41,
                0.033,
                0x384b47,
            );
            for j in 0..4 {
                kit.block(
                    x - w * 0.27 + j as f32 * w * 0.068,
                    y + h * 0.48,
                    front + s * 0.045,
                    w * 0.032,
                    h * 0.27,
                    0.014,
                    light,
                );
            }
            kit.block(
                x + w * 0.20,
                y + h * 0.40,
                front + s * 0.024,
                w * 0.22,
                0.052,
                0.019,
                0xb79464,
            );
            for k in [-1., 1.] {
                kit.block(
                    x + k * (w * 0.5 - 0.11),
                    mid,
                    front,
                    0.10,
                    h * 0.90,
                    0.042,
                    if map == 1 { 0x89634a } else { 0x666e63 },
                );
            }
            kit.block(
                x + s * (w * 0.5 + 0.013),
                y + h * 0.25,
                z,
                0.032,
                0.071,
                d * 0.90,
                0x495852,
            );
            let sx = x + s * (w * 0.5 + 0.022);
            if map == 1 {
                let face = sx + s * 0.061;
                for k in 0..3 {
                    let zz = z - d * (0.26 - 0.092 * k as f32);
                    kit.spar(
                        [face, mid - h * 0.12, zz],
                        [face, mid - h * 0.04, zz + d * 0.05],
                        0.050,
                        0.035,
                        0xe7c195,
                    );
                    kit.spar(
                        [face, mid - h * 0.04, zz + d * 0.05],
                        [face, mid + h * 0.04, zz],
                        0.050,
                        0.035,
                        0xe7c195,
                    );
                }
                kit.block(
                    face,
                    mid - h * 0.11,
                    z + d * 0.16,
                    0.012,
                    0.035,
                    d * 0.21,
                    0xceb390,
                );
            }
            kit.block(
                sx,
                mid,
                z,
                0.034,
                h * 0.49,
                d * 0.77,
                if map == 1 { 0x765e4c } else { 0x53635f },
            );
            kit.block(
                sx + s * 0.026,
                mid + h * 0.08,
                z + d * 0.10,
                0.012,
                0.042,
                d * 0.42,
                light,
            );
        }
    }
    if map == 2 {
        for a in arena::MAPS[map].iter().filter(|a| a[6] > 2. && a[7] == 0.) {
            let (x, z, w, d) = (a[0], a[1], a[2], a[3]);
            let long = w > d;
            for k in [-1., 1.] {
                let xx = x + if long { 0. } else { k * w * 0.43 };
                let zz = z + if long { k * d * 0.43 } else { 0. };
                kit.block(
                    xx,
                    a[6] - 0.022,
                    zz,
                    if long { w * 0.91 } else { 0.088 },
                    0.033,
                    if long { 0.088 } else { d * 0.91 },
                    0x95c6ce,
                );
            }
        }
    }
    kit.landmarks(map);
    kit.upload(shader)
}
