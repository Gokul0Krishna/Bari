use super::model::BasicInput;
use super::parser::parse_for_epub;
use super::storage::*;
use epub::doc::EpubDoc;
use rfd::FileDialog;
use rusqlite::Connection;
use std::path::{Path, PathBuf};
use uuid::Uuid;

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

pub fn select_folder() -> Option<PathBuf> {
    let mut dialog = FileDialog::new().set_title("Select a Folder");
    let dir = Path::new("/");
    dialog = dialog.set_directory(dir);
    dialog.pick_folder()
}

pub fn prerequisites() -> Connection {
    let conn = db_connect();
    initalize_lib_db(&conn);
    initalize_user_db(&conn);
    return conn;
}

pub fn scan(conn: &Connection, methode: bool) {
    let dir_path: PathBuf = if methode {
        select_folder().expect("no_folder_selected")
    } else {
        Path::new("/").to_path_buf()
    };

    let file_loc = parse_for_epub(&dir_path);
    for i in file_loc {
        append_lib_values(&conn, extract_loc_data(&i));
    }
}
