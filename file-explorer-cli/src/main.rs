
fn main() {
    println!("File Explorer in CLI (yes it is simple but good to learn Rust btw)");
    println!("by mynosci");
    //println!("Test: {}", test);
    for entry in std::fs::read_dir(".").unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        if path.is_dir() == true {
            println!("directory path.display: {}", path.display());
            println!("size directory : {}", path.metadata().unwrap().len());
        } else {
            println!("another path.display: {}", path.display());
            println!("size file: {}", path.metadata().unwrap().len());
        }
    }
}
