fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut r = winresource::WindowsResource::new();
        r.set_windres_path("x86_64-w64-mingw32-windres").set_ar_path("x86_64-w64-mingw32-ar").set_icon("assets/icon.ico").set("ProductName", "Phoenix VR").set("FileDescription", "Phoenix VR");
        r.compile().expect("resources");
    }
    println!("cargo:rerun-if-changed=ui");
    println!("cargo:rerun-if-changed=assets");
}
