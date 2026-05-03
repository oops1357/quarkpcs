use std::path::{Path, PathBuf};
use std::collections::HashMap;
use walkdir::WalkDir;

#[derive(Debug, Clone)]
pub struct FileEntry {
    pub absolute_path: PathBuf,
    pub relative_path: String,
    pub file_size: u64,
    pub modified: std::time::SystemTime,
    pub is_dir: bool,
}

pub fn scan_directory(root: &Path, exclude_patterns: &[String]) -> Vec<FileEntry> {
    let mut entries = Vec::new();

    for entry in WalkDir::new(root)
        .follow_links(false)
        .into_iter()
        .filter_entry(|e| {
            // Skip hidden files/dirs
            if e.file_name().to_str().map(|s| s.starts_with('.')).unwrap_or(false) {
                return false;
            }
            // Apply exclude patterns
            for pat in exclude_patterns {
                if let Some(path_str) = e.path().to_str() {
                    if glob::Pattern::new(pat).map(|p| p.matches(path_str)).unwrap_or(false) {
                        return false;
                    }
                }
            }
            true
        })
        .filter_map(|e| e.ok())
    {
        if entry.file_type().is_dir() {
            continue;
        }

        let metadata = match entry.metadata() {
            Ok(m) => m,
            Err(_) => continue,
        };

        let relative_path = entry
            .path()
            .strip_prefix(root)
            .unwrap_or(entry.path())
            .to_string_lossy()
            .to_string();

        entries.push(FileEntry {
            absolute_path: entry.path().to_path_buf(),
            relative_path,
            file_size: metadata.len(),
            modified: metadata.modified().unwrap_or(std::time::SystemTime::UNIX_EPOCH),
            is_dir: false,
        });
    }

    entries
}

#[derive(Debug)]
pub struct ScanDiff {
    pub new_files: Vec<FileEntry>,
    pub changed_files: Vec<FileEntry>,
    pub deleted_files: Vec<String>, // relative_paths
    pub unchanged: Vec<String>,
}

pub fn compute_diff(
    scan: &[FileEntry],
    previous: &HashMap<String, BackupFileState>,
) -> ScanDiff {
    let mut new_files = Vec::new();
    let mut changed_files = Vec::new();
    let mut unchanged = Vec::new();
    let mut scanned: HashMap<String, ()> = HashMap::new();

    for entry in scan {
        scanned.insert(entry.relative_path.clone(), ());

        match previous.get(&entry.relative_path) {
            None => {
                new_files.push(entry.clone());
            }
            Some(prev) => {
                if entry.file_size != prev.size
                    || entry.modified > prev.uploaded_at
                {
                    changed_files.push(entry.clone());
                } else {
                    unchanged.push(entry.relative_path.clone());
                }
            }
        }
    }

    let deleted_files: Vec<String> = previous
        .keys()
        .filter(|k| !scanned.contains_key(k.as_str()))
        .cloned()
        .collect();

    ScanDiff {
        new_files,
        changed_files,
        deleted_files,
        unchanged,
    }
}

#[derive(Debug, Clone)]
pub struct BackupFileState {
    pub size: u64,
    pub md5: Option<String>,
    pub uploaded_at: std::time::SystemTime,
}
