use std::time::Instant;

fn kernel(a: &[u64], b: &[u64]) -> u64 {
    a.iter().zip(b).fold(0u64, |acc, (x, y)| acc.wrapping_add(x.wrapping_mul(*y)))
}
fn main() {
    let n: usize = std::env::args().nth(1).and_then(|v| v.parse().ok()).unwrap_or(4096);
    let iterations: u64 = std::env::args().nth(2).and_then(|v| v.parse().ok()).unwrap_or(1000);
    let a: Vec<u64> = (0..n).map(|i| ((i as u64).wrapping_mul(17).wrapping_add(3)) % 1009).collect();
    let b: Vec<u64> = (0..n).map(|i| ((i as u64).wrapping_mul(29).wrapping_add(7)) % 1013).collect();
    let expected = kernel(&a, &b);
    let start = Instant::now();
    let mut checksum = 0u64;
    for _ in 0..iterations { checksum = checksum.wrapping_add(kernel(&a, &b)); }
    let elapsed = start.elapsed();
    let verified = expected.wrapping_mul(iterations);
    assert_eq!(checksum, verified, "checksum mismatch");
    println!("engine=rust n={n} iterations={iterations} elapsed_ns={} ns_per_iteration={:.2} checksum={checksum}", elapsed.as_nanos(), elapsed.as_nanos() as f64 / iterations.max(1) as f64);
}
