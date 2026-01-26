use clap::Parser;
use colored::*;
use humansize::{format_size, BINARY};
use std::fs;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(author, version, about = "A simple and fast directory size analyzer", long_about = None)]
struct Args {
    /// Path to analyze
    #[arg(default_value = ".")]
    path: PathBuf,

    /// Maximum depth to display
    #[arg(short, long, default_value_t = 3)]
    max_depth: usize,

    /// Display sizes in bytes instead of human-readable format
    #[arg(short = 'b', long)]
    bytes: bool,
}

struct Node {
    name: String,
    size: u64,
    is_dir: bool,
    children: Vec<Node>,
}

impl Node {
    fn build(path: PathBuf) -> Self {
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.to_string_lossy().into_owned());

        let metadata = fs::metadata(&path);
        let is_dir = metadata.as_ref().map(|m| m.is_dir()).unwrap_or(false);

        let mut children = Vec::new();
        let mut total_size = 0;

        if is_dir {
            if let Ok(entries) = fs::read_dir(&path) {
                for entry in entries.flatten() {
                    let child = Node::build(entry.path());
                    total_size += child.size;
                    children.push(child);
                }
            }
            // Sort children by size descending
            children.sort_by(|a, b| b.size.cmp(&a.size));
        } else {
            total_size = metadata.map(|m| m.len()).unwrap_or(0);
        }

        Node {
            name,
            size: total_size,
            is_dir,
            children,
        }
    }

    fn print(&self, total_root: u64, max_depth: usize, current_depth: usize, prefix: &str, is_last: bool, is_root: bool, is_human: bool) {
        if current_depth > max_depth {
            return;
        }

        let pct = if total_root > 0 {
            (self.size as f64 / total_root as f64) * 100.0
        } else {
            0.0
        };

        let bar_len = ((pct / 100.0) * 20.0) as usize;
        let bar = "█".repeat(bar_len).bright_blue().to_string()
            + &"░".repeat(20usize.saturating_sub(bar_len)).dimmed().to_string();

        let size_str = if is_human {
            format_size(self.size, BINARY)
        } else {
            format!("{} B", self.size)
        };

        let name_display = if self.is_dir {
            self.name.bold().blue()
        } else {
            self.name.normal()
        };

        let branch = if is_root {
            ""
        } else if is_last {
            "└── "
        } else {
            "├── "
        };

        println!(
            "{}{}{:<20} {:>10} [{}] {}%",
            prefix,
            branch,
            name_display,
            size_str.green(),
            bar,
            format!("{:>5.1}", pct).yellow()
        );

        if current_depth < max_depth {
            let child_count = self.children.len();

            // We need to manage the String lifetime if we use format!
            let next_prefix = if is_root {
                String::new()
            } else {
                format!("{}{}", prefix, if is_last { "    " } else { "│   " })
            };

            for (i, child) in self.children.iter().enumerate() {
                child.print(
                    total_root,
                    max_depth,
                    current_depth + 1,
                    &next_prefix,
                    i == child_count - 1,
                    false,
                    is_human
                );
            }
        }
    }
}

fn main() {
    let args = Args::parse();

    if !args.path.exists() {
        eprintln!("{}: Path does not exist: {:?}", "Error".red().bold(), args.path);
        std::process::exit(1);
    }

    println!(
        "{} {}\n",
        "Analyzing:".bold().cyan(),
        args.path.display().to_string().underline()
    );

    let root = Node::build(args.path);
    root.print(root.size, args.max_depth, 0, "", true, true, !args.bytes);

    println!(
        "\n{} {}",
        "Total size:".bold().cyan(),
        if args.bytes {
            format!("{} B", root.size).green()
        } else {
            format_size(root.size, BINARY).green()
        }
    );
}
