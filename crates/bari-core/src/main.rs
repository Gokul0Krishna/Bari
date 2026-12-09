use bari_core::parser::scan_for_epub;
use std::path::Path;
fn main() {
    let dp = Path::new("~/Downloads");
    let temp = scan_for_epub(dp);
    for i in temp {
        println!("{:?}", i);
    }
}
