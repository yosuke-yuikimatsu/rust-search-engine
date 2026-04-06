use crate::db::connect_to_db;
use crate::index::TermFreqIndex;
use crate::lexer::Lexer;
use crate::llm_index::{embed_batch, ensure_embedder_running};
use arrow_array::StringArray;
use futures_util::TryStreamExt;
use lancedb::query::ExecutableQuery;
use std::fs::File;
use tiny_http::{Header, Method, Request, Response, StatusCode};

use std::path::PathBuf;

use crate::IndexerError;
use crate::tf_idf::{idf, tf};

fn serve_static_file(
    request: Request,
    file_path: &str,
    content_type: &str,
) -> Result<(), IndexerError> {
    let content_type =
        Header::from_bytes("Content-Type", content_type).expect("No garbage in the header");
    let reposnse = Response::from_file(File::open(file_path)?).with_header(content_type);
    request.respond(reposnse)?;
    Ok(())
}

fn serve_404(request: Request) -> Result<(), IndexerError> {
    request.respond(Response::from_string("Not found").with_status_code(StatusCode(404)))?;
    Ok(())
}

pub async fn serve_request(
    mut request: Request,
    tf_index: &TermFreqIndex,
) -> Result<(), IndexerError> {
    println!(
        "INFO : received request! method : {:?}, url : {:?}",
        request.method(),
        request.url()
    );

    match (request.method(), request.url()) {
        (Method::Post, "/api/search_llm") => {
            let mut buffer = Vec::new();
            request.as_reader().read_to_end(&mut buffer)?;
            let body = vec![str::from_utf8(&buffer)?.to_string()];
            println!("the query is - {body:?}");
            match ensure_embedder_running().await {
                Ok(()) => {
                    println!("Embedder is ready");
                }
                Err(e) => {
                    eprintln!("Failed to start embedder - {e:?}");
                    return Err(e);
                }
            };
            let db = connect_to_db("lancedb_data").await?;
            let embedding = embed_batch(&body)
                .await?
                .into_iter()
                .flatten()
                .collect::<Vec<f32>>();

            let table = db.open_table("docs.gl").execute().await?;
            println!("Table opened successfully");

            let res = table
                .query()
                .nearest_to(embedding)?
                .execute()
                .await?
                .try_collect::<Vec<_>>()
                .await?;

            let mut response = String::new();

            for batch in res {
                let column = batch.column_by_name("file_path").unwrap();

                let paths = column
                    .as_any()
                    .downcast_ref::<StringArray>()
                    .expect("file_path must be Utf8");

                for path in paths.iter().flatten() {
                    response.push_str(path);
                    response.push('\n');
                }
            }
            println!("Request done");
            request.respond(Response::from_string(response))?;
        }
        (Method::Post, "/api/search") => {
            let mut buffer = Vec::new();
            request.as_reader().read_to_end(&mut buffer)?;
            let body = str::from_utf8(&buffer)?.chars().collect::<Vec<_>>();
            let mut result = Vec::<(&PathBuf, f32)>::new();

            // Precompute idf
            let idf_vec = Lexer::new(&body)
                .into_iter()
                .map(|token| idf(&token, &tf_index))
                .collect::<Vec<_>>();

            for (path, tf_table) in tf_index {
                let mut total_tf_idf = 0f32;
                for (idx, token) in Lexer::new(&body).enumerate() {
                    let tf = tf(&token, &tf_table);
                    total_tf_idf += tf * idf_vec[idx];
                    result.push((path, total_tf_idf));
                }
            }

            let mut reposnse_text = String::new();

            result.sort_by(|(_, res1), (_, res2)| {
                res1.partial_cmp(res2)
                    .expect("Failed to compare two floats. Rust...")
            });
            result.reverse();

            for (path, tf) in result.iter().take(20) {
                reposnse_text.push_str(path.to_str().unwrap_or_default());
                reposnse_text.push('\n');
                println!("{path:?} => {tf}");
            }

            for token in Lexer::new(&body) {
                println!("{token}")
            }

            request.respond(Response::from_string(reposnse_text))?;
        }
        (Method::Get, "/index.html") | (Method::Get, "/") => {
            serve_static_file(request, "index.html", "text/html; charset=utf-8")?;
        }
        (Method::Get, "/index.js") => {
            serve_static_file(request, "index.js", "text/javascript; charset=utf-8")?;
        }
        (Method::Get, "/index_llm.js") => {
            serve_static_file(request, "index_llm.js", "text/javascript; charset=utf-8")?;
        }
        (Method::Get, "/index_llm.html") => {
            serve_static_file(request, "index_llm.html", "text/html; charset=utf-8")?;
        }
        _ => {
            serve_404(request)?;
        }
    }

    Ok(())
}
