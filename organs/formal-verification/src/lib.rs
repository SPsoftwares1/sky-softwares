//! Dread's Lean 4 formal-verification actuator.
//!
//! AI-generated source is untrusted input. A successful result means Lean's
//! kernel accepted the supplied Lean module; it does not prove arbitrary
//! external program behavior unless that behavior is specified and connected
//! to the theorem being checked.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

#[cfg(feature = "zig-ffi")]
#[link(name = "dk_zig_engine", kind = "static")]
extern "C" {
    fn dk_formal_action_gate(current: u32, next: u32, proof_verified: u8, safety_checked: u8) -> i32;
}

#[cfg(feature = "zig-ffi")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionGateError {
    UnknownPhase,
    IllegalTransition,
    VerificationGateDenied,
    ZigFailure(i32),
}

/// Ask the Zig C-ABI runtime gate whether a modeled Dread action is admissible.
#[cfg(feature = "zig-ffi")]
pub fn check_action_transition(
    current: u32,
    next: u32,
    proof_verified: bool,
    safety_checked: bool,
) -> Result<(), ActionGateError> {
    // SAFETY: scalar arguments match the exported Zig C ABI; no pointers cross the boundary.
    let status = unsafe {
        dk_formal_action_gate(current, next, u8::from(proof_verified), u8::from(safety_checked))
    };
    match status {
        0 => Ok(()),
        1 => Err(ActionGateError::UnknownPhase),
        2 => Err(ActionGateError::IllegalTransition),
        3 => Err(ActionGateError::VerificationGateDenied),
        code => Err(ActionGateError::ZigFailure(code)),
    }
}

#[derive(Debug, Clone)]
pub struct Lean4Device {
    project_root: PathBuf,
    lake_executable: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerificationReport {
    pub source: PathBuf,
    pub stdout: String,
    pub stderr: String,
}

#[derive(Debug)]
pub enum VerificationError {
    InvalidProjectRoot(PathBuf),
    SourceOutsideProject(PathBuf),
    NonLeanSource(PathBuf),
    LakeUnavailable(std::io::Error),
    LeanRejected {
        source: PathBuf,
        status: Option<i32>,
        stdout: String,
        stderr: String,
    },
}

impl std::fmt::Display for VerificationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidProjectRoot(path) => write!(f, "invalid Lean project root: {}", path.display()),
            Self::SourceOutsideProject(path) => write!(f, "Lean source is outside the configured project: {}", path.display()),
            Self::NonLeanSource(path) => write!(f, "verification input must be a .lean file: {}", path.display()),
            Self::LakeUnavailable(error) => write!(f, "could not start Lake: {error}"),
            Self::LeanRejected { source, status, stderr, .. } => {
                write!(f, "Lean rejected {} (exit {:?}): {}", source.display(), status, stderr.trim())
            }
        }
    }
}

impl std::error::Error for VerificationError {}

impl Lean4Device {
    pub fn new(project_root: impl Into<PathBuf>) -> Result<Self, VerificationError> {
        Self::with_lake(project_root, PathBuf::from("lake"))
    }

    pub fn with_lake(
        project_root: impl Into<PathBuf>,
        lake_executable: impl Into<PathBuf>,
    ) -> Result<Self, VerificationError> {
        let project_root = project_root.into();
        let canonical_root = project_root
            .canonicalize()
            .map_err(|_| VerificationError::InvalidProjectRoot(project_root.clone()))?;
        if !canonical_root.join("lean-toolchain").is_file()
            || !canonical_root.join("lakefile.lean").is_file()
        {
            return Err(VerificationError::InvalidProjectRoot(canonical_root));
        }
        Ok(Self {
            project_root: canonical_root,
            lake_executable: lake_executable.into(),
        })
    }

    /// The kernel's process exit status is authoritative; stdout is never parsed.
    pub fn verify_file(
        &self,
        source: impl AsRef<Path>,
    ) -> Result<VerificationReport, VerificationError> {
        let requested = source.as_ref();
        if requested.extension() != Some(OsStr::new("lean")) {
            return Err(VerificationError::NonLeanSource(requested.to_path_buf()));
        }
        let source = requested
            .canonicalize()
            .map_err(|_| VerificationError::SourceOutsideProject(requested.to_path_buf()))?;
        if !source.starts_with(&self.project_root) {
            return Err(VerificationError::SourceOutsideProject(source));
        }
        let relative_source = source
            .strip_prefix(&self.project_root)
            .map_err(|_| VerificationError::SourceOutsideProject(source.clone()))?;
        let output: Output = Command::new(&self.lake_executable)
            .current_dir(&self.project_root)
            .arg("env")
            .arg("lean")
            .arg(relative_source)
            .output()
            .map_err(VerificationError::LakeUnavailable)?;
        if !output.status.success() {
            return Err(VerificationError::LeanRejected {
                source,
                status: output.status.code(),
                stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
                stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
            });
        }
        Ok(VerificationReport {
            source,
            stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        })
    }

    pub fn project_root(&self) -> &Path {
        &self.project_root
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    struct TempProject(PathBuf);

    impl TempProject {
        fn new() -> Self {
            let nonce = SystemTime::now().duration_since(UNIX_EPOCH).expect("clock").as_nanos();
            let path = std::env::temp_dir().join(format!("dread-lean-test-{nonce}"));
            fs::create_dir_all(&path).expect("create project");
            fs::write(path.join("lean-toolchain"), "leanprover/lean4:v4.19.0\n").expect("toolchain");
            fs::write(path.join("lakefile.lean"), "import Lake\nopen Lake DSL\npackage test\n").expect("lakefile");
            Self(path)
        }
    }

    impl Drop for TempProject {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn rejects_non_lean_input_before_invoking_lake() {
        let project = TempProject::new();
        let device = Lean4Device::new(&project.0).expect("valid project");
        assert!(matches!(device.verify_file(project.0.join("candidate.rs")), Err(VerificationError::NonLeanSource(_))));
    }

    #[test]
    fn rejects_source_outside_project() {
        let project = TempProject::new();
        let outside = project.0.parent().expect("parent").join("outside.lean");
        fs::write(&outside, "theorem unsafe : True := by trivial\n").expect("outside source");
        let device = Lean4Device::new(&project.0).expect("valid project");
        assert!(matches!(device.verify_file(&outside), Err(VerificationError::SourceOutsideProject(_))));
        fs::remove_file(outside).expect("remove outside source");
    }

    #[test]
    fn requires_a_real_lean_project() {
        let project = TempProject::new();
        fs::remove_file(project.0.join("lakefile.lean")).expect("remove lakefile");
        assert!(matches!(Lean4Device::new(&project.0), Err(VerificationError::InvalidProjectRoot(_))));
    }
}
