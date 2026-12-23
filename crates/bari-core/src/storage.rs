use super::model::BasicInput;
use rusqlite::Connection;
use std::fs::create_dir_all;
use std::path::Path;

pub fn db_connect() -> Connection {
    // connects to a database and creats the db file if the file no longer exist
    let db_path = Path::new("database/appdata.db");
    create_dir_all(db_path.parent().expect("no_parent of the path exits"))
        .expect("failed to create dir");
    let conn = Connection::open(db_path).expect("falild to make a connection");
    conn
}

pub fn initalize_lib_db(conn: &Connection) {
    //  creats a database for books_database or does nothing if they already exists
    conn.execute(
        "CREATE TABLE IF NOT EXISTS LIB (
                id TEXT PRIMARY KEY,
                loc TEXT NOT NULL,
                name TEXT NOT NULL,
                page_no INTEGER
            )",
        (),
    )
    .expect("falild to create basic table");
}

pub fn initalize_user_db(conn: &Connection) {
    //  creats a database for user info or does nothing if they already exists
    conn.execute(
        "CREATE TABLE IF NOT EXISTS USER (
                file_path TEXT,
            )",
        (),
    )
    .expect("falild to create basic table");
}


pub fn append_lib_values(conn: &Connection, input: BasicInput) {
    // appends vaues to the books database  
    conn.execute(
        "insert into LIB values (?1,?2,?3,?4);",
        (&input.id, &input.loc, &input.name, &input.page_no),
    )
    .expect("failed to insert values");
}


pub fn disp_db(conn: &Connection) {
    // shows values in the table
    let res = conn
        .prepare("SELECT * FROM basic;")
        .expect("falild to display basic table");
    println!("{:?}", res);
}
