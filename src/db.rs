use arrow_array::types::Float32Type;
use arrow_array::{FixedSizeListArray, RecordBatch, StringArray};
use arrow_schema::{DataType, Field, Schema};
use lancedb::Connection;
use lancedb::database::CreateTableMode;
use lancedb::index::Index;
use std::path::PathBuf;
use std::sync::Arc;

pub async fn connect_to_db(path_to_db: &str) -> Result<lancedb::Connection, lancedb::Error> {
    let db = lancedb::connect(path_to_db).execute().await?;
    Ok(db)
}

pub async fn create_table_with_embedding_index(
    db: &Connection,
    table_name: &str,
    embedding_table: Vec<(PathBuf, Vec<f32>)>,
) -> Result<lancedb::Table, lancedb::Error> {
    let ndims = 384;
    let schema = Arc::new(Schema::new(vec![
        Field::new("file_path", DataType::Utf8, false),
        Field::new(
            "embedding",
            DataType::FixedSizeList(Arc::new(Field::new("item", DataType::Float32, true)), ndims),
            true,
        ),
    ]));

    let data = RecordBatch::try_new(
        schema.clone(),
        vec![
            Arc::new(StringArray::from(
                embedding_table
                    .iter()
                    .map(|(path, _)| path.to_string_lossy().to_string())
                    .collect::<Vec<String>>(),
            )),
            Arc::new(
                FixedSizeListArray::from_iter_primitive::<Float32Type, _, _>(
                    embedding_table
                        .into_iter()
                        .map(|(_, row)| Some(row.into_iter().map(|val| Some(val)))),
                    ndims,
                ),
            ),
        ],
    )?;

    let table = db
        .create_table(table_name, data)
        .mode(CreateTableMode::Overwrite)
        .execute()
        .await?;
    table
        .create_index(&["embedding"], Index::Auto)
        .execute()
        .await?;
    return Ok(table);
}
