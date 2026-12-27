use crate::pose::{Pose, SOCKETS, leg_sockets};
use mech_designer::parts::{Design, LIVERIES};
use raylib_sys as r;
use std::{
    ffi::CString,
    path::{Path, PathBuf},
};
pub fn color(a: u32) -> r::Color {
    r::Color {
        r: (a >> 16) as u8,
        g: (a >> 8) as u8,
        b: a as u8,
        a: 255,
    }
}
pub fn v(x: f32, y: f32, z: f32) -> r::Vector3 {
    r::Vector3 { x, y, z }
}
pub fn texture(p: &Path) -> r::Texture2D {
    let path = CString::new(p.to_string_lossy().as_bytes()).unwrap();
    let mut t = unsafe { r::LoadTexture(path.as_ptr()) };
    assert!(t.id != 0, "texture unavailable: {}", p.display());
    unsafe {
        r::GenTextureMipmaps(&mut t);
        r::SetTextureFilter(t, r::TextureFilter::TEXTURE_FILTER_TRILINEAR as i32)
    }
    t
}
fn matrix(x: f32, y: f32, z: f32, yaw: f32, tilt: f32, pivot: f32, scale: f32) -> r::Matrix {
    let (s, c) = yaw.sin_cos();
    let (t, k) = tilt.sin_cos();
    r::Matrix {
        m0: c * scale,
        m4: s * t * scale,
        m8: s * k * scale,
        m12: x - s * t * pivot * scale,
        m1: 0.,
        m5: k * scale,
        m9: -t * scale,
        m13: y + (1. - k) * pivot * scale,
        m2: -s * scale,
        m6: c * t * scale,
        m10: c * k * scale,
        m14: z - c * t * pivot * scale,
        m3: 0.,
        m7: 0.,
        m11: 0.,
        m15: 1.,
    }
}

/// Rigid transforms in the model's pitch plane. A child adds its rotation at
/// its rest socket, then inherits its parent's motion around the parent socket.
#[derive(Clone, Copy, Default)]
struct Hinge {
    pitch: f32,
    y: f32,
    z: f32,
}
impl Hinge {
    fn at(self, pitch: f32, y: f32, z: f32) -> Self {
        if pitch == 0. {
            return self;
        }
        let (s, c) = pitch.sin_cos();
        let dy = (1. - c) * y + s * z;
        let dz = (1. - c) * z - s * y;
        let (s, c) = self.pitch.sin_cos();
        Self {
            pitch: self.pitch + pitch,
            y: self.y + c * dy - s * dz,
            z: self.z + s * dy + c * dz,
        }
    }

    fn world(self, x: f32, y: f32, z: f32, yaw: f32) -> r::Matrix {
        let (s, c) = yaw.sin_cos();
        matrix(
            x + s * self.z,
            y + self.y,
            z + c * self.z,
            yaw,
            self.pitch,
            0.,
            1.,
        )
    }
}
struct Piece {
    groups: Vec<(u8, r::Mesh)>,
}
pub(crate) unsafe fn copy_alloc<T: Copy>(v: &[T]) -> *mut T {
    let p = unsafe { r::MemAlloc(std::mem::size_of_val(v) as u32) }.cast::<T>();
    assert!(!p.is_null());
    unsafe { std::ptr::copy_nonoverlapping(v.as_ptr(), p, v.len()) };
    p
}
fn read_meshes(path: &Path) -> Vec<Piece> {
    let bytes = std::fs::read(path).expect("model asset");
    assert_eq!(&bytes[..4], b"MDK1");
    let mut p = 8;
    let count = u32::from_le_bytes(bytes[4..8].try_into().unwrap());
    let mut out = vec![];
    for _ in 0..count {
        let groups = bytes[p];
        p += 1;
        let mut piece = Piece { groups: vec![] };
        for _ in 0..groups {
            let id = bytes[p];
            let n = u32::from_le_bytes(bytes[p + 1..p + 5].try_into().unwrap()) as usize;
            p += 5;
            assert!(n < 100000 && n % 3 == 0);
            let mut vs = Vec::with_capacity(n * 3);
            let mut uv = Vec::with_capacity(n * 2);
            let mut cs = Vec::with_capacity(n * 4);
            for _ in 0..n {
                let f = |j| f32::from_le_bytes(bytes[p + j..p + j + 4].try_into().unwrap());
                vs.extend([f(0), f(4), f(8)]);
                let (u, w) = (f(12), f(16));
                // Register shell transfers across neighbouring panels and across LODs.
                // The joint, hardware and optic tiles retain their per-face coordinates.
                if count == 30 && u < 0.5 && w < 0.5 {
                    uv.extend([
                        ((f(0) + 0.38 + 0.12 * f(8)) / 0.76).clamp(0.01, 0.99) * 0.5,
                        ((1.01 - f(4)) / 1.03).clamp(0.01, 0.99) * 0.5,
                    ]);
                } else {
                    uv.extend([u, w]);
                }
                let b = bytes[p + 20];
                cs.extend([b, b, b, 255]);
                p += 21
            }
            if count == 3 {
                // The mat has its own full-sheet print. Remove its two original
                // top triangles so the new print never sits on a coplanar face.
                let mut keep = Vec::new();
                for i in (0..n).step_by(3) {
                    let mat = (i..i + 3).all(|k| {
                        vs[k * 3 + 1].abs() < 0.00001
                            && (vs[k * 3].abs() - 14.).abs() < 0.0001
                            && (vs[k * 3 + 2].abs() - 11.).abs() < 0.0001
                    });
                    let start_pad = (i..i + 3).all(|k| {
                        (vs[k * 3].abs() - 3.).abs() < 0.001
                            && ((vs[k * 3 + 2].abs() - 8.6).abs() - 1.).abs() < 0.001
                            && vs[k * 3 + 1] <= 0.026
                    });
                    if !mat && !start_pad {
                        keep.extend(i..i + 3);
                    }
                }
                assert_eq!(keep.len() + 6 + 72, n);
                vs = keep
                    .iter()
                    .flat_map(|i| vs[i * 3..i * 3 + 3].iter().copied())
                    .collect();
                uv = keep
                    .iter()
                    .flat_map(|i| uv[i * 2..i * 2 + 2].iter().copied())
                    .collect();
                cs = keep
                    .iter()
                    .flat_map(|i| cs[i * 4..i * 4 + 4].iter().copied())
                    .collect();
            }
            let n = vs.len() / 3;
            let mut mesh: r::Mesh = unsafe { std::mem::zeroed() };
            mesh.vertexCount = n as i32;
            mesh.triangleCount = (n / 3) as i32;
            unsafe {
                mesh.vertices = copy_alloc(&vs);
                mesh.texcoords = copy_alloc(&uv);
                mesh.colors = copy_alloc(&cs);
                if count == 30 {
                    mesh.normals = copy_alloc(&enamel_normals(&vs));
                }
                r::UploadMesh(&mut mesh, false)
            }
            piece.groups.push((id, mesh))
        }
        out.push(piece)
    }
    assert_eq!(p, bytes.len());
    out
}
fn enamel_normals(vs: &[f32]) -> Vec<f32> {
    use std::collections::HashMap;
    let key = |p: &[f32]| [p[0].to_bits(), p[1].to_bits(), p[2].to_bits()];
    let unit = |p: [f32; 3]| {
        let d = p.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-12);
        p.map(|x| x / d)
    };
    let mut shared: HashMap<[u32; 3], Vec<[f32; 3]>> = HashMap::new();
    let mut faces = vec![];
    for t in vs.chunks_exact(9) {
        let (a, b) = (
            [t[3] - t[0], t[4] - t[1], t[5] - t[2]],
            [t[6] - t[0], t[7] - t[1], t[8] - t[2]],
        );
        let n = unit([
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]);
        faces.push(n);
        for p in t.chunks_exact(3) {
            shared.entry(key(p)).or_default().push(n);
        }
    }
    vs.chunks_exact(3)
        .enumerate()
        .flat_map(|(i, p)| {
            let n = faces[i / 3];
            let mut sum = n;
            for f in &shared[&key(p)] {
                if (0..3).map(|k| f[k] * n[k]).sum::<f32>() > 0.76 {
                    for k in 0..3 {
                        sum[k] += f[k];
                    }
                }
            }
            unit(sum)
        })
        .collect()
}
fn enamel_shader() -> r::Shader {
    unsafe {
        let (header, frag) = match r::rlGetVersion() {
            5 => (
                "#version 100\nprecision highp float;\n#define IN attribute\n#define OUT varying\n",
                "#version 100\nprecision mediump float;\n#define IN varying\n#define SAMPLE texture2D\n#define PIXEL gl_FragColor\n",
            ),
            6 => (
                "#version 300 es\nprecision highp float;\n#define IN in\n#define OUT out\n",
                "#version 300 es\nprecision mediump float;\n#define IN in\n#define SAMPLE texture\nout vec4 pixel;\n#define PIXEL pixel\n",
            ),
            _ => (
                "#version 330\n#define mediump\n#define highp\n#define IN in\n#define OUT out\n",
                "#version 330\n#define mediump\n#define highp\n#define IN in\n#define SAMPLE texture\nout vec4 pixel;\n#define PIXEL pixel\n",
            ),
        };
        let v=CString::new(format!("{header}IN vec3 vertexPosition; IN vec3 vertexNormal; IN vec2 vertexTexCoord; IN vec4 vertexColor;
            uniform highp mat4 mvp; uniform mat4 matModel; uniform vec3 eye;
            OUT mediump vec2 uv; OUT mediump vec4 illum;
            void main(){{vec3 N=normalize(mat3(matModel)*vertexNormal);
              vec3 V=normalize(eye-(matModel*vec4(vertexPosition,1.0)).xyz);
              vec3 L=normalize(vec3(-0.6,0.86,0.45));
              float d=dot(N,L), r=1.0-clamp(dot(N,V),0.0,1.0);
              illum=vec4(d,r*r, pow(max(dot(N,normalize(V+L)),0.0),18.0),vertexColor.r);
              uv=vertexTexCoord;gl_Position=mvp*vec4(vertexPosition,1.0);}}")).unwrap();
        let f=CString::new(format!("{frag}IN mediump vec2 uv;IN mediump vec4 illum;uniform sampler2D texture0;uniform vec3 signal;uniform vec4 surge;
            void main(){{vec3 albedo=SAMPLE(texture0,uv).rgb;float d=smoothstep(-0.23,0.42,illum.x);
            vec3 light=mix(vec3(0.46,0.57,0.65),vec3(1.03,0.99,0.93),d);
            vec3 c=albedo*light*(0.84+0.16*illum.w)+illum.y*vec3(0.055,0.12,0.13)+illum.z*vec3(0.25,0.21,0.15);
            c*=1.0-0.43*smoothstep(0.54,0.96,illum.y);
            if(uv.x>0.5 && uv.y>0.5)c=mix(c,mix(albedo*1.16+vec3(0.06),signal,signal.r*0.71),0.84);
            float rim=smoothstep(0.24,0.89,illum.y);
            if(surge.a>0.0){{
              c=mix(c,c*0.44+surge.rgb*(0.75+0.34*d),surge.a*(0.44+0.46*rim));
              c+=surge.rgb*surge.a*rim*0.20;
            }}
            PIXEL=vec4(c,1.0);}}")).unwrap();
        let s = r::LoadShaderFromMemory(v.as_ptr(), f.as_ptr());
        assert!(
            r::IsShaderValid(s) && s.id != r::rlGetShaderIdDefault(),
            "enamel shader"
        );
        s
    }
}
// The ES default shader uses mediump even for mvp and position. On a mobile
// GPU that can round nearby armour plates to the same clip-space depth.
// Keep the standard colour/UV interface so geometry and paint are unchanged.
fn scene_shader() -> r::Shader {
    unsafe {
        let header = match r::rlGetVersion() {
            6 => "#version 300 es\n#define INPUT in\n#define OUTPUT out\n",
            5 => "#version 100\n#define INPUT attribute\n#define OUTPUT varying\n",
            _ => {
                return r::Shader {
                    id: r::rlGetShaderIdDefault(),
                    locs: r::rlGetShaderLocsDefault(),
                };
            }
        };
        let vertex = CString::new(format!(
            "{header}precision highp float;
            INPUT vec3 vertexPosition;
            INPUT vec2 vertexTexCoord;
            INPUT vec4 vertexColor;
            OUTPUT mediump vec2 fragTexCoord;
            OUTPUT mediump vec4 fragColor;
            uniform highp mat4 mvp;
            void main() {{
                fragTexCoord=vertexTexCoord; fragColor=vertexColor;
                gl_Position=mvp*vec4(vertexPosition,1.0);
            }}"
        ))
        .unwrap();
        let shader = r::LoadShaderFromMemory(vertex.as_ptr(), std::ptr::null());
        assert!(
            r::IsShaderValid(shader) && shader.id != r::rlGetShaderIdDefault(),
            "3D projection shader did not link"
        );
        shader
    }
}
pub struct Models {
    pub skies: [r::Texture2D; 3],
    pub scenery: [crate::duel_stage::Set; 3],
    pub ink_fx: r::Texture2D,
    pub glow: r::Texture2D,
    lacquer: r::Shader,
    eye_loc: i32,
    signal_loc: i32,
    surge_loc: i32,
    in_battle: bool,
    floor: r::Mesh,
    prints: Vec<r::Material>,
    pub scene_shader: r::Shader,
    pub backdrop: r::Texture2D,
    parts: Vec<Vec<Piece>>,
    arenas: Vec<Piece>,
    root: PathBuf,
    mech_mats: Vec<Option<r::Material>>,
    arena_mats: Vec<r::Material>,
    _textures: Vec<r::Texture2D>,
    pub vertices: u32,
    pub draws: u32,
}
impl Models {
    pub fn new(root: &Path) -> Self {
        let scene_shader = scene_shader();
        let mut arena_mats = vec![];
        let mut tex = vec![];
        let base = texture(&root.join("textures/livery-00.png"));
        let mut base_mat = unsafe { r::LoadMaterialDefault() };
        base_mat.shader = scene_shader;
        unsafe {
            r::SetMaterialTexture(
                &mut base_mat,
                r::MaterialMapIndex::MATERIAL_MAP_ALBEDO as i32,
                base,
            )
        }
        tex.push(base);
        for i in 0..3 {
            let t = texture(&root.join(format!("textures/league-shell-{i}.png")));
            let mut m = unsafe { r::LoadMaterialDefault() };
            m.shader = scene_shader;
            unsafe {
                r::SetMaterialTexture(&mut m, r::MaterialMapIndex::MATERIAL_MAP_ALBEDO as i32, t)
            }
            arena_mats.push(m);
            tex.push(t)
        }
        let mut mech_mats = vec![None; LIVERIES.len()];
        let lacquer = enamel_shader();
        let mut prints = vec![];
        for i in 0..3 {
            let t = texture(&root.join(format!("textures/field-{i}.png")));
            let mut m = unsafe { r::LoadMaterialDefault() };
            m.shader = scene_shader;
            unsafe {
                r::SetMaterialTexture(&mut m, r::MaterialMapIndex::MATERIAL_MAP_ALBEDO as i32, t);
            }
            tex.push(t);
            prints.push(m);
        }
        mech_mats[0] = Some(base_mat);
        let mut lod = vec![read_meshes(&root.join("models/parts.bin"))];
        for n in [1, 2] {
            let f = root.join(format!("models/parts-lod{n}.bin"));
            if f.is_file() {
                lod.push(read_meshes(&f))
            }
        }
        Self {
            eye_loc: unsafe { r::GetShaderLocation(lacquer, c"eye".as_ptr()) },
            signal_loc: unsafe { r::GetShaderLocation(lacquer, c"signal".as_ptr()) },
            surge_loc: unsafe { r::GetShaderLocation(lacquer, c"surge".as_ptr()) },
            lacquer,
            in_battle: false,
            floor: unsafe { r::GenMeshPlane(28., 22., 1, 1) },
            prints,
            skies: std::array::from_fn(|i| {
                texture(&root.join(format!("textures/league-sky-{i}.png")))
            }),
            scenery: std::array::from_fn(|i| crate::duel_stage::scenery(i, scene_shader)),
            ink_fx: texture(&root.join("textures/duel-ink.png")),
            glow: texture(&root.join("textures/enamel-glow.png")),
            scene_shader,
            backdrop: texture(&root.join("textures/atelier-mat.png")),
            parts: lod,
            arenas: read_meshes(&root.join("models/arenas.bin")),
            root: root.to_path_buf(),
            mech_mats,
            arena_mats,
            _textures: tex,
            vertices: 0,
            draws: 0,
        }
    }
    fn mech_material(&mut self, livery: u8) -> r::Material {
        let i = (livery as usize).min(LIVERIES.len() - 1);
        if self.mech_mats[i].is_none() {
            let t = texture(&self.root.join(format!("textures/livery-{i:02}.png")));
            let mut m = unsafe { r::LoadMaterialDefault() };
            m.shader = self.scene_shader;
            unsafe {
                r::SetMaterialTexture(&mut m, r::MaterialMapIndex::MATERIAL_MAP_ALBEDO as i32, t)
            }
            self._textures.push(t);
            self.mech_mats[i] = Some(m);
        }
        self.mech_mats[i].unwrap()
    }
    pub fn arena(&mut self, i: usize) {
        unsafe {
            r::DrawMesh(
                self.floor,
                self.prints[i],
                matrix(0., 0., 0., 0., 0., 0., 1.),
            );
        }
        self.vertices += 6;
        self.draws += 1;
        for (_, m) in &self.arenas[i].groups {
            unsafe { r::DrawMesh(*m, self.arena_mats[i], matrix(0., 0., 0., 0., 0., 0., 1.)) }
            self.draws += 1;
            self.vertices += m.vertexCount as u32
        }
    }
    pub fn battle_light(&mut self, eye: Option<r::Vector3>) {
        self.in_battle = eye.is_some();
        if let Some(e) = eye {
            unsafe {
                r::SetShaderValue(
                    self.lacquer,
                    self.eye_loc,
                    (&e as *const r::Vector3).cast(),
                    r::ShaderUniformDataType::SHADER_UNIFORM_VEC3 as i32,
                );
            }
        }
    }
    pub fn optics(&self, enemy: bool, surge: [f32; 4]) {
        let c = if enemy {
            [1.0f32, 0.33, 0.22]
        } else {
            [0., 0., 0.]
        };
        unsafe {
            r::SetShaderValue(
                self.lacquer,
                self.signal_loc,
                c.as_ptr().cast(),
                r::ShaderUniformDataType::SHADER_UNIFORM_VEC3 as i32,
            );
            r::SetShaderValue(
                self.lacquer,
                self.surge_loc,
                surge.as_ptr().cast(),
                r::ShaderUniformDataType::SHADER_UNIFORM_VEC4 as i32,
            )
        }
    }
    #[allow(clippy::too_many_arguments)]
    pub fn mech(&mut self, d: &Design, x: f32, y: f32, z: f32, yaw: f32, pose: Pose, lod: usize) {
        let lod = lod.min(self.parts.len() - 1);
        let mut material = self.mech_material(d.livery);
        if self.in_battle {
            material.shader = self.lacquer;
        }
        let core = d.parts[0] as usize;
        let base = d.parts[1] as usize;
        let origin = Hinge::default();
        let torso = origin.at(pose.pitch, 0.48, 0.);
        let feet = origin.at(pose.fall, 0.48, 0.);
        let body_y = y + pose.lift - if base == 4 { 0.12 } else { 0. };
        let body_yaw = yaw + pose.twist;
        let upper = |joint: Hinge| joint.world(x, body_y, z, body_yaw);
        let base_lift = if base == 4 && pose.fall == 0. {
            0.
        } else {
            pose.lift
        };
        let lower = |joint: Hinge| joint.world(x, y + base_lift, z, yaw);
        let mut transforms = [upper(torso); 12];
        transforms[11] = upper(torso.at(pose.pod, 0.765, -0.03));
        let [[_, sy, sz], [_, ey, ez]] = SOCKETS.cores[core];
        for side in 0..2 {
            let travel = if core == 5 { 0.30 } else { 1. };
            let shoulder = torso.at(pose.shoulders[side] * travel, sz, -sy);
            let elbow = shoulder.at(pose.elbows[side] * travel, ez, -ey);
            transforms[4 + side] = upper(shoulder);
            transforms[if side == 0 { 3 } else { 6 }] = upper(elbow);
            let [hip, knee, ankle] = leg_sockets(base, side);
            let thigh = feet.at(if base < 4 { pose.hips[side] } else { 0. }, hip[1], hip[2]);
            transforms[1 + side] = lower(thigh);
            if base < 4 {
                let shin = thigh.at(pose.knees[side], knee[1], knee[2]);
                transforms[7 + side] = lower(shin);
                transforms[9 + side] = lower(shin.at(pose.ankles[side], ankle[1], ankle[2]));
            }
        }
        let chassis = lower(feet);
        for (s, n) in d.visual_parts().iter().enumerate() {
            for (g, m) in &self.parts[lod][s * 6 + *n as usize].groups {
                unsafe {
                    r::DrawMesh(
                        *m,
                        material,
                        if s == 1 && *g == 0 {
                            chassis
                        } else {
                            transforms[*g as usize]
                        },
                    )
                }
                self.vertices += m.vertexCount as u32;
                self.draws += 1
            }
        }
    }
}
