use pg_shard_proxy::{ShardNode, ProxyError};
use tokio_postgres::NoTls;
use pgwire::api::results::{DataRowEncoder, FieldInfo};
use pgwire::api::Type as PgType;
use pgwire::messages::data::DataRow;
use postgres_types::Type as PostgresType;
use std::sync::Arc;

pub async fn execute_query(
    node: ShardNode,
    query: &str,
) -> Result<(Arc<Vec<FieldInfo>>, Vec<DataRow>), ProxyError> {
    // Determine connection string based on shard node
    let (host, port) = match node {
        ShardNode::NodeA => ("localhost", 5433),
        ShardNode::NodeB => ("localhost", 5434),
    };

    let connection_string = format!(
        "host={} port={} user=postgres password=password dbname=postgres",
        host, port
    );

    // Connect to the backend database
    let (client, connection) = tokio_postgres::connect(&connection_string, NoTls)
        .await
        .map_err(ProxyError::DbError)?;

    // Spawn connection task
    tokio::spawn(async move {
        if let Err(e) = connection.await {
            eprintln!("Connection error: {}", e);
        }
    });

    // Execute the query
    let rows = client.query(query, &[]).await.map_err(ProxyError::DbError)?;

    if rows.is_empty() {
        // Return empty result set
        return Ok((Arc::new(vec![]), vec![]));
    }

    // Get column information from first row
    let num_cols = rows[0].columns().len();
    let mut field_infos = Vec::with_capacity(num_cols);

    for column in rows[0].columns().iter() {
        let pg_type = map_postgres_type_to_pgwire(column.type_());
        let field_info = FieldInfo::new(
            column.name().to_string(),
            None, // table oid
            None, // column attribute number
            pg_type,
            pgwire::api::results::FieldFormat::Text, // format
        );
        field_infos.push(field_info);
    }

    let schema = Arc::new(field_infos);

    // Convert rows to DataRow format using DataRowEncoder
    let mut data_rows = Vec::with_capacity(rows.len());
    for row in rows.iter() {
        let mut encoder = DataRowEncoder::new(schema.clone());
        
        for i in 0..num_cols {
            let column_type = row.columns()[i].type_();
            match column_type {
                &PostgresType::INT4 => {
                    if let Some(val) = row.get::<usize, Option<i32>>(i) {
                        encoder.encode_field(&val).map_err(|e| {
                            ProxyError::WireError(format!("Failed to encode INT4: {}", e))
                        })?;
                    } else {
                        // Encode NULL
                        encoder.encode_field_with_type_and_format(
                            &Option::<i32>::None,
                            &PgType::INT4,
                            pgwire::api::results::FieldFormat::Text,
                        ).map_err(|e| {
                            ProxyError::WireError(format!("Failed to encode NULL INT4: {}", e))
                        })?;
                    }
                }
                &PostgresType::INT8 => {
                    if let Some(val) = row.get::<usize, Option<i64>>(i) {
                        encoder.encode_field(&val).map_err(|e| {
                            ProxyError::WireError(format!("Failed to encode INT8: {}", e))
                        })?;
                    } else {
                        encoder.encode_field_with_type_and_format(
                            &Option::<i64>::None,
                            &PgType::INT8,
                            pgwire::api::results::FieldFormat::Text,
                        ).map_err(|e| {
                            ProxyError::WireError(format!("Failed to encode NULL INT8: {}", e))
                        })?;
                    }
                }
                &PostgresType::VARCHAR | &PostgresType::TEXT => {
                    if let Some(val) = row.get::<usize, Option<String>>(i) {
                        encoder.encode_field(&val).map_err(|e| {
                            ProxyError::WireError(format!("Failed to encode TEXT: {}", e))
                        })?;
                    } else {
                        encoder.encode_field_with_type_and_format(
                            &Option::<String>::None,
                            &PgType::TEXT,
                            pgwire::api::results::FieldFormat::Text,
                        ).map_err(|e| {
                            ProxyError::WireError(format!("Failed to encode NULL TEXT: {}", e))
                        })?;
                    }
                }
                &PostgresType::BOOL => {
                    if let Some(val) = row.get::<usize, Option<bool>>(i) {
                        encoder.encode_field(&val).map_err(|e| {
                            ProxyError::WireError(format!("Failed to encode BOOL: {}", e))
                        })?;
                    } else {
                        encoder.encode_field_with_type_and_format(
                            &Option::<bool>::None,
                            &PgType::BOOL,
                            pgwire::api::results::FieldFormat::Text,
                        ).map_err(|e| {
                            ProxyError::WireError(format!("Failed to encode NULL BOOL: {}", e))
                        })?;
                    }
                }
                _ => {
                    // Fallback: try to get as string
                    if let Ok(Some(val)) = row.try_get::<usize, Option<String>>(i) {
                        encoder.encode_field(&val).map_err(|e| {
                            ProxyError::WireError(format!("Failed to encode fallback TEXT: {}", e))
                        })?;
                    } else {
                        encoder.encode_field_with_type_and_format(
                            &Option::<String>::None,
                            &PgType::TEXT,
                            pgwire::api::results::FieldFormat::Text,
                        ).map_err(|e| {
                            ProxyError::WireError(format!("Failed to encode NULL fallback: {}", e))
                        })?;
                    }
                }
            }
        }
        
        let data_row = encoder.finish().map_err(|e| {
            ProxyError::WireError(format!("Failed to finish encoding row: {}", e))
        })?;
        data_rows.push(data_row);
    }

    Ok((schema, data_rows))
}

fn map_postgres_type_to_pgwire(postgres_type: &PostgresType) -> PgType {
    match *postgres_type {
        PostgresType::INT4 => PgType::INT4,
        PostgresType::INT8 => PgType::INT8,
        PostgresType::VARCHAR => PgType::VARCHAR,
        PostgresType::TEXT => PgType::TEXT,
        PostgresType::BOOL => PgType::BOOL,
        _ => PgType::TEXT, // Default fallback
    }
}
