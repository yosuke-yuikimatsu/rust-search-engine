use clap::Parser;
use search_engine::cli::{self, Commands};
use search_engine::db::create_table_with_embedding_index;
use search_engine::init::init;
use search_engine::llm_index::embed_dir;
use search_engine::{sanitize_table_name, serv};
use tiny_http::Server;

#[tokio::main]
async fn main() {
    let cli = cli::Cli::parse();

    match cli.command {
        Commands::Index(args) => {
            let dir_path = args.dir_path;
            let db_name = args.db_name;
            let db = init(&db_name).await;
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

            let dir_path_safe = sanitize_table_name(&dir_path);
            let table =
                match create_table_with_embedding_index(&db, &dir_path_safe, embed_table).await {
                    Ok(table) => {
                        println!("table {dir_path} successfully created and indexed");
                        table
                    }
                    Err(e) => {
                        eprintln!("Failed to create embedding table for {dir_path_safe} - {e:?}");
                        std::process::exit(1);
                    }
                };

            println!("id of the table is {}", table.id())
        }
        Commands::Search(_) => {
            todo!()
        }
        Commands::Serve(args) => {
            let db_name = args.db_name;
            let db = init(&db_name).await;
            let port = args.address;
            let address = format!("127.0.0.1:{port}");
            let server = Server::http(&address).unwrap();

            println!("Listening at http://{address}/");

            for request in server.incoming_requests() {
                match serv::serve_request(request, &db).await {
                    Ok(_) => {}
                    Err(e) => {
                        eprintln!("Failed to serve request : {e:?}")
                    }
                }
            }
        }
    }
}
