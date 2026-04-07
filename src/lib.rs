pub mod cli;
pub mod db;
pub mod init;
pub mod llm_index;
pub mod reader;
pub mod serv;
pub mod matrix;
use arrow_schema::ArrowError;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::{io, str::Utf8Error};
use xml;

#[derive(Debug)]
pub enum IndexerError {
    IO(io::Error),
    XML(xml::reader::Error),
    Utf8(Utf8Error),
    HTTP(reqwest::Error),
    DB(lancedb::Error),
    PDF(pdf_extract::OutputError),
    Arrow(ArrowError),
    Json(serde_json::Error),
}

impl From<serde_json::Error> for IndexerError {
    fn from(value: serde_json::Error) -> Self {
        IndexerError::Json(value)
    }
}

impl From<xml::reader::Error> for IndexerError {
    fn from(value: xml::reader::Error) -> Self {
        IndexerError::XML(value)
    }
}

impl From<io::Error> for IndexerError {
    fn from(value: io::Error) -> Self {
        IndexerError::IO(value)
    }
}

impl From<Utf8Error> for IndexerError {
    fn from(value: Utf8Error) -> Self {
        IndexerError::Utf8(value)
    }
}

impl From<reqwest::Error> for IndexerError {
    fn from(value: reqwest::Error) -> Self {
        IndexerError::HTTP(value)
    }
}

impl From<lancedb::Error> for IndexerError {
    fn from(value: lancedb::Error) -> Self {
        IndexerError::DB(value)
    }
}

impl From<pdf_extract::OutputError> for IndexerError {
    fn from(value: pdf_extract::OutputError) -> Self {
        IndexerError::PDF(value)
    }
}

impl From<ArrowError> for IndexerError {
    fn from(value: ArrowError) -> Self {
        IndexerError::Arrow(value)
    }
}

pub fn sanitize_table_name(dir_path: &str) -> String {
    let readable: String = dir_path
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || ch == '_' || ch == '-' || ch == '.' {
                ch
            } else {
                '_'
            }
        })
        .collect();

    let readable = readable
        .split('_')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("_")
        .to_lowercase();

    let mut hasher = DefaultHasher::new();
    dir_path.hash(&mut hasher);
    let hash = hasher.finish();

    format!("{readable}_{hash:x}")
}

