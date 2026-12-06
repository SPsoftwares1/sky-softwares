use dk_agent_runtime::Journal;
use std::{env, process::ExitCode};

fn usage() {
    eprintln!("Necropolis agent journal verifier\n\nUsage:\n  dk-agent verify <journal.jsonl>\n  dk-agent help");
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.as_slice() {
        [command, path] if command == "verify" => match Journal::open(path) {
            Ok(journal) => {
                println!("verified {} journal records", journal.records().len());
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("journal verification failed: {error}");
                ExitCode::FAILURE
            }
        },
        [command] if command == "help" => {
            usage();
            ExitCode::SUCCESS
        }
        _ => {
            usage();
            ExitCode::from(2)
        }
    }
}
