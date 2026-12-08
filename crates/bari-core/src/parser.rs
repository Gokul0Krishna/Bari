use scan_dir::ScanDir;

fn scan_for_epub(){
    // this scan the device for .epub files
    ScanDir::dirs().read(".", |iter| {
    for (entry, name) in iter {
        println!("File {:?} has full path {:?}", name, entry.path());
        }
    }).unwrap()
}