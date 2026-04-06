use search_engine::db::{connect_to_db, create_table_with_embedding_index};
use search_engine::llm_index::{embed_dir, ensure_embedder_running};
use search_engine::{index, info, serv};
use std::env;
use std::fs;

use tiny_http::Server;

#[tokio::main]
async fn main() {
    let mut args = env::args();

    args.next().unwrap();

    match args.next().expect("No arguments provided").as_str() {
        "index_llm" => {
            let dir_path = args.next().expect("No dir provided");
            let db_name = "lancedb_data";
            let db = match connect_to_db(db_name).await {
                Ok(res) => res,
                Err(e) => {
                    eprintln!("Failed to connect to db : {db_name}  - {e:?}");
                    std::process::exit(1);
                }
            };

            match ensure_embedder_running().await {
                Ok(()) => {
                    println!("Embedder is ready");
                }
                Err(e) => {
                    eprintln!("Embedder failed to start - {e:?}");
                }
            };
            let mut embed_table = Vec::new();
            match embed_dir(&dir_path, &mut embed_table).await {
                Ok(_) => {
                    println!("{dir_path} successfully embedded");
                }
                Err(e) => {
                    eprintln!("Failed to embed directory : {dir_path} - {e:?}");
                    std::process::exit(1);
                }
            };

            let table = match create_table_with_embedding_index(&db, &dir_path, embed_table).await {
                Ok(table) => {
                    println!("table {dir_path} successfully created and indexed");
                    table
                }
                Err(e) => {
                    eprintln!("Failed to create embedding table for {dir_path} - {e:?}");
                    std::process::exit(1);
                }
            };

            println!("id of the table is {}", table.id())
        }
        "search" => {
            todo!()
        }
        "index" => {
            let arg = args.next().expect("No dir provided");
            let dir_path = std::path::Path::new(&arg);
            let mut tfi = index::TermFreqIndex::new();
            index::index_dir(dir_path, &mut tfi).expect("Failed to index directory");

            let safe_name = dir_path.to_string_lossy().replace('/', "_");
            let index_path = format!("indexed_{safe_name}.json");
            let handle = fs::File::create(index_path).expect("Failed to create file");

            serde_json::to_writer(handle, &tfi).expect("Failed to serialize");
        }

        "help" => info::usage(),

        "serve" => {
            let path_to_index = args.next().expect("No index provided");
            let address = args.next().unwrap_or(String::from("127.0.0.1:6969"));
            let server = Server::http(&address).unwrap();

            println!("Listening at http://{address}/");

            let tf_idx = match index::open_index(path_to_index) {
                Ok(res) => res,
                Err(e) => {
                    eprintln!("Failed to open index file : {e:?}");
                    std::process::exit(1);
                }
            };

            for request in server.incoming_requests() {
                match serv::serve_request(request, &tf_idx).await {
                    Ok(_) => {}
                    Err(e) => {
                        eprintln!("Failed to serve request : {e:?}")
                    }
                }
            }
        }

        _ => {
            println!("Incorrect Arguments");
            info::usage();
            std::process::exit(1);
        }
    }
    // search_engine::index_dir("docs.gl/el3").unwrap();
}
