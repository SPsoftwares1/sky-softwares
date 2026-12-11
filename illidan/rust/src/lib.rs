//! Finite p-adic primitives for the Illidan research kernel.
//!
//! None from valuation represents v_p(0) = +infinity.

pub mod engine;
pub mod lifting;
pub mod null_byte;
pub mod raid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArithmeticError {
    InvalidBase,
    NonPrimeBase,
    EmptyPolynomial,
    PrecisionOverflow,
    DomainTooLarge,
}

fn mul_mod(a: u64, b: u64, modulus: u64) -> u64 {
    ((a as u128 * b as u128) % modulus as u128) as u64
}

fn pow_mod(mut base: u64, mut exponent: u64, modulus: u64) -> u64 {
    let mut result = 1_u64;
    base %= modulus;
    while exponent != 0 {
        if exponent & 1 == 1 {
            result = mul_mod(result, base, modulus);
        }
        base = mul_mod(base, base, modulus);
        exponent >>= 1;
    }
    result
}

/// Deterministic Miller-Rabin primality test for the full u64 domain.
pub fn is_prime(p: u64) -> bool {
    if p < 2 {
        return false;
    }
    for prime in [2_u64, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37] {
        if p == prime {
            return true;
        }
        if p % prime == 0 {
            return false;
        }
    }

    let mut odd_part = p - 1;
    let powers_of_two = odd_part.trailing_zeros();
    odd_part >>= powers_of_two;

    for witness in [2_u64, 325, 9_375, 28_178, 450_775, 9_780_504, 1_795_265_022] {
        let base = witness % p;
        if base == 0 {
            continue;
        }
        let mut value = pow_mod(base, odd_part, p);
        if value == 1 || value == p - 1 {
            continue;
        }

        let mut probably_prime = false;
        for _ in 1..powers_of_two {
            value = mul_mod(value, value, p);
            if value == p - 1 {
                probably_prime = true;
                break;
            }
        }
        if !probably_prime {
            return false;
        }
    }
    true
}

/// Returns v_p(n), with None representing positive infinity for n = 0.
pub fn valuation(n: u64, p: u64) -> Result<Option<u32>, ArithmeticError> {
    if p < 2 {
        return Err(ArithmeticError::InvalidBase);
    }
    if !is_prime(p) {
        return Err(ArithmeticError::NonPrimeBase);
    }
    if n == 0 {
        return Ok(None);
    }
    let mut value = n;
    let mut order = 0_u32;
    while value % p == 0 {
        value /= p;
        order += 1;
    }
    Ok(Some(order))
}

/// Computes |a-b|_p over unsigned integers.
pub fn distance(a: u64, b: u64, p: u64) -> Result<f64, ArithmeticError> {
    let difference = a.abs_diff(b);
    match valuation(difference, p)? {
        None => Ok(0.0),
        Some(order) => Ok((p as f64).powi(-(order as i32))),
    }
}

/// Counts p-adic defect orders of a polynomial on Z/p^precision Z.
///
/// Coefficients are in ascending degree order. The returned vector has
/// precision + 1 buckets; the final bucket counts valuations >= precision.
/// The finite domain is rejected when it exceeds max_domain.
pub fn defect_spectrum(
    coefficients: &[u64],
    p: u64,
    precision: u32,
    max_domain: u64,
) -> Result<Vec<u64>, ArithmeticError> {
    if coefficients.is_empty() {
        return Err(ArithmeticError::EmptyPolynomial);
    }
    if p < 2 {
        return Err(ArithmeticError::InvalidBase);
    }
    if !is_prime(p) {
        return Err(ArithmeticError::NonPrimeBase);
    }

    let mut modulus = 1_u64;
    for _ in 0..precision {
        modulus = modulus.checked_mul(p).ok_or(ArithmeticError::PrecisionOverflow)?;
    }
    if modulus > max_domain {
        return Err(ArithmeticError::DomainTooLarge);
    }

    let mut spectrum = vec![0_u64; precision as usize + 1];
    for x in 0..modulus {
        let mut value = 0_u64;
        for &coefficient in coefficients.iter().rev() {
            value = ((value as u128 * x as u128 + (coefficient % modulus) as u128)
                % modulus as u128) as u64;
        }

        let mut order = 0_u32;
        let mut residue = value;
        while order < precision && residue != 0 && residue % p == 0 {
            residue /= p;
            order += 1;
        }
        if residue == 0 {
            order = precision;
        }
        spectrum[order as usize] += 1;
    }
    Ok(spectrum)
}

/// Returns the first p-adic defect digit of F(x) relative to target.
pub fn defect_order<F>(x: u64, target: u64, p: u64, f: F) -> Result<Option<u32>, ArithmeticError>
where
    F: FnOnce(u64) -> u64,
{
    valuation(f(x).abs_diff(target), p)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valuation_tracks_divisibility() {
        assert_eq!(valuation(0, 2), Ok(None));
        assert_eq!(valuation(1, 2), Ok(Some(0)));
        assert_eq!(valuation(40, 2), Ok(Some(3)));
        assert_eq!(valuation(81, 3), Ok(Some(4)));
    }

    #[test]
    fn rejects_non_prime_bases() {
        assert_eq!(valuation(12, 1), Err(ArithmeticError::InvalidBase));
        assert_eq!(valuation(12, 4), Err(ArithmeticError::NonPrimeBase));
    }

    #[test]
    fn primality_is_deterministic_over_u64() {
        assert!(is_prime(18_446_744_073_709_551_557));
        assert!(!is_prime(18_446_744_073_709_551_615));
        assert!(!is_prime(341_550_071_728_321));
    }

    #[test]
    fn two_adic_distance_reverses_real_intuition() {
        assert_eq!(distance(7, 15, 2), Ok(0.125));
        assert_eq!(distance(8, 8, 2), Ok(0.0));
        assert_eq!(distance(0, 1, 2), Ok(1.0));
    }

    #[test]
    fn finite_igusa_spectrum_counts_polynomial_defect_shells() {
        assert_eq!(defect_spectrum(&[0, 0, 1], 2, 3, 64), Ok(vec![4, 0, 2, 2]));
    }

    #[test]
    fn spectrum_rejects_unbounded_enumeration() {
        assert_eq!(
            defect_spectrum(&[1, 1], 2, 20, 1024),
            Err(ArithmeticError::DomainTooLarge)
        );
    }

    #[test]
    fn defect_order_finds_first_failed_congruence_digit() {
        let result = defect_order(3, 0, 2, |x| x * x - 1).unwrap();
        assert_eq!(result, Some(3));
    }

    #[test]
    fn p_adic_distance_obeys_symmetry_and_ultrametric_inequality() {
        for prime in [2_u64, 3, 5] {
            for a in 0_u64..32 {
                for b in 0_u64..32 {
                    assert_eq!(distance(a, b, prime), distance(b, a, prime));
                    for c in 0_u64..32 {
                        let ab = distance(a, b, prime).unwrap();
                        let bc = distance(b, c, prime).unwrap();
                        let ac = distance(a, c, prime).unwrap();
                        assert!(
                            ac <= ab.max(bc) + f64::EPSILON,
                            "ultrametric violation: p={prime}, a={a}, b={b}, c={c}, d_ac={ac}, d_ab={ab}, d_bc={bc}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn defect_spectrum_conserves_residue_mass_across_small_prime_powers() {
        let polynomials: &[&[u64]] = &[
            &[0],
            &[1],
            &[0, 0, 1],
            &[1, 1],
            &[3, 2, 1],
        ];

        for prime in [2_u64, 3, 5] {
            for precision in 0_u32..=4 {
                let mut modulus = 1_u64;
                for _ in 0..precision {
                    modulus *= prime;
                }

                for coefficients in polynomials {
                    let actual = defect_spectrum(coefficients, prime, precision, modulus).unwrap();
                    let mut expected = vec![0_u64; precision as usize + 1];

                    for x in 0..modulus {
                        let mut value = 0_u128;
                        for &coefficient in coefficients.iter().rev() {
                            value = (value * x as u128 + coefficient as u128)
                                % modulus as u128;
                        }

                        let mut order = 0_u32;
                        let mut residue = value;
                        while order < precision && residue != 0 && residue % prime as u128 == 0 {
                            residue /= prime as u128;
                            order += 1;
                        }
                        if residue == 0 {
                            order = precision;
                        }
                        expected[order as usize] += 1;
                    }

                    assert_eq!(
                        actual,
                        expected,
                        "spectrum mismatch: p={prime}, precision={precision}, coefficients={coefficients:?}"
                    );
                    assert_eq!(
                        actual.iter().sum::<u64>(),
                        modulus,
                        "spectrum must account for every residue: p={prime}, precision={precision}"
                    );
                }
            }
        }
    }

}
