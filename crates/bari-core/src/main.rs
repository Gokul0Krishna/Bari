// use bari_core::parser::parse_for_epub;
use std::path::{Path, PathBuf};
// use bari_core::storage;
// use bari_core::utils::extract_loc_data;
use bari_core::utils::select_folder;

// fn on_browse_button_clicked(current_path: &mut Option<PathBuf>) {
//     let initial = current_path.clone();
//     if let Some(selected_folder) = select_folder(initial) {
//         println!("Selected folder: {}", selected_folder.display());
//         *current_path = Some(selected_folder);
//     } else {
//         println!("Folder selection cancelled");
//     }
// }

fn main() {
    // let dp = Path::new("/home/gokul");
    // let a = parse_for_epub(dp);
    // println!("{:?}",a);
    // let temp_path = Path::new("/home/gokul/Downloads/readfeed/pg80001-images-3.epub");
    // extract_loc_data(temp_path);
    let folder = select_folder(Some(Path::new("/").to_path_buf()));
    select_folder(folder);
}


