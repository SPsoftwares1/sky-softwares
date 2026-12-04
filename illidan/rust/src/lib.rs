//! Finite p-adic primitives for the Illidan research kernel.
//!
//! None from valuation represents v_p(0) = +infinity.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArithmeticError {
    InvalidBase,
    NonPrimeBase,
    EmptyPolynomial,
    PrecisionOverflow,
    DomainTooLarge,
}

pub fn is_prime(p: u64) -> bool {
    if p < 2 { return false; }
    if p % 2 == 0 { return p == 2; }
    let mut divisor = 3_u64;
    while divisor <= p / divisor {
        if p % divisor == 0 { return false; }
        divisor += 2;
    }
    true
}

/// Returns v_p(n), with None representing positive infinity for n = 0.
pub fn valuation(n: u64, p: u64) -> Result<Option<u32>, ArithmeticError> {
    if p < 2 { return Err(ArithmeticError::InvalidBase); }
    if !is_prime(p) { return Err(ArithmeticError::NonPrimeBase); }
    if n == 0 { return Ok(None); }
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
where F: FnOnce(u64) -> u64 {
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
    fn two_adic_distance_reverses_real_intuition() {
        assert_eq!(distance(7, 15, 2), Ok(0.125));
        assert_eq!(distance(8, 8, 2), Ok(0.0));
        assert_eq!(distance(0, 1, 2), Ok(1.0));
    }

    #[test]
    fn finite_igusa_spectrum_counts_polynomial_defect_shells() {
        // f(x)=x^2 on residues modulo 8:
        // four odd x have order 0, two have order 2, and two are >= 3.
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
}
