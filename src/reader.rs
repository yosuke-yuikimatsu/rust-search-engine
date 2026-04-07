use crate::IndexerError;
use std::ffi::OsStr;
use std::fs::{self, File};
use std::path::Path;
use xml;

pub fn read_entire_xml_file<P: AsRef<Path>>(file_path: P) -> Result<String, IndexerError> {
    let file = File::open(file_path)?;
    let er = xml::EventReader::new(file);
    let mut text = String::new();
    for event in er {
        if let xml::reader::XmlEvent::Characters(t) = event? {
            text.push_str(&t);
            text.push_str(" ");
        }
    }
    Ok(text)
}

pub fn read_entire_pdf_file<P: AsRef<Path>>(file_path: P) -> Result<String, IndexerError> {
    let bytes = fs::read(file_path)?;
    let output = pdf_extract::extract_text_from_mem(&bytes)?;
    Ok(output)
}

pub fn read_code<P: AsRef<Path>>(file_path: P) -> Result<String, IndexerError> {
    let bytes = fs::read(file_path)?;
    let content = String::from_utf8_lossy(&bytes).to_string();
    Ok(content)
}

pub fn read_file<P: AsRef<OsStr> + AsRef<Path>>(file_path: P) -> Result<String, IndexerError> {
    let file_extension = Path::new(&file_path)
        .extension()
        .and_then(|res| res.to_str())
        .ok_or(IndexerError::IO(std::io::Error::other(
            "File has invalid extension",
        )))?;

    match file_extension {
        "xhtml" => read_entire_xml_file(file_path),
        "pdf" => read_entire_pdf_file(file_path),
        "py" | "cpp" | "js" | "c" | "go" | "rs" | "h" | "hpp" | "java" | "md" => {
            read_code(file_path)
        }
        _ => Err(IndexerError::IO(std::io::Error::other(
            "Unsupported file format",
        ))),
    }
}
