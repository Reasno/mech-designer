use mech_designer::garage::Garage;
use std::path::PathBuf;
#[cfg(target_os = "macos")]
pub mod macos {
    use std::ffi::c_void;

    unsafe extern "C" {
        fn glfwInitHint(hint: i32, value: i32);
        fn mech_begin_activity() -> *mut c_void;
        fn mech_end_activity(token: *mut c_void);
        pub fn mech_order_window_back(window: *mut c_void);
        pub fn mech_window_occluded(window: *mut c_void) -> bool;
    }

    pub struct BackgroundActivity(*mut c_void);

    impl BackgroundActivity {
        pub fn begin() -> Self {
            unsafe {
                // GLFW_COCOA_MENUBAR: leave the foreground application's menu in place.
                glfwInitHint(0x0005_1002, 0);
                Self(mech_begin_activity())
            }
        }
    }

    impl Drop for BackgroundActivity {
        fn drop(&mut self) {
            unsafe { mech_end_activity(self.0) }
        }
    }
}
pub fn root() -> PathBuf {
    if cfg!(target_os = "emscripten") {
        return "/assets".into();
    }
    if let Some(p) = std::env::var_os("GIZLET_APP_DIR") {
        return PathBuf::from(p).join("assets");
    }
    if let Ok(ex) = std::env::current_exe() {
        if let Some(p) = ex.parent().and_then(|q| q.parent()) {
            if p.join("manifest.json").is_file() {
                return p.join("assets");
            }
        }
    }
    "assets".into()
}
#[cfg(not(target_os = "emscripten"))]
fn folder() -> PathBuf {
    std::env::var_os("GIZLET_SAVE_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            std::env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_else(std::env::temp_dir)
                .join(".local/share/mech-designer")
        })
}
#[cfg(not(target_os = "emscripten"))]
pub fn load() -> Garage {
    ["designs.json", "designs.backup.json"]
        .iter()
        .find_map(|p| Garage::parse(&std::fs::read_to_string(folder().join(p)).ok()?))
        .unwrap_or_default()
}
#[cfg(not(target_os = "emscripten"))]
pub fn save(g: &Garage) -> Result<(), String> {
    let dir = folder();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let body = serde_json::to_vec(g).map_err(|e| e.to_string())?;
    let path = dir.join("designs.json");
    let tmp = dir.join("designs.new");
    std::fs::write(&tmp, body).map_err(|e| e.to_string())?;
    if let Ok(s) = std::fs::read_to_string(&path) {
        if Garage::parse(&s).is_some() {
            std::fs::write(dir.join("backup.new"), s)
                .and_then(|_| {
                    std::fs::rename(dir.join("backup.new"), dir.join("designs.backup.json"))
                })
                .map_err(|e| e.to_string())?
        }
    }
    std::fs::rename(tmp, path).map_err(|e| e.to_string())
}
#[cfg(target_os = "emscripten")]
unsafe extern "C" {
    fn mech_load(backup: i32) -> *mut std::ffi::c_char;
    fn mech_free(s: *mut std::ffi::c_char);
    fn mech_save(s: *const std::ffi::c_char, keep: i32) -> i32;
    pub fn mech_active() -> i32;
    pub fn mech_observe(s: *const std::ffi::c_char);
    pub fn mech_dimension(axis: i32) -> i32;
}
#[cfg(target_os = "emscripten")]
fn read(i: i32) -> Option<Garage> {
    unsafe {
        let p = mech_load(i);
        if p.is_null() {
            return None;
        }
        let s = std::ffi::CStr::from_ptr(p)
            .to_str()
            .ok()
            .and_then(Garage::parse);
        mech_free(p);
        s
    }
}
#[cfg(target_os = "emscripten")]
pub fn load() -> Garage {
    read(0).or_else(|| read(1)).unwrap_or_default()
}
#[cfg(target_os = "emscripten")]
pub fn save(g: &Garage) -> Result<(), String> {
    let s = std::ffi::CString::new(serde_json::to_string(g).unwrap()).unwrap();
    if unsafe { mech_save(s.as_ptr(), i32::from(read(0).is_some())) } == 1 {
        Ok(())
    } else {
        Err("存储不可用".into())
    }
}
