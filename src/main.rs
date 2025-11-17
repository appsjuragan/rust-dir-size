use std::fs;
use std::path::{Path, PathBuf};
use std::env;

// Human readable size
fn human_readable(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    const TB: f64 = GB * 1024.0;
    let b = bytes as f64;
    if b >= TB { format!("{:.2} TB", b / TB) }
    else if b >= GB { format!("{:.2} GB", b / GB) }
    else if b >= MB { format!("{:.2} MB", b / MB) }
    else if b >= KB { format!("{:.2} KB", b / KB) }
    else { format!("{} B", bytes) }
}

// Compute size recursively
fn compute_size(path: &Path) -> u64 {
    if path.is_file() {
        return path.metadata().map(|m| m.len()).unwrap_or(0);
    }

    let mut total = 0u64;
    if let Ok(read) = fs::read_dir(path) {
        for entry in read.flatten() {
            total += compute_size(&entry.path());
        }
    }
    total
}

// Collect directory items once to avoid recalculating
fn collect(path: &Path) -> Vec<(PathBuf, u64)> {
    let mut out = Vec::new();

    if let Ok(read) = fs::read_dir(path) {
        for entry in read.flatten() {
            let p = entry.path();
            let s = compute_size(&p);
            out.push((p, s));
        }
    }

    out.sort_by(|a, b| b.1.cmp(&a.1));
    out
}

fn print_tree(
    path: &Path,
    total_root: u64,
    max_depth: usize,
    depth: usize,
    human: bool,
    prefix: String,
) {
    if depth > max_depth { return; }

    let items = collect(path);

    for (idx, (p, size)) in items.iter().enumerate() {
        let is_last = idx == items.len() - 1;

        let pct = if total_root > 0 { (size.clone() as f64 / total_root as f64) * 100.0 } else { 0.0 };
        let bar_len = ((pct / 100.0) * 40.0) as usize;
        let bar = "#".repeat(bar_len) + &"-".repeat(40usize.saturating_sub(bar_len));

        let name = p.file_name().unwrap().to_string_lossy();
        let size_display = if human { human_readable(*size) } else { size.to_string() };

        let branch = if is_last { "└─" } else { "├─" };
        println!(
            "{}{} {:<20} {:>10} ({:>5.1}%) {}",
            prefix,
            branch,
            name,
            size_display,
            pct,
            bar
        );

        if p.is_dir() {
            let new_prefix = if is_last {
                format!("{}   ", prefix)
            } else {
                format!("{}│  ", prefix)
            };
            print_tree(p, total_root, max_depth, depth + 1, human, new_prefix);
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        println!("Usage: {} <path> [--max-depth N] [--human]", args[0]);
        return;
    }

    let path = Path::new(&args[1]);

    let mut max_depth = 5usize;
    let mut human = false;

    let mut i = 2;
    while i < args.len() {
        match args[i].as_str() {
            "--human" => human = true,
            "--max-depth" => {
                if i + 1 < args.len() {
                    max_depth = args[i + 1].parse().unwrap_or(5);
                    i += 1;
                }
            }
            _ => {}
        }
        i += 1;
    }

    let total_root = compute_size(path);

    println!("{} ({})", path.display(), if human { human_readable(total_root) } else { total_root.to_string() });
    print_tree(path, total_root, max_depth, 1, human, String::new());
}
