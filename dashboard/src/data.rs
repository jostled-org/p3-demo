use serde::Deserialize;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum DatasetError {
    #[error("Invalid dashboard data: {0}")]
    Json(#[from] serde_json::Error),
    #[error("Unsupported dashboard schema {0}")]
    Schema(u32),
    #[error("No revisions in the analysis")]
    Empty,
    #[error("Invalid revision or finding reference at index {0}")]
    Revision(usize),
    #[error("Invalid source location at finding {0}")]
    Location(usize),
}

#[derive(Deserialize)]
pub struct Dataset {
    schema: u32,
    pub analyzer: Box<str>,
    pub(crate) history: Box<[Revision]>,
    pub(crate) sites: Box<[Finding]>,
}

#[derive(Deserialize)]
pub struct Revision {
    pub hash: Box<str>,
    pub date: Box<str>,
    pub title: Box<str>,
    pub scan: Option<Scan>,
}

#[derive(Deserialize)]
pub struct Scan {
    pub rows: Box<[usize]>,
    pub verdicts: Box<[Box<str>]>,
    #[serde(default)]
    pub introduced: Box<[Box<str>]>,
    #[serde(default)]
    pub dropped: Box<[Box<str>]>,
}

pub type TokenLine = Box<[(usize, Box<str>)]>;

#[derive(Deserialize)]
pub struct Finding {
    pub path: Box<str>,
    pub line: usize,
    pub first: usize,
    pub lines: Box<[Box<str>]>,
    #[serde(default)]
    pub roles: Box<[TokenLine]>,
    pub cap: Box<str>,
    pub origin: Box<str>,
    pub evidence: Box<str>,
}

impl Finding {
    pub(crate) fn same_match(&self, other: &Self) -> bool {
        self.path == other.path
            && self.cap == other.cap
            && self.origin == other.origin
            && self.evidence == other.evidence
    }

    fn valid(&self) -> bool {
        self.first > 0
            && self.line >= self.first
            && self.line - self.first < self.lines.len()
            && !self.cap.is_empty()
            && self
                .path
                .split('/')
                .all(|part| !matches!(part, "" | "." | ".."))
            && self
                .path
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"/._-".contains(&c))
    }
}

impl Dataset {
    pub fn parse(json: &str) -> Result<Self, DatasetError> {
        let data: Self = serde_json::from_str(json)?;
        if data.schema != 1 {
            return Err(DatasetError::Schema(data.schema));
        }
        if data.history.is_empty() {
            return Err(DatasetError::Empty);
        }
        if let Some(index) = data.sites.iter().position(|site| !site.valid()) {
            return Err(DatasetError::Location(index));
        }
        for (i, rev) in data.history.iter().enumerate() {
            let valid_ids = rev
                .scan
                .as_ref()
                .is_none_or(|scan| scan.rows.iter().all(|&id| id < data.sites.len()));
            if !valid_ids
                || rev.hash.len() != 40
                || !rev.hash.bytes().all(|b| b.is_ascii_hexdigit())
            {
                return Err(DatasetError::Revision(i));
            }
        }
        Ok(data)
    }
}
