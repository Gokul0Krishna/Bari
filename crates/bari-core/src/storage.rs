use rusqlite::{Connnection, Result, parmas};

struct Basic {
    id: i32,
    loc: String,
    name: String,
    page_no: i32,
}

fn create(){
    let conn = Connection::open_in_memory()?;

    conn.execute(
        "CREATE TABLE person (
            id   INTEGER PRIMARY KEY,
            loc TEXT NOT NULL,
            name TEXT NOT NULL,
            page_no INTEGER,
        )",
        (), 
    )?;
}

