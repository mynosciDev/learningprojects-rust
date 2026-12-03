
fn main() {
    println!("File Explorer in CLI (yes it is simple but good to learn Rust btw)");
    println!("by mynosci");
    let mut file_count = 0;
    let mut directory_count = 0;
    for entry in std::fs::read_dir(".").unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        println!("-----------------------------------");
        if path.is_dir() == true {
            let directory_size = convert(get_directory_size(&path));
            println!("directory path.display: {}", path.display());
            println!("size directory : {}", directory_size);
            directory_count = directory_count + 1;
        } else if path.is_file() == true {
            file_count = file_count + 1;
            println!("-----------------------------------");
            println!("file path.display: {}", path.display());
            let file_size = convert(path.metadata().unwrap().len());
            println!("size file: {}", file_size);
        } else {
            println!("unknwon file type: {}", path.display());
        }
    }

    println!("-----------------------------------");
    println!("Total files: {}", file_count);
    println!("Total directories: {}", directory_count)
}


fn get_directory_size(path: &std::path::Path) -> u64 {
    let mut size = 0;
    for entry in std::fs::read_dir(path).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        if path.is_dir() == true {
            size += get_directory_size(&path);
        } else if path.is_file() == true {
            size += path.metadata().unwrap().len();
        }
    }
    size
}

fn convert(size: u64) -> String {
    let mut size = size as f64;
    let units = ["o", "Ko", "Mo", "Go", "To"];
    let mut unit_index = 0;
    while size >= 1024.0 && unit_index < units.len() - 1 {
        size /= 1024.0;
        unit_index += 1;
    }
    format!("{:.2} {}", size, units[unit_index])
}
