//! Az alkalmazásikon beágyazása a Windows exébe (Intéző, parancsikonok).

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/icon.ico");

    // A célplatform számít, nem a gazdagép: Linuxról is Windowsra fordítunk.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        winresource::WindowsResource::new()
            .set_icon("assets/icon.ico")
            .compile()
            .expect("nem sikerült beágyazni az alkalmazásikont");
    }
}
