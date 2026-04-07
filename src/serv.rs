use crate::{llm_index::{embed_batch, split_into_chunks}, sanitize_table_name};
use arrow_array::StringArray;
use futures_util::TryStreamExt;
use lancedb::{Connection};
use lancedb::query::ExecutableQuery;
use std::fs::File;
use std::process::Command;
use tiny_http::{Header, Method, Request, Response, StatusCode};
use crate::matrix::Matrix;
use crate::IndexerError;

#[derive(Debug, serde::Deserialize)]
struct SearchRequest {
    query : String,
    dir_path : String
}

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

pub async fn serve_request(mut request: Request, db: &Connection) -> Result<(), IndexerError> {
    println!(
        "INFO : received request! method : {:?}, url : {:?}",
        request.method(),
        request.url()
    );

    match (request.method(), request.url()) {
        (Method::Post, "/api/open") => {
            let mut file_path = String::new();
            request.as_reader().read_to_string(&mut file_path)?;
            println!("Opening file : {file_path}");

            let status = Command::new("code").args(["-g", &file_path]).status()?;

            println!("File successfully opened");

            request.respond(Response::from_string(format!("{}",status)))?
        }
        (Method::Post, "/api/search") => {
            let result : SearchRequest = serde_json::from_reader(request.as_reader())?;
            let body = result.query;
            let dir = result.dir_path;
            println!("the query is - {}", body);
            println!("the search dir - {dir}");

            let chunks = split_into_chunks(&body, 2048);

            

            let embeddings = Matrix::new(embed_batch(&chunks)
                .await?).sum_rows();

            let dir_sanitized = sanitize_table_name(&dir);
            let table = db.open_table(&dir_sanitized).execute().await?;
            println!("Table {dir_sanitized} opened successfully");

            let res = table
                .query()
                .nearest_to(embeddings)?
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
        (Method::Get, "/index.html") | (Method::Get, "/") => {
            serve_static_file(request, "index.html", "text/html; charset=utf-8")?;
        }
        (Method::Get, "/index.js") => {
            serve_static_file(request, "index.js", "text/javascript; charset=utf-8")?;
        }
        _ => {
            serve_404(request)?;
        }
    }

    Ok(())
}


