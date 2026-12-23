//! Windows: puts assets/icon.ico into the .exe, for Explorer, shortcuts and the taskbar.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/icon.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        // Without a resource compiler (Windows SDK or windres) the program still builds, only without the file icon.
        if let Err(e) = winresource::WindowsResource::new().set_icon("assets/icon.ico").compile() {
            println!("cargo:warning=the program icon was not added: {e}");
        }
    }
}
