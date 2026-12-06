//! Dread's Lean 4 formal-verification actuator.
//!
//! AI-generated source is untrusted input. A successful result means Lean's
//! kernel accepted the supplied Lean module; it does not prove arbitrary
//! external program behavior unless that behavior is specified and connected
//! to the theorem being checked.

use sha2::{Digest, Sha256};
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::io::{self, Read};
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

#[cfg(feature = "zig-ffi")]
#[link(name = "dk_zig_engine", kind = "static")]
extern "C" {
    fn dk_formal_action_gate(current: u32, next: u32, proof_verified: u8, safety_checked: u8) -> i32;
}

/// Phase discriminants shared with DreadFormal.Phase and the Zig C ABI.
#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionPhase {
    Idle = 0,
    Proposed = 1,
    Verified = 2,
    Executed = 3,
    Rejected = 4,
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
///
/// # Safety
/// The caller must ensure that proof_verified is backed by a successful,
/// applicable Lean verification receipt and safety_checked by an independent
/// safety assessment. The Zig ABI validates transition shape only; it cannot
/// authenticate these two claims.
#[cfg(feature = "zig-ffi")]
pub unsafe fn check_action_transition(
    current: ActionPhase,
    next: ActionPhase,
    proof_verified: bool,
    safety_checked: bool,
) -> Result<(), ActionGateError> {
    // SAFETY: scalar arguments match the exported Zig C ABI; no pointers cross the boundary.
    let status = unsafe {
        dk_formal_action_gate(current as u32, next as u32, u8::from(proof_verified), u8::from(safety_checked))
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
    timeout: Duration,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerificationReport {
    source: PathBuf,
    stdout: String,
    stderr: String,
    source_sha256: String,
    lean_toolchain: String,
    status: VerificationStatus,
    stdout_truncated: bool,
    stderr_truncated: bool,
}

impl VerificationReport {
    pub fn source(&self) -> &Path {
        &self.source
    }

    pub fn stdout(&self) -> &str {
        &self.stdout
    }

    pub fn stderr(&self) -> &str {
        &self.stderr
    }

    pub fn stdout_truncated(&self) -> bool {
        self.stdout_truncated
    }

    pub fn stderr_truncated(&self) -> bool {
        self.stderr_truncated
    }

    pub fn source_sha256(&self) -> &str {
        &self.source_sha256
    }

    pub fn lean_toolchain(&self) -> &str {
        &self.lean_toolchain
    }

    pub fn status(&self) -> VerificationStatus {
        self.status
    }
}

/// The narrowest claim made by a successful Lean invocation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerificationStatus {
    KernelAccepted,
}

#[derive(Debug)]
pub enum VerificationError {
    InvalidProjectRoot(PathBuf),
    SourceOutsideProject(PathBuf),
    NonLeanSource(PathBuf),
    SourceChangedDuringVerification(PathBuf),
    SourceReadFailed { path: PathBuf, source: std::io::Error },
    InvalidTimeout,
    TimedOut { source: PathBuf, timeout_ms: u128 },
    WaitFailed { source: PathBuf, error: std::io::Error },
    ProcessTerminationFailed { source: PathBuf, error: std::io::Error },
    OutputCaptureFailed { stream: &'static str, error: std::io::Error },
    OutputReaderPanicked(&'static str),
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
            Self::SourceChangedDuringVerification(path) => write!(f, "Lean source changed while it was being verified: {}", path.display()),
            Self::SourceReadFailed { path, source } => write!(f, "could not read Lean source {}: {source}", path.display()),
            Self::InvalidTimeout => write!(f, "Lean verification timeout must be greater than zero"),
            Self::TimedOut { source, timeout_ms } => write!(f, "Lean verification timed out after {timeout_ms} ms: {}", source.display()),
            Self::WaitFailed { source, error } => write!(f, "could not wait for Lean process {}: {error}", source.display()),
            Self::ProcessTerminationFailed { source, error } => write!(f, "could not terminate the Lean process group for {}: {error}", source.display()),
            Self::OutputCaptureFailed { stream, error } => write!(f, "could not capture Lean {stream}: {error}"),
            Self::OutputReaderPanicked(stream) => write!(f, "Lean {stream} reader thread panicked"),
            Self::LakeUnavailable(error) => write!(f, "could not start Lake: {error}"),
            Self::LeanRejected { source, status, stderr, .. } => {
                write!(f, "Lean rejected {} (exit {:?}): {}", source.display(), status, stderr.trim())
            }
        }
    }
}

impl std::error::Error for VerificationError {}

const MAX_CAPTURED_OUTPUT_BYTES: usize = 1024 * 1024;

fn read_capped(mut reader: impl Read) -> io::Result<(Vec<u8>, bool)> {
    let mut captured = Vec::new();
    let mut truncated = false;
    let mut buffer = [0_u8; 8192];
    loop {
        let count = reader.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        let available = MAX_CAPTURED_OUTPUT_BYTES.saturating_sub(captured.len());
        let retained = count.min(available);
        captured.extend_from_slice(&buffer[..retained]);
        truncated |= retained < count;
    }
    Ok((captured, truncated))
}

#[cfg(unix)]
fn configure_process_group(command: &mut Command) {
    use std::os::unix::process::CommandExt;
    command.process_group(0);
}

#[cfg(not(unix))]
fn configure_process_group(_command: &mut Command) {}

#[cfg(unix)]
fn terminate_process_tree(child: &mut Child) -> io::Result<()> {
    let process_group = -(child.id() as libc::pid_t);
    // SAFETY: a negative PID targets the dedicated process group created for this child.
    let result = unsafe { libc::kill(process_group, libc::SIGKILL) };
    if result == -1 {
        let error = io::Error::last_os_error();
        if error.raw_os_error() != Some(libc::ESRCH) {
            return Err(error);
        }
    }
    child.wait().map(|_| ())
}

#[cfg(not(unix))]
fn terminate_process_tree(child: &mut Child) -> io::Result<()> {
    let kill_result = child.kill();
    let wait_result = child.wait();
    match (kill_result, wait_result) {
        (_, Ok(_)) => Ok(()),
        (Err(error), Err(_)) => Err(error),
        (Ok(()), Err(error)) => Err(error),
    }
}

impl Lean4Device {
    pub fn new(project_root: impl Into<PathBuf>) -> Result<Self, VerificationError> {
        Self::with_lake(project_root, PathBuf::from("lake"))
    }

    pub fn with_lake(
        project_root: impl Into<PathBuf>,
        lake_executable: impl Into<PathBuf>,
    ) -> Result<Self, VerificationError> {
        Self::with_lake_and_timeout(project_root, lake_executable, Duration::from_secs(120))
    }

    pub fn with_lake_and_timeout(
        project_root: impl Into<PathBuf>,
        lake_executable: impl Into<PathBuf>,
        timeout: Duration,
    ) -> Result<Self, VerificationError> {
        if timeout.is_zero() {
            return Err(VerificationError::InvalidTimeout);
        }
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
            timeout,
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
        let source_bytes = std::fs::read(&source).map_err(|source_error| VerificationError::SourceReadFailed {
            path: source.clone(),
            source: source_error,
        })?;
        let source_sha256 = format!("{:x}", Sha256::digest(&source_bytes));
        let lean_toolchain = std::fs::read_to_string(self.project_root.join("lean-toolchain"))
            .map_err(|source_error| VerificationError::SourceReadFailed {
                path: self.project_root.join("lean-toolchain"),
                source: source_error,
            })?;

        let mut command = Command::new(&self.lake_executable);
        command
            .current_dir(&self.project_root)
            .arg("env")
            .arg("lean")
            .arg(relative_source)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        configure_process_group(&mut command);
        let mut child = command.spawn().map_err(VerificationError::LakeUnavailable)?;
        let stdout = child.stdout.take().expect("piped stdout is available");
        let stderr = child.stderr.take().expect("piped stderr is available");
        let stdout_reader = thread::spawn(move || read_capped(stdout));
        let stderr_reader = thread::spawn(move || read_capped(stderr));
        let started = Instant::now();
        let status = loop {
            match child.try_wait() {
                Ok(Some(status)) => break status,
                Ok(None) if started.elapsed() < self.timeout => thread::sleep(Duration::from_millis(10)),
                Ok(None) => {
                    if let Err(error) = terminate_process_tree(&mut child) {
                        return Err(VerificationError::ProcessTerminationFailed { source, error });
                    }
                    let _ = stdout_reader.join();
                    let _ = stderr_reader.join();
                    return Err(VerificationError::TimedOut {
                        source,
                        timeout_ms: self.timeout.as_millis(),
                    });
                }
                Err(error) => {
                    let _ = terminate_process_tree(&mut child);
                    let _ = stdout_reader.join();
                    let _ = stderr_reader.join();
                    return Err(VerificationError::WaitFailed { source, error });
                }
            }
        };
        let (stdout, stdout_truncated) = stdout_reader
            .join()
            .map_err(|_| VerificationError::OutputReaderPanicked("stdout"))?
            .map_err(|error| VerificationError::OutputCaptureFailed { stream: "stdout", error })?;
        let (stderr, stderr_truncated) = stderr_reader
            .join()
            .map_err(|_| VerificationError::OutputReaderPanicked("stderr"))?
            .map_err(|error| VerificationError::OutputCaptureFailed { stream: "stderr", error })?;
        if !status.success() {
            return Err(VerificationError::LeanRejected {
                source,
                status: status.code(),
                stdout: String::from_utf8_lossy(&stdout).into_owned(),
                stderr: String::from_utf8_lossy(&stderr).into_owned(),
            });
        }
        let verified_bytes = std::fs::read(&source).map_err(|source_error| VerificationError::SourceReadFailed {
            path: source.clone(),
            source: source_error,
        })?;
        if format!("{:x}", Sha256::digest(&verified_bytes)) != source_sha256 {
            return Err(VerificationError::SourceChangedDuringVerification(source));
        }
        Ok(VerificationReport {
            source,
            stdout: String::from_utf8_lossy(&stdout).into_owned(),
            stderr: String::from_utf8_lossy(&stderr).into_owned(),
            source_sha256,
            lean_toolchain: lean_toolchain.trim().to_owned(),
            status: VerificationStatus::KernelAccepted,
            stdout_truncated,
            stderr_truncated,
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

    #[cfg(unix)]
    fn fake_lake(project: &Path, script_body: &str) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let path = project.join("fake-lake");
        fs::write(&path, format!("#!/bin/sh\n{script_body}\n")).expect("write fake Lake");
        let mut permissions = fs::metadata(&path).expect("fake Lake metadata").permissions();
        permissions.set_mode(0o755);
        fs::set_permissions(&path, permissions).expect("make fake Lake executable");
        path
    }

    #[cfg(unix)]
    #[test]
    fn successful_kernel_invocation_returns_digest_bound_receipt() {
        let project = TempProject::new();
        let source = project.0.join("Candidate.lean");
        let contents = "theorem candidate : True := by trivial\n";
        fs::write(&source, contents).expect("write source");
        let lake = fake_lake(&project.0, "printf 'kernel accepted\\n'");
        let device = Lean4Device::with_lake(&project.0, lake).expect("valid device");

        let report = device.verify_file(&source).expect("successful Lean invocation");
        assert_eq!(report.status(), VerificationStatus::KernelAccepted);
        assert_eq!(report.source_sha256(), format!("{:x}", Sha256::digest(contents.as_bytes())));
        assert_eq!(report.lean_toolchain(), "leanprover/lean4:v4.19.0");
        assert!(report.stdout().contains("kernel accepted"));
    }

    #[cfg(unix)]
    #[test]
    fn rejects_source_mutation_during_kernel_invocation() {
        let project = TempProject::new();
        let source = project.0.join("Candidate.lean");
        fs::write(&source, "theorem candidate : True := by trivial\\n").expect("write source");
        let lake = fake_lake(&project.0, "printf 'theorem mutated : True := by trivial\\n' > \"$3\"");
        let device = Lean4Device::with_lake(&project.0, lake).expect("valid device");

        assert!(matches!(
            device.verify_file(&source),
            Err(VerificationError::SourceChangedDuringVerification(_))
        ));
    }

    #[cfg(unix)]
    #[test]
    fn enforces_verification_process_timeout() {
        let project = TempProject::new();
        let source = project.0.join("Candidate.lean");
        fs::write(&source, "theorem candidate : True := by trivial\\n").expect("write source");
        let lake = fake_lake(&project.0, "exec sleep 2");
        let device = Lean4Device::with_lake_and_timeout(
            &project.0,
            lake,
            Duration::from_millis(25),
        )
        .expect("valid device");

        assert!(matches!(
            device.verify_file(&source),
            Err(VerificationError::TimedOut { .. })
        ));
    }

    #[test]
    fn rejects_zero_timeout_configuration() {
        let project = TempProject::new();
        assert!(matches!(
            Lean4Device::with_lake_and_timeout(
                &project.0,
                PathBuf::from("lake"),
                Duration::ZERO,
            ),
            Err(VerificationError::InvalidTimeout)
        ));
    }

    #[cfg(unix)]
    #[test]
    fn timeout_terminates_descendants_in_the_lean_process_group() {
        let project = TempProject::new();
        let source = project.0.join("Candidate.lean");
        fs::write(&source, "theorem candidate : True := by trivial\\n").expect("write source");
        let marker = project.0.join("descendant-survived");
        let body = format!("(sleep 0.25; printf leaked > '{}') & wait", marker.display());
        let lake = fake_lake(&project.0, &body);
        let device = Lean4Device::with_lake_and_timeout(
            &project.0,
            lake,
            Duration::from_millis(40),
        )
        .expect("valid device");

        assert!(matches!(
            device.verify_file(&source),
            Err(VerificationError::TimedOut { .. })
        ));
        thread::sleep(Duration::from_millis(350));
        assert!(!marker.exists(), "a descendant survived the timed-out verification");
    }

    #[cfg(unix)]
    #[test]
    fn preserves_nonzero_kernel_exit_as_rejection() {
        let project = TempProject::new();
        let source = project.0.join("Candidate.lean");
        fs::write(&source, "theorem candidate : True := by trivial\\n").expect("write source");
        let lake = fake_lake(&project.0, "printf 'rejected\\n' >&2; exit 7");
        let device = Lean4Device::with_lake(&project.0, lake).expect("valid device");

        assert!(matches!(
            device.verify_file(&source),
            Err(VerificationError::LeanRejected { status: Some(7), .. })
        ));
    }

    #[cfg(feature = "zig-ffi")]
    #[test]
    fn zig_gate_rejects_unverified_or_unsafe_transitions() {
        assert_eq!(
            unsafe { check_action_transition(ActionPhase::Proposed, ActionPhase::Verified, true, false) },
            Err(ActionGateError::VerificationGateDenied)
        );
        assert_eq!(
            unsafe { check_action_transition(ActionPhase::Proposed, ActionPhase::Verified, true, true) },
            Ok(())
        );
        assert_eq!(
            unsafe { check_action_transition(ActionPhase::Verified, ActionPhase::Executed, false, true) },
            Err(ActionGateError::VerificationGateDenied)
        );
        assert_eq!(
            unsafe { check_action_transition(ActionPhase::Executed, ActionPhase::Proposed, true, true) },
            Err(ActionGateError::IllegalTransition)
        );
    }

    #[cfg(feature = "zig-ffi")]
    #[test]
    fn zig_gate_matches_reference_for_every_phase_and_gate_combination() {
        use ActionPhase::*;
        let phases = [Idle, Proposed, Verified, Executed, Rejected];
        for current in phases {
            for next in phases {
                for proof_verified in [false, true] {
                    for safety_checked in [false, true] {
                        let allowed = match (current, next) {
                            (Idle, Proposed) | (Proposed, Rejected) => true,
                            (Proposed, Verified) | (Verified, Executed) => {
                                proof_verified && safety_checked
                            }
                            _ => false,
                        };
                        let result = unsafe {
                            check_action_transition(
                                current,
                                next,
                                proof_verified,
                                safety_checked,
                            )
                        };
                        assert_eq!(
                            result.is_ok(),
                            allowed,
                            "transition {current:?} -> {next:?}, proof={proof_verified}, safety={safety_checked}"
                        );
                        if !allowed {
                            let expected = match (current, next) {
                                (Proposed, Verified) | (Verified, Executed)
                                    if !proof_verified || !safety_checked =>
                                {
                                    ActionGateError::VerificationGateDenied
                                }
                                _ => ActionGateError::IllegalTransition,
                            };
                            assert_eq!(result, Err(expected));
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn requires_a_real_lean_project() {
        let project = TempProject::new();
        fs::remove_file(project.0.join("lakefile.lean")).expect("remove lakefile");
        assert!(matches!(Lean4Device::new(&project.0), Err(VerificationError::InvalidProjectRoot(_))));
    }
}
