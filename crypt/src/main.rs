use std::env;

fn print_help() {
    println!("Crypt - Death Knight mission tracker\n\nUsage:\n  crypt add <mission text>\n  crypt list\n  crypt complete <id>\n  crypt help");
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("help") | None => print_help(),
        Some("add") => {
            if args.len() < 2 {
                eprintln!("Error: provide mission text.");
                std::process::exit(2);
            }
            println!("Mission intake scaffold: {}", args[1..].join(" "));
            println!("Persistence is not implemented yet.");
        }
        Some("list") => println!("Mission ledger scaffold: persistence is not implemented yet."),
        Some("complete") => {
            if args.len() < 2 {
                eprintln!("Error: provide a mission ID.");
                std::process::exit(2);
            }
            println!("Completion scaffold for mission ID {}.", args[1]);
        }
        Some(command) => {
            eprintln!("Unknown command: {command}");
            print_help();
            std::process::exit(2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn help_is_callable() {
        print_help();
    }
}
