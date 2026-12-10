// use bari_core::parser::parse_for_epub;
use std::path::Path;
// use bari_core::storage;
use bari_core::utils::extract_loc_data;
fn main() {
    // let dp = Path::new("/home/gokul");
    // let a = parse_for_epub(dp);
    // println!("{:?}",a);
    let temp_path = Path::new("/home/gokul/Downloads/readfeed/pg80001-images-3.epub");
    extract_loc_data(temp_path);
}
