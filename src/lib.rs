pub mod db;
pub mod index;
pub mod info;
pub mod lexer;
pub mod llm_index;
pub mod serv;
pub mod tf_idf;
use std::{io, str::Utf8Error};
use xml;

#[derive(Debug)]
pub enum IndexerError {
    IO(io::Error),
    XML(xml::reader::Error),
    Utf8(Utf8Error),
    HTTP(reqwest::Error),
    DB(lancedb::Error),
    PDF(pdf_extract::OutputError)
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