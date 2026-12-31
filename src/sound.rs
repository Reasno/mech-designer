use std::path::Path;

const NAMES: [&str; 21] = [
    "tick",
    "pulse",
    "contact",
    "skill",
    "break",
    "signature-0",
    "signature-1",
    "signature-2",
    "signature-3",
    "signature-4",
    "signature-5",
    "emitter-0",
    "emitter-1",
    "emitter-2",
    "emitter-3",
    "emitter-4",
    "emitter-5",
    "saber",
    "parry",
    "flyby",
    "surface-ping",
];

#[derive(Default)]
pub struct Sounds {
    #[cfg(not(target_os = "emscripten"))]
    samples: Vec<raylib_sys::Sound>,
}

#[cfg(target_os = "emscripten")]
unsafe extern "C" {
    fn mech_sound_load(id: i32, path: *const std::ffi::c_char);
    fn mech_sound_play(id: i32, volume: f32, pan: f32, pitch: f32);
}

impl Sounds {
    pub fn load(root: &Path) -> Self {
        #[allow(unused_mut)]
        let mut bank = Self::default();
        for (id, name) in NAMES.iter().enumerate() {
            let path = std::ffi::CString::new(
                root.join(format!("audio/{name}.wav"))
                    .to_string_lossy()
                    .as_bytes(),
            )
            .unwrap();
            #[cfg(target_os = "emscripten")]
            unsafe {
                mech_sound_load(id as i32, path.as_ptr());
            }
            #[cfg(not(target_os = "emscripten"))]
            unsafe {
                debug_assert_eq!(id, bank.samples.len());
                bank.samples.push(raylib_sys::LoadSound(path.as_ptr()));
            }
        }
        bank
    }
    pub fn play(&self, id: usize, volume: f32, pan: f32, pitch: f32) {
        #[cfg(target_os = "emscripten")]
        unsafe {
            mech_sound_play(id as i32, volume, pan, pitch);
        }
        #[cfg(not(target_os = "emscripten"))]
        if let Some(&s) = self.samples.get(id) {
            unsafe {
                raylib_sys::SetSoundVolume(s, volume);
                raylib_sys::SetSoundPan(s, pan);
                raylib_sys::SetSoundPitch(s, pitch);
                raylib_sys::PlaySound(s);
            }
        }
    }
}
