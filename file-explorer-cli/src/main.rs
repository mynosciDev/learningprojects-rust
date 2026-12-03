use fs2::total_space;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).is_some() {
        println!("Using custom path: {}", args[1]);
        std::env::set_current_dir(&args[1]).unwrap();

    }
    println!("File Explorer in CLI (yes it is simple but good to learn Rust btw)");
    println!("by mynosci");
    let mut file_count = 0;
    let mut directory_count = 0;
    let mut space_used = 0;
    for entry in std::fs::read_dir(".").unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        println!("-----------------------------------");
        if path.is_dir() == true {
            let directory_size = convert(get_directory_size(&path));
            space_used += directory_size.parse::<u64>().unwrap_or(0);
            println!(" Folder : {}", path.display());
            println!(" Size : {}", directory_size);
            directory_count = directory_count + 1;
        } else if path.is_file() == true {
            file_count = file_count + 1;
            space_used = space_used + path.metadata().unwrap().len();
            println!("-----------------------------------");
            println!(" File name : {}", path.display());
            let file_size = convert(path.metadata().unwrap().len());
            println!(" Size : {}", file_size);
        } else {
            println!("unknwon file type: {}", path.display());
        }
    }

    println!("-----------------------------------");
    println!("Total files: {}", file_count);
    println!("Total directories: {}", directory_count);
    let total = fs2::total_space(".").unwrap_or(0);
    let percent = if total > 0 { space_used as f64 / total as f64 * 100.0 } else { 0.0 };
    println!("Space used by files: {} ({}%)", convert(space_used), percent);
    match available_space(".") {
        Ok(space) => println!("Space left on disk: {}", convert(space)),
        Err(e) => eprintln!("Unable to read space left: {}", e),
    }
}

fn available_space(path: &str) -> std::io::Result<u64> {
    fs2::available_space(path)
}
fn get_directory_size(path: &std::path::Path) -> u64 {
    let entries = match std::fs::read_dir(path) {
        Ok(entries) => entries,
        Err(error) => {
            eprintln!("Cannot access {}: {}", path.display(), error);
            return 0;
        }
    };
    let mut size = 0;
    for entry in entries {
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
