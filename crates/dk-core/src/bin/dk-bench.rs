use dk_core::dot_u64_wrapping;
use std::{hint::black_box, time::Instant};

#[cfg(feature = "zig-ffi")]
use dk_core::dot_u64_wrapping_zig;

fn parse_arg(index: usize, default: usize, name: &str) -> Result<usize, String> {
    match std::env::args().nth(index) {
        Some(value) => value
            .parse::<usize>()
            .map_err(|_| format!("{name} must be a non-negative integer")),
        None => Ok(default),
    }
}

fn run_rust(left: &[u64], right: &[u64], iterations: usize) -> Result<(u64, u128), String> {
    let start = Instant::now();
    let mut checksum = 0_u64;
    for _ in 0..iterations {
        let value = dot_u64_wrapping(black_box(left), black_box(right))
            .map_err(|error| error.to_string())?;
        checksum = checksum.wrapping_add(black_box(value));
    }
    Ok((checksum, start.elapsed().as_nanos()))
}

#[cfg(feature = "zig-ffi")]
fn run_zig(left: &[u64], right: &[u64], iterations: usize) -> Result<(u64, u128), String> {
    let start = Instant::now();
    let mut checksum = 0_u64;
    for _ in 0..iterations {
        let value = dot_u64_wrapping_zig(black_box(left), black_box(right))
            .map_err(|error| error.to_string())?;
        checksum = checksum.wrapping_add(black_box(value));
    }
    Ok((checksum, start.elapsed().as_nanos()))
}

fn main() -> Result<(), String> {
    let len = parse_arg(1, 4096, "length")?;
    let iterations = parse_arg(2, 1000, "iterations")?;
    if iterations == 0 {
        return Err("iterations must be greater than zero".into());
    }

    let left: Vec<u64> = (0..len)
        .map(|i| ((i as u64).wrapping_mul(17).wrapping_add(3)) % 1009)
        .collect();
    let right: Vec<u64> = (0..len)
        .map(|i| ((i as u64).wrapping_mul(29).wrapping_add(7)) % 1013)
        .collect();

    let (rust_checksum, rust_ns) = run_rust(&left, &right, iterations)?;
    println!(
        "engine=rust len={len} iterations={iterations} elapsed_ns={rust_ns} ns_per_iteration={:.2} checksum={rust_checksum}",
        rust_ns as f64 / iterations as f64
    );

    #[cfg(feature = "zig-ffi")]
    {
        let (zig_checksum, zig_ns) = run_zig(&left, &right, iterations)?;
        if zig_checksum != rust_checksum {
            return Err(format!(
                "correctness mismatch: rust={rust_checksum} zig={zig_checksum}"
            ));
        }
        println!(
            "engine=zig-c-abi len={len} iterations={iterations} elapsed_ns={zig_ns} ns_per_iteration={:.2} checksum={zig_checksum}",
            zig_ns as f64 / iterations as f64
        );
        println!("correctness=PASS checksum_match=true");
    }

    #[cfg(not(feature = "zig-ffi"))]
    println!("zig_engine=not_linked hint='build the Zig static library and enable --features zig-ffi'");

    Ok(())
}
