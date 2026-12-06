use dread_formal_verification::Lean4Device;
use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut args = std::env::args_os().skip(1);
    let project = match args.next() {
        Some(value) => PathBuf::from(value),
        None => {
            eprintln!("usage: lean4-verify <lean-project-root> <source.lean>");
            return ExitCode::from(2);
        }
    };
    let source = match args.next() {
        Some(value) => PathBuf::from(value),
        None => {
            eprintln!("usage: lean4-verify <lean-project-root> <source.lean>");
            return ExitCode::from(2);
        }
    };
    if args.next().is_some() {
        eprintln!("unexpected extra arguments");
        return ExitCode::from(2);
    }
    let device = match Lean4Device::new(project) {
        Ok(device) => device,
        Err(error) => {
            eprintln!("VERIFICATION CONFIGURATION ERROR: {error}");
            return ExitCode::FAILURE;
        }
    };
    match device.verify_file(source) {
        Ok(report) => {
            println!("KERNEL ACCEPTED: {}", report.source().display());
            println!("SOURCE SHA-256: {}", report.source_sha256());
            println!("LEAN TOOLCHAIN: {}", report.lean_toolchain());
            if report.stdout_truncated() {
                eprintln!("WARNING: Lean stdout exceeded the 1 MiB capture limit");
            }
            if report.stderr_truncated() {
                eprintln!("WARNING: Lean stderr exceeded the 1 MiB capture limit");
            }
            if !report.stdout().is_empty() {
                print!("{}", report.stdout());
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("FORMAL VERIFICATION FAILED: {error}");
            ExitCode::FAILURE
        }
    }
}
