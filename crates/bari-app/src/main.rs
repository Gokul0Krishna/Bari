slint::include_modules!();
use bari_core::utils::*;
use std::cell::RefCell;
use std::rc::Rc;

fn main() -> Result<(), slint::PlatformError> {
    let conn = Rc::new(RefCell::new(prerequisites()));
    let app = AppWindow::new()?;
    app.global::<Theme>().set_dark_mode(true);

    let conn_dedicated = Rc::clone(&conn);
    app.on_dedicated_scan(move || {
        let guard = conn_dedicated.borrow();
        scan(&guard, true);
    });

    let conn_general = Rc::clone(&conn);
    app.on_general_scan(move || {
        let guard = conn_general.borrow();
        scan(&guard, false);
    });

    app.on_exit_app(|| {
        std::process::exit(0);
    });

    app.run()
}
