slint::include_modules!();


fn main() -> Result<(), slint::PlatformError> {
    let app = AppWindow::new()?;
    app.global::<Theme>().set_dark_mode(true);

    app.on_dedicated_scan(||{});

    app.on_general_scan(||{});

    app.run()
}