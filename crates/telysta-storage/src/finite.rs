//! Local Linux finite-project publication. The manifest is the only publication
//! point; immutable objects, preparation and recovery records are never readers'
//! alternative authorities. This protocol makes no power-loss/network-FS claim.
use crate::{
    ensure_unoccupied_project_directory, sha256_hex, temporary_path_for, ProjectStore,
    FINITE_PREPARE_FILE_NAME, FINITE_RECOVERY_FILE_NAME, PROJECT_FILE_NAME,
    PROJECT_MIGRATION_JOURNAL_FILE_NAME, PROJECT_RECOVERY_FILE_NAME,
};
use serde::{Deserialize, Serialize};
use std::{
    fmt, fs,
    fs::{File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
};
use telysta_core::{execution_identity::ProjectId, finite::*};

pub const MANIFEST_SCHEMA: &str = "telysta-finite-project.v1";
pub const AUTHORITY_SCHEMA: &str = "telysta-finite-project-authority.v1";
pub const MANIFEST_SCHEMA_V2: &str = "telysta-finite-project.v2";
pub const MANIFEST_SCHEMA_V3: &str = "telysta-finite-project.v3";
pub const MANIFEST_SCHEMA_V4: &str = "telysta-finite-project.v4";
pub const MANIFEST_SCHEMA_V5: &str = "telysta-finite-project.v5";
pub const MANIFEST_SCHEMA_V6: &str = "telysta-finite-project.v6";
pub const AUTHORITY_SCHEMA_V2: &str = "telysta-finite-project-authority.v2";
pub const AUTHORITY_SCHEMA_V3: &str = "telysta-finite-project-authority.v3";
pub const AUTHORITY_SCHEMA_V4: &str = "telysta-finite-project-authority.v4";
pub const AUTHORITY_SCHEMA_V5: &str = "telysta-finite-project-authority.v5";
pub const AUTHORITY_SCHEMA_V6: &str = "telysta-finite-project-authority.v6";
const RECOVERY_SCHEMA: &str = "telysta-finite-recovery.v1";
const RECOVERY_SCHEMA_V2: &str = "telysta-finite-recovery.v2";
const MANIFEST_LIMIT: u64 = 32 * 1024;
const OBJECT_LIMIT: u64 = 8 * 1024 * 1024;
const RECOVERY_LIMIT: u64 = 128 * 1024;
const EMPTY_USAGE: &[u8] = b"{\"schemaVersion\":\"telysta-finite-usage-corpus.v1\",\"entries\":[]}";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FiniteStorageError {
    Invalid(String),
    Io(String),
    Core(FiniteError),
    WriteConflict,
    WriteLocked,
    RecoveryRequired(String),
    NotPublished(String),
    CommitOutcomeUnknown(String),
    UnsupportedPlatform,
}
impl fmt::Display for FiniteStorageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "finite project storage: {self:?}")
    }
}
impl std::error::Error for FiniteStorageError {}
impl From<FiniteError> for FiniteStorageError {
    fn from(e: FiniteError) -> Self {
        Self::Core(e)
    }
}
type Result<T> = std::result::Result<T, FiniteStorageError>;
fn invalid(s: impl Into<String>) -> FiniteStorageError {
    FiniteStorageError::Invalid(s.into())
}
fn io(e: std::io::Error) -> FiniteStorageError {
    FiniteStorageError::Io(e.to_string())
}
fn json<T: Serialize>(v: &T) -> Result<Vec<u8>> {
    serde_json::to_vec(v).map_err(|e| invalid(e.to_string()))
}
fn parse<T: serde::de::DeserializeOwned>(v: &[u8]) -> Result<T> {
    serde_json::from_slice(v).map_err(|e| invalid(e.to_string()))
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Roots {
    history: ObjectHash,
    proof: ObjectHash,
    dependencies: ObjectHash,
    ledger: ObjectHash,
    samples: ObjectHash,
    usage_corpus: ObjectHash,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present_root"
    )]
    reference_workspace: Option<ObjectHash>,
}
fn present_root<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> std::result::Result<Option<ObjectHash>, D::Error> {
    ObjectHash::deserialize(d).map(Some)
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct NativeOrigin {
    kind: String,
    schema_version: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Manifest {
    schema_version: String,
    authority_hash_schema: String,
    project_id: ProjectId,
    language_id: LanguageId,
    history_head: HistoryHead,
    state_semantic_hash: FiniteStateSemanticHash,
    roots: Roots,
    origin: NativeOrigin,
    project_authority_hash: FiniteAuthorityHash,
}
impl Manifest {
    fn new(project: &FiniteProject, o: &FiniteObjects) -> Result<Self> {
        let (manifest_schema, authority_schema) = if project.is_reference_format() {
            (MANIFEST_SCHEMA_V6, AUTHORITY_SCHEMA_V6)
        } else if project.has_lexical_history() {
            (MANIFEST_SCHEMA_V5, AUTHORITY_SCHEMA_V5)
        } else if project.is_configured() {
            (MANIFEST_SCHEMA_V4, AUTHORITY_SCHEMA_V4)
        } else if project.has_canon_history() {
            (MANIFEST_SCHEMA_V3, AUTHORITY_SCHEMA_V3)
        } else if project.is_branched() {
            (MANIFEST_SCHEMA_V2, AUTHORITY_SCHEMA_V2)
        } else {
            (MANIFEST_SCHEMA, AUTHORITY_SCHEMA)
        };
        let mut value = Self {
            schema_version: manifest_schema.into(),
            authority_hash_schema: authority_schema.into(),
            project_id: project.project_id().clone(),
            language_id: project.language_id().clone(),
            history_head: project.head().clone(),
            state_semantic_hash: project.state_hash().clone(),
            roots: Roots {
                history: o.history.hash().clone(),
                proof: o.proof.hash().clone(),
                dependencies: o.dependencies.hash().clone(),
                ledger: o.ledger.hash().clone(),
                samples: o.samples.hash().clone(),
                usage_corpus: usage().hash().clone(),
                reference_workspace: o.reference_workspace.as_ref().map(|o| o.hash().clone()),
            },
            origin: NativeOrigin {
                kind: "native".into(),
                schema_version: manifest_schema.into(),
            },
            project_authority_hash: FiniteAuthorityHash::parse("0".repeat(64))?,
        };
        value.project_authority_hash = value.authority()?;
        Ok(value)
    }
    fn authority(&self) -> Result<FiniteAuthorityHash> {
        // Value is safe here only after closed typed parsing. All keys are fixed
        // ASCII and all leaves strings, so recursive key sort is the RFC8785 subset.
        fn sorted(v: serde_json::Value) -> Result<serde_json::Value> {
            match v {
                serde_json::Value::Object(map) => {
                    let map: std::collections::BTreeMap<_, _> = map
                        .into_iter()
                        .map(|(k, v)| Ok((k, sorted(v)?)))
                        .collect::<Result<_>>()?;
                    Ok(serde_json::Value::Object(map.into_iter().collect()))
                }
                serde_json::Value::String(_) | serde_json::Value::Null => Ok(v),
                _ => Err(invalid(
                    "manifest canonicalization requires string/null/object",
                )),
            }
        }
        let mut value = serde_json::to_value(self).map_err(|e| invalid(e.to_string()))?;
        value
            .as_object_mut()
            .expect("manifest struct")
            .remove("projectAuthorityHash");
        let mut bytes = self.authority_hash_schema.as_bytes().to_vec();
        bytes.push(0);
        bytes.extend(json(&sorted(value)?)?);
        Ok(FiniteAuthorityHash::parse(sha256_hex(&bytes))?)
    }
    fn validate(&self) -> Result<()> {
        if !matches!(
            (
                self.schema_version.as_str(),
                self.authority_hash_schema.as_str()
            ),
            (MANIFEST_SCHEMA, AUTHORITY_SCHEMA)
                | (MANIFEST_SCHEMA_V2, AUTHORITY_SCHEMA_V2)
                | (MANIFEST_SCHEMA_V3, AUTHORITY_SCHEMA_V3)
                | (MANIFEST_SCHEMA_V4, AUTHORITY_SCHEMA_V4)
                | (MANIFEST_SCHEMA_V5, AUTHORITY_SCHEMA_V5)
                | (MANIFEST_SCHEMA_V6, AUTHORITY_SCHEMA_V6)
        ) || self.origin.kind != "native"
            || self.origin.schema_version != self.schema_version
            || self.authority()? != self.project_authority_hash
            || self.roots.usage_corpus != *usage().hash()
            || self.roots.reference_workspace.is_some()
                != (self.schema_version == MANIFEST_SCHEMA_V6)
        {
            return Err(invalid(
                "manifest version, native origin, usage root or authority mismatch",
            ));
        }
        Ok(())
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        let value: Self = parse(bytes)?;
        value.validate()?;
        if json(&value)? != bytes {
            return Err(invalid("noncanonical manifest bytes"));
        }
        Ok(value)
    }
}
fn usage() -> CanonicalObject {
    CanonicalObject::from_bytes(EMPTY_USAGE.to_vec())
}

#[derive(Debug, Clone)]
pub struct LoadedFiniteProject {
    pub project: FiniteProject,
    pub authority: FiniteAuthorityHash,
}
#[derive(Debug, Clone)]
pub struct FiniteSaveOutcome {
    /// Current project even when this acknowledges an older operation retry.
    pub loaded: LoadedFiniteProject,
    pub original_result: LedgerResult,
    pub replayed: bool,
    /// Publication was synced and reloaded successfully. A housekeeping failure
    /// must not turn that known commit into an invitation to submit new intent.
    pub cleanup_warning: Option<String>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecoveryOutcome {
    NoPendingPublication,
    NotPublished,
    Committed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
enum Phase {
    Preparing,
    Prepared,
    Attempting,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Recovery {
    schema_version: String,
    phase: Phase,
    // Required field: its absence cannot be silently interpreted as a new root.
    #[serde(deserialize_with = "required_option")]
    pre_manifest: Option<String>,
    post_manifest: String,
    request: FiniteRequest,
    request_hash: RequestHash,
}
fn required_option<'de, D: serde::Deserializer<'de>, T: Deserialize<'de>>(
    d: D,
) -> std::result::Result<Option<T>, D::Error> {
    Option::<T>::deserialize(d)
}
impl Recovery {
    fn validate(&self) -> Result<(Option<Manifest>, Manifest)> {
        let expected = if self.request.command_schema == COMMAND_SCHEMA_V6 {
            RECOVERY_SCHEMA_V2
        } else {
            RECOVERY_SCHEMA
        };
        if self.schema_version != expected || self.request.request_hash()? != self.request_hash {
            return Err(invalid("recovery schema/request hash"));
        }
        let pre = self
            .pre_manifest
            .as_ref()
            .map(|s| Manifest::decode(s.as_bytes()))
            .transpose()?;
        let post = Manifest::decode(self.post_manifest.as_bytes())?;
        if (post.schema_version == MANIFEST_SCHEMA_V6) != (expected == RECOVERY_SCHEMA_V2) {
            return Err(invalid("recovery/project format mismatch"));
        }
        if self.request.project_id != post.project_id
            || self.request.language_id != post.language_id
            || self.request.expected_authority
                != pre.as_ref().map(|p| p.project_authority_hash.clone())
            || self.request.expected_history != pre.as_ref().map(|p| p.history_head.clone())
        {
            return Err(invalid("recovery request/pre/post scope"));
        }
        Ok((pre, post))
    }
}

#[derive(Debug, Clone)]
pub struct FiniteProjectStore {
    root: PathBuf,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Boundary {
    RecoveryRegistered,
    ObjectsSynced,
    CandidateSynced,
    Prepared,
    Attempting,
    Renamed,
    DirectorySynced,
    Reloaded,
    BeforeCleanup,
    CandidateRemoved,
    RecoveryRemoved,
    CleanupSynced,
}
impl FiniteProjectStore {
    /// No filesystem mutation. Only submit creates a missing project directory.
    pub fn new(root: impl Into<PathBuf>) -> Result<Self> {
        let root = root.into();
        if root.as_os_str().is_empty() {
            return Err(invalid("empty project directory"));
        }
        Ok(Self { root })
    }
    pub fn root(&self) -> &Path {
        &self.root
    }
    fn path(&self, name: &str) -> PathBuf {
        self.root.join(name)
    }
    fn check_root(&self) -> Result<()> {
        if !fs::symlink_metadata(&self.root)
            .map_err(io)?
            .file_type()
            .is_dir()
        {
            return Err(invalid("project root must be a directory, not a link"));
        }
        Ok(())
    }
    fn legacy_absent(&self) -> Result<()> {
        for n in [
            PROJECT_RECOVERY_FILE_NAME,
            PROJECT_MIGRATION_JOURNAL_FILE_NAME,
        ] {
            if present(&self.path(n))? {
                return Err(invalid(
                    "legacy recovery/migration artifacts require legacy handling",
                ));
            }
        }
        Ok(())
    }
    fn lease(&self) -> Result<crate::ProjectWriteLease> {
        self.check_root()?;
        // Canonical directory collapses relative/absolute aliases for the process
        // registry. Shared OS lease also coordinates the legacy store.
        let store = ProjectStore {
            root: fs::canonicalize(&self.root).map_err(io)?,
        };
        store.acquire_write_lease().map_err(|e| match e {
            crate::ProjectStorageError::WriteLocked { .. } => FiniteStorageError::WriteLocked,
            e => invalid(e.to_string()),
        })
    }
    pub fn load(&self) -> Result<LoadedFiniteProject> {
        let _lease = self.lease()?;
        self.legacy_absent()?;
        if present(&self.path(FINITE_RECOVERY_FILE_NAME))?
            || present(&self.path(FINITE_PREPARE_FILE_NAME))?
        {
            return Err(FiniteStorageError::RecoveryRequired(
                "pending publication; recover before loading".into(),
            ));
        }
        self.load_current()
    }
    fn load_current(&self) -> Result<LoadedFiniteProject> {
        let bytes = read(&self.path(PROJECT_FILE_NAME), MANIFEST_LIMIT)?;
        self.load_manifest(&Manifest::decode(&bytes)?)
    }
    fn load_manifest(&self, m: &Manifest) -> Result<LoadedFiniteProject> {
        m.validate()?;
        let dir = self.path("objects");
        check_directory(&dir)?;
        let object = |h: &ObjectHash| -> Result<CanonicalObject> {
            Ok(CanonicalObject::checked(
                read(&dir.join(h.as_str()), OBJECT_LIMIT)?,
                h,
            )?)
        };
        let objects = FiniteObjects {
            history: object(&m.roots.history)?,
            proof: object(&m.roots.proof)?,
            dependencies: object(&m.roots.dependencies)?,
            ledger: object(&m.roots.ledger)?,
            samples: object(&m.roots.samples)?,
            reference_workspace: m
                .roots
                .reference_workspace
                .as_ref()
                .map(object)
                .transpose()?,
        };
        if object(&m.roots.usage_corpus)?.bytes() != EMPTY_USAGE {
            return Err(invalid("usage corpus must be explicitly empty"));
        }
        let project =
            FiniteProject::load_objects_at(&objects, &m.history_head, &m.state_semantic_hash)?;
        if project.project_id() != &m.project_id || project.language_id() != &m.language_id {
            return Err(invalid("manifest/object identity mismatch"));
        }
        let expected_schema = if project.is_reference_format() {
            MANIFEST_SCHEMA_V6
        } else if project.has_lexical_history() {
            MANIFEST_SCHEMA_V5
        } else if project.is_configured() {
            MANIFEST_SCHEMA_V4
        } else if project.has_canon_history() {
            MANIFEST_SCHEMA_V3
        } else if project.is_branched() {
            MANIFEST_SCHEMA_V2
        } else {
            MANIFEST_SCHEMA
        };
        if m.schema_version != expected_schema {
            return Err(invalid("manifest/history/canon version mismatch"));
        }
        Ok(LoadedFiniteProject {
            project,
            authority: m.project_authority_hash.clone(),
        })
    }
    pub fn submit(&self, request: FiniteRequest) -> Result<FiniteSaveOutcome> {
        self.submit_with_hook(request, |_| Ok(()))
    }
    fn submit_with_hook(
        &self,
        request: FiniteRequest,
        mut hook: impl FnMut(Boundary) -> Result<()>,
    ) -> Result<FiniteSaveOutcome> {
        if !cfg!(target_os = "linux") {
            return Err(FiniteStorageError::UnsupportedPlatform);
        }
        request.validate()?;
        if !present(&self.root)? {
            fs::create_dir_all(&self.root).map_err(io)?;
        }
        let _lease = self.lease()?;
        self.legacy_absent()?;
        self.recover_unlocked()?;
        let pre = if present(&self.path(PROJECT_FILE_NAME))? {
            let bytes = read(&self.path(PROJECT_FILE_NAME), MANIFEST_LIMIT)?;
            let loaded = self.load_manifest(&Manifest::decode(&bytes)?)?;
            // Lookup precedes authority CAS: a committed retry may carry the old
            // expected authority, and must never republish its old result head.
            if let Some(entry) = loaded.project.lookup(&request)? {
                let original_result = entry.result.clone();
                return Ok(FiniteSaveOutcome {
                    loaded,
                    original_result,
                    replayed: true,
                    cleanup_warning: None,
                });
            }
            if request.expected_authority.as_ref() != Some(&loaded.authority) {
                return Err(FiniteStorageError::WriteConflict);
            }
            Some((bytes, loaded))
        } else {
            ensure_unoccupied_project_directory(&self.root).map_err(|e| invalid(e.to_string()))?;
            None
        };
        let tx = match &pre {
            Some((_, p)) => FiniteTransaction::apply(&p.project, request.clone())?,
            None => FiniteTransaction::create(request.clone())?,
        };
        if let Some((_, p)) = &pre {
            tx.project().verify_extension_of(&p.project)?;
        }
        let objects = tx.project().objects();
        let post = Manifest::new(tx.project(), &objects)?;
        let post_bytes = json(&post)?;
        let mut record = Recovery {
            schema_version: if request.command_schema == COMMAND_SCHEMA_V6 {
                RECOVERY_SCHEMA_V2
            } else {
                RECOVERY_SCHEMA
            }
            .into(),
            phase: Phase::Preparing,
            pre_manifest: pre
                .as_ref()
                .map(|(b, _)| String::from_utf8(b.clone()).expect("validated UTF8")),
            post_manifest: String::from_utf8(post_bytes.clone()).expect("JSON UTF8"),
            request_hash: request.request_hash()?,
            request,
        };
        record.validate()?;
        let record_bytes = json(&record)?;
        let mut largest_phase = record.clone();
        largest_phase.phase = Phase::Attempting;
        if post_bytes.len() as u64 > MANIFEST_LIMIT
            || json(&largest_phase)?.len() as u64 > RECOVERY_LIMIT
            || [
                &objects.history,
                &objects.proof,
                &objects.dependencies,
                &objects.ledger,
                &objects.samples,
            ]
            .into_iter()
            .chain(objects.reference_workspace.iter())
            .any(|o| o.bytes().len() as u64 > OBJECT_LIMIT)
        {
            return Err(invalid("candidate exceeds a bounded storage read limit"));
        }
        // Register before any objects/candidate names. A crash cannot leave a
        // legacy-admissible directory after finite preparation has begun.
        let preparation = (|| {
            exclusive_synced(&self.path(FINITE_RECOVERY_FILE_NAME), &record_bytes)?;
            sync_directory(&self.root)?;
            hook(Boundary::RecoveryRegistered)?;
            let dir = self.path("objects");
            if !present(&dir)? {
                fs::create_dir(&dir).map_err(io)?;
            }
            check_directory(&dir)?;
            for o in [
                &objects.history,
                &objects.proof,
                &objects.dependencies,
                &objects.ledger,
                &objects.samples,
                &usage(),
            ]
            .into_iter()
            .chain(objects.reference_workspace.iter())
            {
                install_object(&dir, o)?;
            }
            sync_directory(&dir)?;
            sync_directory(&self.root)?;
            hook(Boundary::ObjectsSynced)?;
            exclusive_synced(&self.path(FINITE_PREPARE_FILE_NAME), &post_bytes)?;
            sync_directory(&self.root)?;
            hook(Boundary::CandidateSynced)?;
            record.phase = Phase::Prepared;
            replace_synced(&self.path(FINITE_RECOVERY_FILE_NAME), &json(&record)?)?;
            hook(Boundary::Prepared)?;
            // Cooperative writers hold the shared lease. Also refuse a foreign
            // primary introduced during preparation instead of overwriting it.
            self.legacy_absent()?;
            let actual_pre = if present(&self.path(PROJECT_FILE_NAME))? {
                Some(read(&self.path(PROJECT_FILE_NAME), MANIFEST_LIMIT)?)
            } else {
                None
            };
            if actual_pre.as_deref() != record.pre_manifest.as_ref().map(|s| s.as_bytes()) {
                return Err(FiniteStorageError::RecoveryRequired(
                    "primary changed during preparation".into(),
                ));
            }
            if read(&self.path(FINITE_PREPARE_FILE_NAME), MANIFEST_LIMIT)? != post_bytes {
                return Err(FiniteStorageError::RecoveryRequired(
                    "candidate changed during preparation".into(),
                ));
            }
            record.phase = Phase::Attempting;
            replace_synced(&self.path(FINITE_RECOVERY_FILE_NAME), &json(&record)?)?;
            Ok(())
        })();
        preparation.map_err(|error: FiniteStorageError| match error {
            FiniteStorageError::RecoveryRequired(_) => error,
            _ => FiniteStorageError::NotPublished(error.to_string()),
        })?;
        // Every error from here has an unknown publication outcome. Keep the
        // record. Never remove primary or fall back to a last-valid snapshot.
        let published = (|| {
            hook(Boundary::Attempting)?;
            self.legacy_absent()?;
            if record.pre_manifest.is_none() {
                // First publication has no file to replace. A hard link is an
                // atomic no-replace publication of the already synced inode.
                // In particular a late foreign primary cannot be overwritten.
                fs::hard_link(
                    self.path(FINITE_PREPARE_FILE_NAME),
                    self.path(PROJECT_FILE_NAME),
                )
                .map_err(io)?;
            } else {
                // The lease coordinates every supported writer. This is not a
                // CAS against hostile editors that ignore the lease and race
                // the syscall; detect observed foreign edits and preserve them.
                if read(&self.path(PROJECT_FILE_NAME), MANIFEST_LIMIT)?.as_slice()
                    != record
                        .pre_manifest
                        .as_ref()
                        .expect("existing pre")
                        .as_bytes()
                {
                    return Err(invalid("primary changed immediately before replacement"));
                }
                fs::rename(
                    self.path(FINITE_PREPARE_FILE_NAME),
                    self.path(PROJECT_FILE_NAME),
                )
                .map_err(io)?;
            }
            hook(Boundary::Renamed)?;
            sync_directory(&self.root)?;
            hook(Boundary::DirectorySynced)?;
            if read(&self.path(PROJECT_FILE_NAME), MANIFEST_LIMIT)? != post_bytes {
                return Err(invalid("primary changed after publication"));
            }
            let loaded = self.load_manifest(&post)?;
            hook(Boundary::Reloaded)?;
            Ok(loaded)
        })();
        let loaded = published.map_err(|e: FiniteStorageError| {
            FiniteStorageError::CommitOutcomeUnknown(e.to_string())
        })?;
        let cleanup_warning = self
            .cleanup_with_hook(&record, &mut hook)
            .err()
            .map(|e| e.to_string());
        Ok(FiniteSaveOutcome {
            loaded,
            original_result: tx.result().clone(),
            replayed: false,
            cleanup_warning,
        })
    }
    pub fn recover(&self) -> Result<RecoveryOutcome> {
        if !cfg!(target_os = "linux") {
            return Err(FiniteStorageError::UnsupportedPlatform);
        }
        let _lease = self.lease()?;
        self.legacy_absent()?;
        self.recover_unlocked()
    }
    fn recover_unlocked(&self) -> Result<RecoveryOutcome> {
        let path = self.path(FINITE_RECOVERY_FILE_NAME);
        if !present(&path)? {
            if present(&self.path(FINITE_PREPARE_FILE_NAME))? {
                return Err(FiniteStorageError::RecoveryRequired(
                    "candidate without recovery record".into(),
                ));
            }
            return Ok(RecoveryOutcome::NoPendingPublication);
        }
        let attempt = (|| {
            let record: Recovery = parse(&read(&path, RECOVERY_LIMIT)?)?;
            let (pre, post) = record.validate()?;
            let primary = if present(&self.path(PROJECT_FILE_NAME))? {
                Some(read(&self.path(PROJECT_FILE_NAME), MANIFEST_LIMIT)?)
            } else {
                None
            };
            let outcome = if primary.as_deref() == Some(record.post_manifest.as_bytes()) {
                let loaded = self.load_manifest(&post)?;
                let entry = loaded
                    .project
                    .lookup(&record.request)?
                    .ok_or_else(|| invalid("post graph lacks committing request"))?;
                if entry.request.operation_id != record.request.operation_id
                    || entry.request.run_id != record.request.run_id
                {
                    return Err(invalid("recovery execution identity mismatch"));
                }
                if let Some(pre) = &pre {
                    loaded
                        .project
                        .verify_extension_of(&self.load_manifest(pre)?.project)?;
                }
                RecoveryOutcome::Committed
            } else if let (Some(actual), Some(expected), Some(pre)) =
                (&primary, &record.pre_manifest, &pre)
            {
                if actual != expected.as_bytes() {
                    return Err(invalid("foreign primary; preserve recovery"));
                }
                self.load_manifest(pre)?;
                RecoveryOutcome::NotPublished
            } else if primary.is_none() && pre.is_none() && record.phase != Phase::Attempting {
                RecoveryOutcome::NotPublished
            } else {
                return Err(invalid(
                    "missing/foreign primary; publication cannot be inferred",
                ));
            };
            self.cleanup(&record)?;
            Ok(outcome)
        })();
        attempt.map_err(|e: FiniteStorageError| FiniteStorageError::RecoveryRequired(e.to_string()))
    }
    fn cleanup(&self, record: &Recovery) -> Result<()> {
        self.cleanup_with_hook(record, &mut |_| Ok(()))
    }
    fn cleanup_with_hook(
        &self,
        record: &Recovery,
        hook: &mut impl FnMut(Boundary) -> Result<()>,
    ) -> Result<()> {
        hook(Boundary::BeforeCleanup)?;
        let candidate = self.path(FINITE_PREPARE_FILE_NAME);
        if present(&candidate)? {
            if read(&candidate, MANIFEST_LIMIT)? != record.post_manifest.as_bytes() {
                return Err(invalid("foreign candidate; preserve coordination records"));
            }
            fs::remove_file(candidate).map_err(io)?;
        }
        hook(Boundary::CandidateRemoved)?;
        fs::remove_file(self.path(FINITE_RECOVERY_FILE_NAME)).map_err(io)?;
        hook(Boundary::RecoveryRemoved)?;
        sync_directory(&self.root)?;
        hook(Boundary::CleanupSynced)
    }
}

fn present(path: &Path) -> Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(_) => Ok(true),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(io(e)),
    }
}
fn check_directory(path: &Path) -> Result<()> {
    if !fs::symlink_metadata(path).map_err(io)?.file_type().is_dir() {
        return Err(invalid("object directory is not a regular directory"));
    }
    Ok(())
}
fn read(path: &Path, limit: u64) -> Result<Vec<u8>> {
    let meta = fs::symlink_metadata(path).map_err(io)?;
    if !meta.file_type().is_file() || meta.len() > limit {
        return Err(invalid(format!(
            "nonregular or oversized artifact: {}",
            path.display()
        )));
    }
    let file = File::open(path).map_err(io)?;
    let opened = file.metadata().map_err(io)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if meta.dev() != opened.dev() || meta.ino() != opened.ino() {
            return Err(invalid("artifact changed while opening"));
        }
    }
    if !opened.is_file() {
        return Err(invalid("opened artifact is not regular"));
    }
    let mut bytes = Vec::new();
    file.take(limit + 1).read_to_end(&mut bytes).map_err(io)?;
    if bytes.len() as u64 > limit {
        return Err(invalid("artifact grew beyond read limit"));
    }
    Ok(bytes)
}
fn sync_directory(path: &Path) -> Result<()> {
    File::open(path).and_then(|f| f.sync_all()).map_err(io)
}
fn exclusive_synced(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut f = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(io)?;
    f.write_all(bytes).map_err(io)?;
    f.sync_all().map_err(io)
}
fn replace_synced(path: &Path, bytes: &[u8]) -> Result<()> {
    let temp = temporary_path_for(path);
    exclusive_synced(&temp, bytes)?;
    fs::rename(&temp, path).map_err(io)?;
    sync_directory(path.parent().expect("artifact parent"))
}
fn install_object(dir: &Path, object: &CanonicalObject) -> Result<()> {
    let destination = dir.join(object.hash().as_str());
    if present(&destination)? {
        if read(&destination, OBJECT_LIMIT)? != object.bytes() {
            return Err(invalid("immutable object collision/corruption"));
        }
        return Ok(());
    }
    if object.bytes().len() as u64 > OBJECT_LIMIT {
        return Err(invalid("object exceeds storage limit"));
    }
    let temp = temporary_path_for(&destination);
    exclusive_synced(&temp, object.bytes())?;
    // Hard-link publishes a complete synced inode without ever overwriting a
    // preexisting hash name, unlike rename on a shared immutable namespace.
    match fs::hard_link(&temp, &destination) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
            if read(&destination, OBJECT_LIMIT)? != object.bytes() {
                return Err(invalid("concurrent immutable object mismatch"));
            }
        }
        Err(e) => return Err(io(e)),
    }
    fs::remove_file(temp).map_err(io)
}

#[cfg(test)]
mod tests;
