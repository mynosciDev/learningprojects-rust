use log::warn;

fn main() {
    println!("File Explorer in CLI (yes it is simple but good to learn Rust btw)");
    println!("by mynosci");
    let mut file_count = 0;
    for entry in std::fs::read_dir(".").unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        if path.is_dir() == true {
            println!("directory path.display: {}", path.display());
            println!("size directory : {}", path.metadata().unwrap().len());
        } else if path.is_file() == true {
            file_count = file_count + 1;
            println!("another path.display: {}", path.display());
            println!("size file: {} o", path.metadata().unwrap().len());
        } else {
            println!("unknwon file type: {}", path.display());
        }
    }
    println!("Total files: {}", file_count);
}
