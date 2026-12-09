slint::include_modules!();
use bari_core::storage::initalize_db;
// use bari_core::parser::scan_for_epub;
fn prerequisites() {
    initalize_db();
}

fn main() -> Result<(), slint::PlatformError> {
    prerequisites();

    let app = AppWindow::new()?;
    app.global::<Theme>().set_dark_mode(true);

    app.on_scan_clicked(|| {
        // let _ = scan_for_epub();
    });
    app.app.run()
}
