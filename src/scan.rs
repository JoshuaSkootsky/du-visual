use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::Arc;
use walkdir::WalkDir;

#[derive(Debug, Clone)]
pub struct Entry {
    pub path: PathBuf,
    pub name: String,
    pub size: u64,
    pub is_dir: bool,
    pub children: Vec<Entry>,
    pub depth: usize,
}

pub struct Scanner {
    root: PathBuf,
    max_depth: usize,
    total_size: Arc<AtomicU64>,
    entries_scanned: Arc<AtomicUsize>,
}

impl Scanner {
    pub fn new(root: PathBuf, max_depth: usize) -> Self {
        Self {
            root,
            max_depth,
            total_size: Arc::new(AtomicU64::new(0)),
            entries_scanned: Arc::new(AtomicUsize::new(0)),
        }
    }

    pub fn scan(&self) -> Vec<Entry> {
        let mut results: Vec<Entry> = Vec::new();

        for entry in WalkDir::new(&self.root)
            .max_depth(self.max_depth)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            let path = entry.path().to_path_buf();
            let metadata = entry.metadata().ok();
            let size = metadata.as_ref().map(|m| m.len()).unwrap_or(0);
            let is_dir = entry.file_type().is_dir();

            self.total_size.fetch_add(size, Ordering::SeqCst);
            self.entries_scanned.fetch_add(1, Ordering::SeqCst);

            let name = path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| path.to_string_lossy().to_string());

            let depth = path
                .strip_prefix(&self.root)
                .ok()
                .and_then(|p| {
                    let count = p.components().count();
                    if count == 0 { None } else { Some(count.saturating_sub(1)) }
                })
                .unwrap_or(0);

            results.push(Entry {
                path,
                name,
                size,
                is_dir,
                children: Vec::new(),
                depth,
            });
        }

        results
    }

    pub fn get_total_size(&self) -> u64 {
        self.total_size.load(Ordering::SeqCst)
    }
}

impl Entry {
    pub fn calculate_size(&self) -> u64 {
        if !self.is_dir {
            return self.size;
        }
        let mut total = self.size;
        for child in &self.children {
            total += child.calculate_size();
        }
        total
    }
}

pub fn format_size(size: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    const GB: u64 = MB * 1024;
    const TB: u64 = GB * 1024;

    if size >= TB {
        format!("{:>.2}TB", size as f64 / TB as f64)
    } else if size >= GB {
        format!("{:>.2}GB", size as f64 / GB as f64)
    } else if size >= MB {
        format!("{:>.2}MB", size as f64 / MB as f64)
    } else if size >= KB {
        format!("{:>.2}KB", size as f64 / KB as f64)
    } else {
        format!("{:>.0}B", size as f64)
    }
}