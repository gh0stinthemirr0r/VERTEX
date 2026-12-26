//! Writes the contract as TypeScript, or checks that the file is current.
//!
//! `cargo run -p vertex-core --example contract -- [--check] [file]`
#![allow(clippy::unwrap_used, clippy::panic)]

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let check = args.iter().any(|a| a == "--check");
    let file = args.iter().find(|a| !a.starts_with("--")).map_or("ui/src/lib/contract.ts", String::as_str);
    let text = match vertex_core::contract::typescript() {
        Ok(t) => t,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    };
    let old = std::fs::read_to_string(file).unwrap_or_default().replace("\r\n", "\n");
    if check {
        if old != text {
            eprintln!("{file} is out of date. Run: cargo run -p vertex-core --example contract");
            std::process::exit(1);
        }
        println!("{file} is current");
    } else if old != text {
        std::fs::write(file, text).unwrap();
        println!("{file} written");
    }
}
