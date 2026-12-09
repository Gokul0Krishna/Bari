use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

pub fn scan_for_epub(mut dir_path: &Path)->Vec<PathBuf> {
    let mut matches = Vec::new();
    if dir_path.is_dir() == false{
        println!("this has been entered");
        dir_path = Path::new("/home")
    }   
    for entry in WalkDir::new(dir_path).into_iter().filter_map(Result::ok) {
        if entry.file_type().is_file()
            && entry
                .path()
                .extension()
                .and_then(OsStr::to_str)
                .is_some_and(|ext| ext.eq_ignore_ascii_case("epub"))
        {
            matches.push(entry.into_path());
        }
    }

    matches
}

