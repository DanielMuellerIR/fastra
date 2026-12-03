use crate::{
    code_explanation::valid_relative_path,
    local_control::{Failure, Selection},
};
use serde::{Deserialize, Deserializer, Serialize};
use std::collections::BTreeSet;

pub const MAX_MANIFEST_BYTES: usize = 65_536;
pub const MAX_BLOB_BYTES: usize = 262_144;
pub const MAX_TOTAL_BYTES: usize = 2 * 1024 * 1024;
pub const MAX_REVIEW_FILES: usize = 8;
pub const MAX_CHANGED_FILES: usize = 128;
pub const MAX_FINDINGS: usize = 12;

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Repository {
    pub work_tree: String,
    pub git_directory: String,
    pub device: String,
    pub inode: String,
    pub object_format: String,
}

#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Source {
    pub path: String,
    #[serde(rename = "blobOID")]
    pub blob_oid: String,
    pub sha256: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FilePair {
    #[serde(deserialize_with = "present_nullable")]
    pub old: Option<Source>,
    #[serde(deserialize_with = "present_nullable")]
    pub new: Option<Source>,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Side {
    Old,
    New,
}

impl Side {
    pub fn index(self) -> usize {
        match self {
            Self::Old => 0,
            Self::New => 1,
        }
    }
}

impl FilePair {
    pub fn source(&self, side: Side) -> Option<&Source> {
        match side {
            Side::Old => self.old.as_ref(),
            Side::New => self.new.as_ref(),
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Finding {
    pub file: usize,
    pub side: Side,
    pub title: String,
    pub text: String,
    #[serde(deserialize_with = "crate::json_integer::i64")]
    pub location: i64,
    #[serde(deserialize_with = "crate::json_integer::i64")]
    pub length: i64,
}

impl Finding {
    pub fn selection(&self) -> Selection {
        Selection {
            location: self.location,
            length: self.length,
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Manifest {
    pub schema_version: u32,
    pub title: String,
    pub repository: Repository,
    #[serde(rename = "commitOID")]
    pub commit_oid: String,
    #[serde(rename = "parentOID", deserialize_with = "present_nullable")]
    pub parent_oid: Option<String>,
    pub files: Vec<FilePair>,
    pub findings: Vec<Finding>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Position {
    #[serde(rename = "commitOID")]
    pub commit_oid: String,
    #[serde(rename = "parentOID", skip_serializing_if = "Option::is_none")]
    pub parent_oid: Option<String>,
    pub path: String,
    pub side: Side,
    #[serde(rename = "blobOID")]
    pub blob_oid: String,
    pub finding: usize,
}

fn present_nullable<'de, D, T>(decoder: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::deserialize(decoder)
}

fn absolute(path: &str) -> bool {
    path.starts_with('/') && !path.contains('\0') && path.len() <= 16_384
}

fn natural(value: &str) -> bool {
    value
        .parse::<u64>()
        .is_ok_and(|number| number.to_string() == value)
}

fn hex(value: &str, width: usize) -> bool {
    value.len() == width
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn text(value: &str, limit: usize) -> bool {
    !value.trim().is_empty() && value.len() <= limit && !value.contains('\0')
}

impl Manifest {
    pub fn parse(bytes: &[u8]) -> Result<Self, Failure> {
        if bytes.len() > MAX_MANIFEST_BYTES {
            return Err(Failure::new("reviewLimit"));
        }
        let manifest: Self =
            serde_json::from_slice(bytes).map_err(|_| Failure::new("invalidReview"))?;
        let width = match manifest.repository.object_format.as_str() {
            "sha1" => 40,
            "sha256" => 64,
            _ => return Err(Failure::new("invalidReview")),
        };
        if manifest.schema_version != 1
            || !text(&manifest.title, 800)
            || !absolute(&manifest.repository.work_tree)
            || !absolute(&manifest.repository.git_directory)
            || !natural(&manifest.repository.device)
            || !natural(&manifest.repository.inode)
            || !hex(&manifest.commit_oid, width)
            || manifest
                .parent_oid
                .as_ref()
                .is_some_and(|id| !hex(id, width) || *id == manifest.commit_oid)
            || manifest.files.is_empty()
            || manifest.findings.is_empty()
        {
            return Err(Failure::new("invalidReview"));
        }
        if manifest.files.len() > MAX_REVIEW_FILES || manifest.findings.len() > MAX_FINDINGS {
            return Err(Failure::new("reviewLimit"));
        }
        let mut old_paths = BTreeSet::new();
        let mut new_paths = BTreeSet::new();
        for pair in &manifest.files {
            if pair.old.is_none() && pair.new.is_none() {
                return Err(Failure::new("invalidReview"));
            }
            for (source, paths) in [
                (pair.old.as_ref(), &mut old_paths),
                (pair.new.as_ref(), &mut new_paths),
            ] {
                if let Some(source) = source {
                    if !valid_relative_path(&source.path)
                        || !hex(&source.blob_oid, width)
                        || !hex(&source.sha256, 64)
                        || !paths.insert(&source.path)
                    {
                        return Err(Failure::new("invalidReview"));
                    }
                }
            }
        }
        for finding in &manifest.findings {
            if !text(&finding.title, 800)
                || !text(&finding.text, 16_384)
                || manifest
                    .files
                    .get(finding.file)
                    .and_then(|pair| pair.source(finding.side))
                    .is_none()
            {
                return Err(Failure::new("invalidReview"));
            }
            if finding.location < 0
                || finding.length <= 0
                || finding.location.checked_add(finding.length).is_none()
            {
                return Err(Failure::new("invalidRange"));
            }
        }
        Ok(manifest)
    }

    pub fn position(&self, index: usize) -> Option<Position> {
        let finding = self.findings.get(index)?;
        let source = self.files.get(finding.file)?.source(finding.side)?;
        Some(Position {
            commit_oid: self.commit_oid.clone(),
            parent_oid: self.parent_oid.clone(),
            path: source.path.clone(),
            side: finding.side,
            blob_oid: source.blob_oid.clone(),
            finding: index + 1,
        })
    }
}
