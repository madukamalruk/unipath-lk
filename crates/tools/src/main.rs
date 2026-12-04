//! Build-time tools. Subcommands arrive with plan step 2.

use std::process::ExitCode;

fn main() -> ExitCode {
    let command = std::env::args().nth(1);
    match command.as_deref() {
        None | Some("help") => {
            println!("{} tools", unipath_core::PRODUCT_NAME);
            println!("Usage: unipath-tools <command>");
            println!("No commands yet.");
            ExitCode::SUCCESS
        }
        Some(other) => {
            eprintln!("unknown command: {other}");
            ExitCode::FAILURE
        }
    }
}
