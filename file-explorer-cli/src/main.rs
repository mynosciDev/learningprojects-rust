use std::fs::{DirEntry, FileType};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Eq)]
enum EntryType {
    File,
    Directory,
    Symlink,
    Unknown,
}

impl EntryType {
    fn label(&self) -> &'static str {
        match self {
            EntryType::File => "File",
            EntryType::Directory => "Folder",
            EntryType::Symlink => "Symlink",
            EntryType::Unknown => "Unknown",
        }
    }
}

struct FileEntry {
    path: PathBuf,
    size: u64,
    entry_type: EntryType,
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if let Some(custom_path) = args.get(1) {
        println!("Using custom path: {}", custom_path);
        if let Err(e) = std::env::set_current_dir(custom_path) {
            eprintln!("Cannot change directory to {}: {}", custom_path, e);
            return;
        }
    }
    println!("File Explorer in CLI (yes it is simple but good to learn Rust btw)");
    println!("by mynosci");

    let read_dir = match std::fs::read_dir(".") {
        Ok(read_dir) => read_dir,
        Err(e) => {
            eprintln!("Cannot read current directory: {}", e);
            return;
        }
    };

    let mut entries: Vec<FileEntry> = Vec::new();
    for entry in read_dir {
        match entry {
            Ok(entry) => entries.push(build_file_entry(&entry)),
            Err(e) => eprintln!("Cannot read entry: {}", e),
        }
    }

    entries.sort_by_key(|e| e.size);

    let mut space_used: u64 = 0;
    for file_entry in &entries {
        space_used = space_used.saturating_add(file_entry.size);
        println!("-----------------------------------");
        println!(
            " {} : {}",
            file_entry.entry_type.label(),
            file_entry.path.display()
        );
        println!(" Size : {}", convert(file_entry.size));
    }

    println!("-----------------------------------");
    println!("Total files: {}", count_type(&entries, EntryType::File));
    println!(
        "Total directories: {}",
        count_type(&entries, EntryType::Directory)
    );
    println!(
        "Total symlinks: {}",
        count_type(&entries, EntryType::Symlink)
    );
    println!(
        "Total unknown: {}",
        count_type(&entries, EntryType::Unknown)
    );

    let total = fs2::total_space(".").unwrap_or(0);
    let percent = if total > 0 {
        space_used as f64 / total as f64 * 100.0
    } else {
        0.0
    };
    println!(
        "Space used by files: {} ({:.2}%)",
        convert(space_used),
        percent
    );

    match available_space(".") {
        Ok(space) => println!("Space left on disk: {}", convert(space)),
        Err(e) => eprintln!("Unable to read space left: {}", e),
    }
}

fn build_file_entry(entry: &DirEntry) -> FileEntry {
    let path = entry.path();
    let file_type: FileType = match entry.file_type() {
        Ok(file_type) => file_type,
        Err(e) => {
            eprintln!("Cannot read type of {}: {}", path.display(), e);
            return FileEntry {
                path,
                size: 0,
                entry_type: EntryType::Unknown,
            };
        }
    };

    if file_type.is_symlink() {
        let size = entry_size(entry);
        FileEntry {
            path,
            size,
            entry_type: EntryType::Symlink,
        }
    } else if file_type.is_dir() {
        let size = get_directory_size(&path);
        FileEntry {
            path,
            size,
            entry_type: EntryType::Directory,
        }
    } else if file_type.is_file() {
        let size = entry_size(entry);
        FileEntry {
            path,
            size,
            entry_type: EntryType::File,
        }
    } else {
        FileEntry {
            path,
            size: 0,
            entry_type: EntryType::Unknown,
        }
    }
}

fn count_type(entries: &[FileEntry], entry_type: EntryType) -> usize {
    entries
        .iter()
        .filter(|e| e.entry_type == entry_type)
        .count()
}

fn available_space(path: &str) -> std::io::Result<u64> {
    fs2::available_space(path)
}

fn entry_size(entry: &DirEntry) -> u64 {
    match entry.metadata() {
        Ok(metadata) => metadata.len(),
        Err(e) => {
            eprintln!("Cannot read metadata of {}: {}", entry.path().display(), e);
            0
        }
    }
}

fn get_directory_size(path: &Path) -> u64 {
    let read_dir = match std::fs::read_dir(path) {
        Ok(read_dir) => read_dir,
        Err(error) => {
            eprintln!("Cannot access {}: {}", path.display(), error);
            return 0;
        }
    };

    let mut size: u64 = 0;
    for entry in read_dir {
        let entry = match entry {
            Ok(entry) => entry,
            Err(e) => {
                eprintln!("Cannot read entry in {}: {}", path.display(), e);
                continue;
            }
        };
        let entry_path = entry.path();
        let file_type = match entry.file_type() {
            Ok(file_type) => file_type,
            Err(e) => {
                eprintln!("Cannot read type of {}: {}", entry_path.display(), e);
                continue;
            }
        };
        if file_type.is_dir() {
            size = size.saturating_add(get_directory_size(&entry_path));
        } else if file_type.is_file() || file_type.is_symlink() {
            size = size.saturating_add(entry_size(&entry));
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
