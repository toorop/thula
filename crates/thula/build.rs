//! What the systems want in the file of the program.

fn main() {
    const ICON: &str = "../thula-window/icons/app.ico";
    println!("cargo::rerun-if-changed={ICON}");
    let system = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if system == "macos" {
        // The library of the microphone can also record what the computer plays, which came with
        // macOS 14.2. Thula does not: without this, it would not even start on an older one.
        println!("cargo::rustc-link-arg-bins=-Wl,-weak_framework,CoreAudio");
    }
    // Where the package puts the libraries of the engine.
    if system == "linux" && std::env::var_os("CARGO_FEATURE_PORTABLE").is_some() {
        println!("cargo::rustc-link-arg-bins=-Wl,-rpath,$ORIGIN/../lib/thula");
    }
    // Windows reads the icon and the name of a program there.
    if system == "windows" {
        winresource::WindowsResource::new()
            .set_icon(ICON)
            // What the Task Manager and the list of startup programs show.
            .set("FileDescription", "Thula")
            .set("ProductName", "Thula")
            .compile()
            .expect("the icon goes into the program");
    }
}
