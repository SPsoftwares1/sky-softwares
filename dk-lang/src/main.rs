use std::{env, fs, process::ExitCode};
use dk_lang::parse;

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let path = match args.next() {
        Some(path) if args.next().is_none() => path,
        _ => {
            eprintln!("Usage: dkl <campaign.dk>");
            return ExitCode::from(2);
        }
    };

    let source = match fs::read_to_string(&path) {
        Ok(source) => source,
        Err(error) => {
            eprintln!("dkl: cannot read '{path}': {error}");
            return ExitCode::FAILURE;
        }
    };

    match parse(&source) {
        Ok(campaign) => {
            println!("Campaign: {}", campaign.name);
            println!("Missions: {}", campaign.missions.len());
            for mission in campaign.missions {
                println!(
                    "  [{}/5] {} -> {} (requires: {})",
                    mission.priority, mission.name, mission.engine, mission.requires
                );
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("dkl: {path}:{error}");
            ExitCode::FAILURE
        }
    }
}
