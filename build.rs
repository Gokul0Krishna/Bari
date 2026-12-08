fn main() {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let ui_file = std::path::Path::new(&manifest_dir)
        .join("../../ui/app-window.slint");
    slint_build::compile(ui_file).unwrap();
}