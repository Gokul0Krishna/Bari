use super::model::BasicInput;
use epub::doc::EpubDoc;
use std::path::{Path,PathBuf};
use uuid::Uuid;
use rfd::FileDialog;
use super::parser::parse_for_epub;
use super::storage::*;
use rusqlite::Connection;

pub fn extract_loc_data(path: &Path) -> BasicInput {
    let doc = EpubDoc::new(path).expect("couldn't open the file");
    let gloc = path.to_str().expect("failed to convert to string");
    let gname = doc.mdata("title").unwrap();
    let input = BasicInput {
        id: Uuid::new_v4().to_string(),
        loc: gloc.to_string(),
        name: gname.value.clone(),
        page_no: 1,
    };
    return input;
}

pub fn select_folder(starting_dir: Option<PathBuf>) -> Option<PathBuf> {
    let mut dialog = FileDialog::new()
        .set_title("Select a Folder");

    if let Some(dir) = starting_dir {
        dialog = dialog.set_directory(dir);
    }

    dialog.pick_folder()
}


pub fn prerequisites(){
    let conn = db_connect();
    initalize_lib_db(&conn);
    initalize_user_db(&conn);
    conn;
}

pub fn scan(conn:Connection ,methode: bool){
    let dir_path = Path::new("/");    
    let  file_loc = parse_for_epub(dir_path);
    for i in file_loc{
        append_lib_values(&conn,extract_loc_data(&i));
    }
}