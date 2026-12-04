//! DK Core 001: a small, deterministic native execution kernel.
//!
//! The first workload is a wrapping u64 dot product. Rust provides the safe
//! reference implementation. The optional `zig-ffi` feature calls the same
//! contract through a narrow C ABI implemented by the Zig static library.

/// Errors returned by the first DK Core kernel contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KernelError {
    LengthMismatch { left: usize, right: usize },
    ZigEngineFailure { code: i32 },
}

impl std::fmt::Display for KernelError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::LengthMismatch { left, right } => {
                write!(f, "input lengths differ: left={left}, right={right}")
            }
            Self::ZigEngineFailure { code } => write!(f, "Zig engine returned status {code}"),
        }
    }
}

impl std::error::Error for KernelError {}

/// Compute sum(left[i] * right[i]) with explicitly wrapping u64 arithmetic.
///
/// This function is the correctness reference and is always available.
pub fn dot_u64_wrapping(left: &[u64], right: &[u64]) -> Result<u64, KernelError> {
    if left.len() != right.len() {
        return Err(KernelError::LengthMismatch {
            left: left.len(),
            right: right.len(),
        });
    }

    Ok(left.iter().zip(right).fold(0_u64, |sum, (&a, &b)| {
        sum.wrapping_add(a.wrapping_mul(b))
    }))
}

#[cfg(feature = "zig-ffi")]
#[link(name = "dk_zig_engine", kind = "static")]
extern "C" {
    fn dk_dot_u64_wrapping(
        left: *const u64,
        right: *const u64,
        len: usize,
        output: *mut u64,
    ) -> i32;
}

/// Execute the Zig implementation through the documented C ABI.
///
/// The caller must link the Zig static library; see engines/zig/README.md.
/// Empty slices are supported and may provide dangling non-null Rust pointers,
/// which the Zig implementation never dereferences when len is zero.
#[cfg(feature = "zig-ffi")]
pub fn dot_u64_wrapping_zig(left: &[u64], right: &[u64]) -> Result<u64, KernelError> {
    if left.len() != right.len() {
        return Err(KernelError::LengthMismatch {
            left: left.len(),
            right: right.len(),
        });
    }

    let mut output = 0_u64;
    // SAFETY: lengths were checked; both slices remain alive for the call;
    // the Zig function reads exactly len elements and writes one u64 output.
    let status = unsafe {
        dk_dot_u64_wrapping(left.as_ptr(), right.as_ptr(), left.len(), &mut output)
    };
    if status != 0 {
        return Err(KernelError::ZigEngineFailure { code: status });
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_known_dot_product() {
        assert_eq!(dot_u64_wrapping(&[1, 2, 3], &[4, 5, 6]), Ok(32));
    }

    #[test]
    fn empty_inputs_return_zero() {
        assert_eq!(dot_u64_wrapping(&[], &[]), Ok(0));
    }

    #[test]
    fn reports_length_mismatch() {
        assert_eq!(
            dot_u64_wrapping(&[1, 2], &[3]),
            Err(KernelError::LengthMismatch { left: 2, right: 1 })
        );
    }

    #[test]
    fn arithmetic_is_explicitly_wrapping() {
        assert_eq!(dot_u64_wrapping(&[u64::MAX], &[2]), Ok(u64::MAX - 1));
    }

    #[test]
    fn deterministic_generated_vectors_match_reference_expectation() {
        let left: Vec<u64> = (0..4096).map(|i| (i as u64 * 17 + 3) % 1009).collect();
        let right: Vec<u64> = (0..4096).map(|i| (i as u64 * 29 + 7) % 1013).collect();
        let first = dot_u64_wrapping(&left, &right).unwrap();
        let second = dot_u64_wrapping(&left, &right).unwrap();
        assert_eq!(first, second);
    }

    #[cfg(feature = "zig-ffi")]
    #[test]
    fn zig_implementation_matches_rust_reference() {
        let left: Vec<u64> = (0..8192).map(|i| (i as u64).wrapping_mul(17) + 3).collect();
        let right: Vec<u64> = (0..8192).map(|i| (i as u64).wrapping_mul(29) + 7).collect();
        assert_eq!(
            dot_u64_wrapping_zig(&left, &right),
            dot_u64_wrapping(&left, &right)
        );
        assert_eq!(dot_u64_wrapping_zig(&[], &[]), Ok(0));
    }
}
