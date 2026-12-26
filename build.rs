fn main() {
    for p in ["web/pre.js", "web/library.js"] {
        println!("cargo:rerun-if-changed={p}")
    }
    println!("cargo:rerun-if-env-changed=GIZLET_RAYLIB_LIB");
    if std::env::var_os("CARGO_FEATURE_GIZLET_OS").is_some() {
        let p = std::env::var("GIZLET_RAYLIB_LIB").expect("Runtime raylib directory required");
        println!("cargo:rustc-link-search=native={p}");
        println!("cargo:rustc-link-lib=dylib=raylib")
    }
}
