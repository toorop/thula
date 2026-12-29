//! Windows reads the icon and the name of a program inside its file.

fn main() {
    const ICON: &str = "../thula-window/icons/app.ico";
    println!("cargo::rerun-if-changed={ICON}");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        winresource::WindowsResource::new()
            .set_icon(ICON)
            // What the Task Manager and the list of startup programs show.
            .set("FileDescription", "Thula")
            .set("ProductName", "Thula")
            .compile()
            .expect("the icon goes into the program");
    }
}
