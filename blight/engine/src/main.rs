use blight_engine::{Ledger, NewOpportunity, Stage};
use std::{env, fs, process::ExitCode};

fn usage() {
    eprintln!(
        "Blight Ledger\n\
         Usage:\n\
           blight-ledger add <opportunity.json> [ledger.jsonl]\n\
           blight-ledger list [ledger.jsonl]\n\
           blight-ledger advance <id> <ACQUIRE|EXTRACT|TRANSFORM|PRESERVE|EXPAND> [ledger.jsonl]\n\
         Default ledger: .blight/opportunities.jsonl"
    );
}

fn parse_stage(value: &str) -> Option<Stage> {
    match value {
        "ACQUIRE" => Some(Stage::Acquire),
        "EXTRACT" => Some(Stage::Extract),
        "TRANSFORM" => Some(Stage::Transform),
        "PRESERVE" => Some(Stage::Preserve),
        "EXPAND" => Some(Stage::Expand),
        _ => None,
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    let Some(command) = args.next() else {
        usage();
        return Err("missing command".into());
    };
    match command.as_str() {
        "add" => {
            let Some(input) = args.next() else {
                usage();
                return Err("missing opportunity JSON path".into());
            };
            let ledger_path = args
                .next()
                .unwrap_or_else(|| ".blight/opportunities.jsonl".into());
            if args.next().is_some() {
                usage();
                return Err("too many arguments".into());
            }
            let input = fs::read_to_string(input)?;
            let draft: NewOpportunity = serde_json::from_str(&input)?;
            let item = draft.into_opportunity()?;
            Ledger::new(ledger_path).insert(item.clone())?;
            println!("inserted {} at {:?}", item.id, item.stage);
        }
        "list" => {
            let ledger_path = args
                .next()
                .unwrap_or_else(|| ".blight/opportunities.jsonl".into());
            if args.next().is_some() {
                usage();
                return Err("too many arguments".into());
            }
            for item in Ledger::new(ledger_path).list()? {
                println!("{}", serde_json::to_string(&item)?);
            }
        }
        "advance" => {
            let Some(id) = args.next() else {
                usage();
                return Err("missing opportunity ID".into());
            };
            let Some(stage) = args.next().and_then(|value| parse_stage(&value)) else {
                usage();
                return Err("invalid or missing stage".into());
            };
            let ledger_path = args
                .next()
                .unwrap_or_else(|| ".blight/opportunities.jsonl".into());
            if args.next().is_some() {
                usage();
                return Err("too many arguments".into());
            }
            let item = Ledger::new(ledger_path).advance(&id, stage)?;
            println!("advanced {} to {:?}", item.id, item.stage);
        }
        _ => {
            usage();
            return Err(format!("unknown command: {command}").into());
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("blight-ledger: {error}");
            ExitCode::FAILURE
        }
    }
}
