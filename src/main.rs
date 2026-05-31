use std::env::args;
use std::fs::read_to_string;

fn fmt(s: &str) -> String {
    let pts: Vec<&str> = s.split("**").collect();
    let mut o1 = String::new();
    for (i, p) in pts.iter().enumerate() {
        if i % 2 == 1 {
            o1.push_str("\x1b[1m");
            o1.push_str(p);
            o1.push_str("\x1b[22m");
        } else {
            o1.push_str(p);
        }
    }
    let pts: Vec<&str> = o1.split('`').collect();
    let mut o2 = String::new();
    for (i, p) in pts.iter().enumerate() {
        if i % 2 == 1 {
            o2.push_str("\x1b[48;5;237m\x1b[38;5;214m ");
            o2.push_str(p);
            o2.push_str(" \x1b[0m");
        } else {
            o2.push_str(p);
        }
    }
    let pts: Vec<&str> = o2.split('*').collect();
    let mut o3 = String::new();
    for (i, p) in pts.iter().enumerate() {
        if i % 2 == 1 {
            o3.push_str("\x1b[3m");
            o3.push_str(p);
            o3.push_str("\x1b[23m");
        } else {
            o3.push_str(p);
        }
    }
    o3
}

fn main() {
    let ags: Vec<String> = args().collect();
    if ags.len() < 2 {
        println!("Usage: mdv <file>");
        return;
    }
    let txt = match read_to_string(&ags[1]) {
        Ok(t) => t,
        Err(_) => {
            println!("Error reading file");
            return;
        }
    };
    let mut icb = false;
    for ln in txt.lines() {
        if ln.starts_with("```") {
            icb = !icb;
            println!("\x1b[90m{}\x1b[0m", "─".repeat(50));
            continue;
        }
        if icb {
            println!("  \x1b[38;5;247m│\x1b[0m \x1b[38;5;250m{}\x1b[0m", ln);
            continue;
        }
        if ln.starts_with("# ") {
            println!("\n\x1b[1;36m{}\x1b[0m", ln[2..].to_uppercase());
            println!("\x1b[1;36m{}\x1b[0m", "═".repeat(ln.len() - 2));
        } else if ln.starts_with("## ") {
            println!("\n\x1b[1;32m{}\x1b[0m", ln[3..]);
            println!("\x1b[32m{}\x1b[0m", "─".repeat(ln.len() - 3));
        } else if ln.starts_with("### ") {
            println!("\n\x1b[1;35m{}\x1b[0m", ln[4..]);
        } else if ln.starts_with("> ") {
            println!("  \x1b[38;5;244m│ \x1b[3m{}\x1b[0m", fmt(&ln[2..]));
        } else if ln.starts_with("- ") {
            println!("  \x1b[33m•\x1b[0m {}", fmt(&ln[2..]));
        } else if ln.starts_with("* ") {
            println!("  \x1b[33m•\x1b[0m {}", fmt(&ln[2..]));
        } else if ln == "---" {
            println!("\x1b[90m{}\x1b[0m", "─".repeat(50));
        } else {
            println!("{}", fmt(ln));
        }
    }
}
