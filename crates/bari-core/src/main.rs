// use bari_core::parser::parse_for_epub;
// use std::path::Path;
use bari_core::storage;
fn main() {
    // let dp = Path::new("/home/gokul");
    let conn = storage::db_connect();
    storage::disp_db(conn);
}
