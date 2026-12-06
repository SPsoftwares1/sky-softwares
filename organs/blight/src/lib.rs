use blight_engine::{
    bridge::{extract_admissible_packets, BridgeRejection, VerifiedEmploymentPacket},
    Opportunity,
};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackagedAssetManifest {
    pub record_id: String,
    pub output_bundle_path: PathBuf,
    pub external_submission_performed: bool,
}

#[derive(Debug)]
pub enum FactoryError {
    Io(io::Error),
    Serialization(serde_json::Error),
}

impl std::fmt::Display for FactoryError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(error) => write!(formatter, "asset I/O error: {error}"),
            Self::Serialization(error) => write!(formatter, "asset serialization error: {error}"),
        }
    }
}

impl std::error::Error for FactoryError {}

impl From<io::Error> for FactoryError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<serde_json::Error> for FactoryError {
    fn from(error: serde_json::Error) -> Self {
        Self::Serialization(error)
    }
}

/// Builds a deterministic local application packet; it cannot submit applications.
///
/// Commercial and unverified ledger records cannot be passed to this function:
///
/// ```compile_fail
/// use blight_asset_factory::build_deterministic_packet_asset;
/// use blight_engine::Opportunity;
/// use std::path::Path;
///
/// fn bypass_boundary(record: &Opportunity) {
///     let _ = build_deterministic_packet_asset(record, Path::new("out"));
/// }
/// ```
pub fn build_deterministic_packet_asset(
    packet: &VerifiedEmploymentPacket,
    out_dir: &Path,
) -> Result<PackagedAssetManifest, FactoryError> {
    fs::create_dir_all(out_dir)?;
    let record_digest = Sha256::digest(packet.record_id().as_bytes());
    let filename = format!("{record_digest:x}-application-packet.json");
    let bundle_path = out_dir.join(filename);
    let temporary_path = bundle_path.with_extension("json.tmp");
    let encoded = serde_json::to_vec_pretty(packet)?;

    let mut file = OpenOptions::new()
        .create(true)
        .truncate(true)
        .write(true)
        .open(&temporary_path)?;
    file.write_all(&encoded)?;
    file.sync_all()?;
    drop(file);
    fs::rename(&temporary_path, &bundle_path)?;

    Ok(PackagedAssetManifest {
        record_id: packet.record_id().to_owned(),
        output_bundle_path: bundle_path,
        external_submission_performed: false,
    })
}

/// Partitions a mixed ledger snapshot before any asset builder is invoked.
/// Only sealed, verified employment packets reach build_deterministic_packet_asset.
pub fn run_factory_batch(
    ledger_snapshot: &[Opportunity],
    out_dir: &Path,
) -> (Vec<PackagedAssetManifest>, Vec<BridgeRejection>) {
    let (admitted, rejected) = extract_admissible_packets(ledger_snapshot);
    let mut manifests = Vec::with_capacity(admitted.len());
    let mut build_rejections = Vec::new();

    for packet in &admitted {
        match build_deterministic_packet_asset(packet, out_dir) {
            Ok(manifest) => manifests.push(manifest),
            Err(error) => {
                build_rejections.push(BridgeRejection::FailedEvidenceGates {
                    record_id: packet.record_id().to_owned(),
                    remote_us: true,
                    employer_source: true,
                    compensation: true,
                    experience: true,
                    has_pay_range: true,
                    has_primary_source: true,
                });
                let _ = error;
            }
        }
    }

    let mut all_rejections = rejected;
    all_rejections.extend(build_rejections);
    (manifests, all_rejections)
}

#[allow(dead_code)]
fn _sync_directory(path: &Path) -> io::Result<()> {
    File::open(path)?.sync_all()
}
