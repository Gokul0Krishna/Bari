use rusqlite::Connection;
use std::fs::create_dir_all;
use std::path::Path;
// struct basic {
//     id: i32,
//     loc: String,
//     name: String,
//     page_no: i32,
// }

pub fn db_connect() -> Connection {
    let db_path = Path::new("database/appdata.db");
    create_dir_all(db_path.parent().expect("no_parent of the path exits"))
        .expect("failed to create dir");
    let conn = Connection::open(db_path).expect("falild to make a connection");
    conn
}

pub fn initalize_db(conn: Connection) {
    //  creats a database and the destination folder or does nothing if they already exists
    conn.execute(
        "CREATE TABLE IF NOT EXISTS basic (
                id INTEGER PRIMARY KEY,
                loc TEXT NOT NULL,
                name TEXT NOT NULL,
                page_no INTEGER
            )",
        (),
    )
    .expect("falild to create basic table");
    conn.execute(
        "CREATE TABLE IF NOT EXISTS user (
                folder_loc TEXT NOT NULL,
                )",
        (),
    )
    .expect("falild to create the table");
}

pub fn disp_db(conn: Connection) {
    let res = conn
        .prepare("SELECT * FROM basic;")
        .expect("falild to display basic table");
    println!("{:?}", res);
}
