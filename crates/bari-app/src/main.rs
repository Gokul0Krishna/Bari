slint::include_modules!();
// use bari_core::storage::initalize_db;
use bari_core::parser::scan_for_epub;
// fn prerequisites() {
//     initalize_db();
// }
fn main() {
    // prerequisites();
    scan_for_epub();
}
