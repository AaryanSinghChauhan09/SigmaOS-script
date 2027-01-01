#![forbid(unsafe_code)]
//! script — sigmaos-dpkg-query sibling: typescript session recorder.

use sigmaos_script as s;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match s::parse_args(&args) {
        Err(msg) => {
            if msg == s::USAGE {
                print!("{msg}");
                return ExitCode::SUCCESS;
            }
            eprintln!("script: {msg}");
            ExitCode::from(1)
        }
        Ok(opts) => match s::run(&opts) {
            Ok(code) => ExitCode::from(code.min(255) as u8),
            Err(e) => {
                eprintln!("script: {e}");
                ExitCode::from(1)
            }
        },
    }
}
