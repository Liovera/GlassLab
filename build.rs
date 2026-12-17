// Tells the build scripts of crates that use this one where ui/aero.slint is: they read it as DEP_GLASS_LAB_UI
fn main() {
    let ui = std::path::Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("ui").join("aero.slint");
    println!("cargo:ui={}", ui.display());
    println!("cargo:rerun-if-changed=build.rs");
}
