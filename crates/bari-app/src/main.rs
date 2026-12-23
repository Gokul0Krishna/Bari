slint::include_modules!();
use std::path::PathBuf;
use bari_core::utils::select_folder;

fn main() -> Result<(), slint::PlatformError> {
    let app = AppWindow::new()?;
    app.global::<Theme>().set_dark_mode(true);

    app.on_dedicated_scan(|current_path: &mut Option<PathBuf>|{
        let initial = current_path.clone();
        if let Some(selected_folder) = select_folder(initial) {
            println!("Selected folder: {}", selected_folder.display());
            *current_path = Some(selected_folder);
        } else {
            println!("Folder selection cancelled");
        }
        
    });

    app.on_general_scan(||{});

    app.run()
}