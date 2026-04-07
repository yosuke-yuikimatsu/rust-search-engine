use reqwest::Client;
use std::fmt::Debug;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;
use tokio::time::sleep;
use crate::matrix::Matrix;

use crate::IndexerError;
use crate::reader::read_file;

pub fn split_into_chunks(s: &str, chunk_size : usize) -> Vec<String> {
    let mut chunks = Vec::new();
    let mut start = 0;

    while start < s.len() && chunks.len() < 8 {
        let mut end = (start + chunk_size).min(s.len());

        while end < s.len() && !s.is_char_boundary(end) {
            end -= 1;
        }

        chunks.push(s[start..end].to_string());
        start = end;
    }

    chunks
}

pub async fn ensure_embedder_running() -> Result<(), IndexerError> {
    // if container is already running then proceed to building embeddings
    if embedder_responds().await {
        return Ok(());
    }

    // Double check if it is down or does not exist
    let container_exists = Command::new("docker")
        .args(["ps", "-a", "--format", "{{.Names}}"])
        .output()?;

    let status;
    let names = String::from_utf8_lossy(&container_exists.stdout);
    if names.lines().any(|x| x == "embedder") {
        status = Command::new("docker")
            .args(["start", "embedder"])
            .status()?;

        if !status.success() {
            return Err(IndexerError::IO(std::io::Error::other(format!(
                "Start container exited with non-zero status - {status}"
            ))));
        }
    } else {
        status = Command::new("docker")
            .args([
                "run",
                "-d",
                "--name",
                "embedder",
                "-p",
                "6060:80",
                "-v",
                "./data:/data",
                "ghcr.io/huggingface/text-embeddings-inference:cpu-1.9",
                "--model-id",
                "Qwen/Qwen3-Embedding-0.6B",
            ])
            .status()?;
    }

    if !status.success() {
        return Err(IndexerError::IO(std::io::Error::other(format!(
            "Start container exited with non-zero status - {status}"
        ))));
    }

    for _ in 0..60 {
        if embedder_responds().await {
            return Ok(());
        }
        sleep(Duration::from_secs(2)).await;
    }

    Err(IndexerError::IO(std::io::Error::other(
        "Emebedder failed to start in time",
    )))
}

async fn embedder_responds() -> bool {
    match reqwest::get("http://127.0.0.1:6060/docs").await {
        Ok(response) => response.status().is_success(),
        Err(_) => false,
    }
}

pub async fn embed_batch(text: &[String]) -> Result<Vec<Vec<f32>>, IndexerError> {
    let client: Client = Client::new();

    let resp = client
        .post("http://127.0.0.1:6060/embed")
        .json(&serde_json::json!({ "inputs": text }))
        .send()
        .await?
        .error_for_status()?;

    let embedding: Vec<Vec<f32>> = resp
        .json()
        .await
        .map_err(|e| {
            eprintln!("Embedder returned not Vec<f32> - {e}");
            return IndexerError::HTTP(e);
        })
        .unwrap();
    Ok(embedding)
}

pub async fn embed_dir<P: AsRef<Path> + Debug>(
    dir_path: P,
    embed_table: &mut Vec<(PathBuf, Vec<f32>)>,
) -> Result<(), IndexerError> {
    println!("embedding dir : {dir_path:#?}");
    let dir = fs::read_dir(&dir_path)?;

    for file in dir {
        let file = file?;
        let file_path = file.path();
        let file_type = file.file_type()?;
        if file_type.is_dir() {
            Box::pin(embed_dir(&file_path, embed_table)).await?;
        } else if !file_type.is_file() {
            println!("{file_path:#?} is not currently supported");
            continue;
        } else {
            let parsed_file = match read_file(&file_path) {
                Ok(data) => data,
                Err(e) => {
                    eprintln!(
                        "Failed to read file {path_to_file} - {e:?}",
                        path_to_file = file_path.to_str().unwrap_or("unrecognized path")
                    );
                    continue;
                }
            };

            

            if parsed_file.is_empty() {
                continue;
            }

            let chunks = split_into_chunks(&parsed_file, 4096);

            let embedding = Matrix::new(embed_batch(&chunks)
                .await?).sum_rows();
            embed_table.push((file_path, embedding));
        }
    }

    Ok(())
}
