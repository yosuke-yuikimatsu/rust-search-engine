use crate::{db::connect_to_db, llm_index::ensure_embedder_running};
use std::process::{Command, exit};

pub async fn init(db_name: &str) -> lancedb::Connection {
    let db = match connect_to_db(db_name).await {
        Ok(db) => {
            println!("Connected to db successfully");
            db
        }
        Err(e) => {
            eprintln!("Failed to connect to db - {e:?}");
            exit(1);
        }
    };

    println!("Embedder is listening on 6060");
    match ensure_embedder_running().await {
        Ok(()) => {
            println!("Emebbder is healthy and running")
        }
        Err(e) => {
            eprintln!("Failed to start embedder - {e:?}");
            eprintln!(
                "{}",
                String::from_utf8_lossy(
                    &Command::new("docker")
                        .args(["logs", "embedder"])
                        .output()
                        .unwrap()
                        .stdout
                )
            );
            exit(1);
        }
    }

    db
}
