use crate::IndexerError;
use crate::lexer::Lexer;
use std::collections::HashMap;
use std::fmt::Debug;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use xml;
use std::ffi::OsStr;

pub type TF = HashMap<String, usize>;
pub type TermFreqIndex = HashMap<PathBuf, TF>;

pub fn index_document(file_path: &PathBuf) -> Result<HashMap<String, usize>, IndexerError> {
    let content: Vec<char> = read_file(&file_path)?.chars().collect();
    let lexer = Lexer::new(&content);

    let mut tf = TF::new();
    for token in lexer {
        if let Some(freq) = tf.get_mut(&token) {
            *freq += 1;
        } else {
            tf.insert(token, 1);
        }
    }

    Ok(tf)
}

pub fn count_indexes<P: AsRef<Path>>(file_path: P) -> Result<usize, IndexerError> {
    let handle = File::open(file_path)?;
    let deserializer: TermFreqIndex =
        serde_json::from_reader(handle).expect("Failed to deserialize json");
    Ok(deserializer.len())
}

pub fn open_index<P: AsRef<Path>>(file_path: P) -> Result<TermFreqIndex, IndexerError> {
    let handle = File::open(file_path)?;
    let deserializer: TermFreqIndex =
        serde_json::from_reader(handle).expect("Failed to deserialize json");
    Ok(deserializer)
}

pub fn index_dir<P: AsRef<Path> + Debug>(
    dir_path: P,
    tfi: &mut TermFreqIndex,
) -> Result<(), IndexerError> {
    println!("Indexing : {dir_path:#?}");
    let dir = fs::read_dir(&dir_path)?;
    for file in dir {
        let file = file?;
        let file_path = file.path();
        let file_type = file.file_type()?;

        if file_type.is_dir() {
            index_dir(&file_path, tfi)?
        } else if file_type.is_file() {
            match index_document(&file_path) {
                Ok(index) => {
                    tfi.insert(file_path, index);
                }
                Err(_) => {
                    eprintln!("Failed to index file : {file_path:#?}")
                }
            }
        } else {
            eprintln!("{file_type:?} is not currently supported")
        }
    }

    Ok(())
}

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

pub fn read_entire_pdf_file<P : AsRef<Path>>(file_path : P) -> Result<String, IndexerError> {
    let bytes = fs::read(file_path)?;
    let output = pdf_extract::extract_text_from_mem(&bytes)?;
    Ok(output)
}

pub fn read_file<P : AsRef<OsStr> + AsRef<Path>>(file_path: P) -> Result<String, IndexerError> {
    let file_extension = Path::new(&file_path)
        .extension()
        .and_then(|res| res.to_str())
        .ok_or(IndexerError::IO(std::io::Error::other(
            "File has invalid extension",
        )))?;

    match file_extension {
        "xhtml" => read_entire_xml_file(file_path),
        "pdf" => read_entire_pdf_file(file_path),
        _ => todo!() 
    }
}
