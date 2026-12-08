slint::include_modules!();
use bari_core::storage::initalize_db;
fn prerequisites() {
    initalize_db();
}
fn main() {
    prerequisites();
}
