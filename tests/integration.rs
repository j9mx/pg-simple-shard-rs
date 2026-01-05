use tokio_postgres::{Client, NoTls, Error, SimpleQueryMessage};
use pg_shard_proxy::ProxyError;

async fn get_client() -> Result<Client, Error> {
    let (client, connection) = tokio_postgres::connect("host=localhost port=5432 user=postgres password=password dbname=postgres", NoTls).await?;
    tokio::spawn(async move {
        if let Err(e) = connection.await {
            eprintln!("connection error: {}", e);
        }
    });
    Ok(client)
}

#[tokio::test]
async fn test_query_shard_a() -> Result<(), ProxyError> {
    let client = get_client().await?;
    let query = "SELECT id, tenant_id, data FROM tenants WHERE tenant_id = 1";
    let messages = client.simple_query(query).await?;
    
    let mut rows = Vec::new();
    for msg in messages {
        if let SimpleQueryMessage::Row(row) = msg {
            rows.push(row);
        }
    }
    
    assert!(!rows.is_empty());
    
    // Simple query returns text format, so we need to parse strings
    let tenant_id_str = rows[0].get(1).expect("tenant_id column should exist");
    let tenant_id: i32 = tenant_id_str.parse().expect("tenant_id should be a number");
    assert_eq!(tenant_id, 1);
    
    let data_str = rows[0].get(2).expect("data column should exist");
    assert!(data_str.contains("Data for tenant A"));
    Ok(())
}

#[tokio::test]
async fn test_query_shard_b() -> Result<(), ProxyError> {
    let client = get_client().await?;
    let messages = client.simple_query("SELECT id, tenant_id, data FROM tenants WHERE tenant_id = 2").await?;
    
    let mut rows = Vec::new();
    for msg in messages {
        if let SimpleQueryMessage::Row(row) = msg {
            rows.push(row);
        }
    }
    
    assert!(!rows.is_empty());
    // Simple query returns text format, so we need to parse strings
    let tenant_id_str = rows[0].get(1).expect("tenant_id column should exist");
    let tenant_id: i32 = tenant_id_str.parse().expect("tenant_id should be a number");
    assert_eq!(tenant_id, 2);
    
    let data_str = rows[0].get(2).expect("data column should exist");
    assert!(data_str.contains("Data for tenant B"));
    Ok(())
}

#[tokio::test]
async fn test_query_no_tenant_id_error() -> Result<(), ProxyError> {
    let client = get_client().await?;
    let query = "SELECT id, tenant_id, data FROM tenants";
    let result = client.simple_query(query).await;
    
    // Errors in simple query protocol come as ErrorResponse messages
    // Check if we got an error response
    match result {
        Ok(messages) => {
            // Look for error messages in the response
            for msg in messages {
                // Check if it's an error response - in simple query, errors come as ErrorResponse
                // which might be represented differently. Let's check the message content.
                if let SimpleQueryMessage::Row(_) = msg {
                    panic!("Expected error but got a row");
                }
            }
            // If we get here, we might need to check error differently
            // For now, let's assume the query should fail at the protocol level
            panic!("Expected error message but got none");
        }
        Err(e) => {
            let error_msg = e.to_string();
            // Connection-level error - check if it's a db error that might contain the routing error
            // The error might be wrapped, so check the source/display
            let error_display = format!("{:?}", e);
            // In simple query, errors come as ErrorResponse which tokio_postgres converts to db errors
            // The actual error message should be in the error chain
            if error_msg.contains("Routing error") || error_msg.contains("tenant_id not found") || 
               error_display.contains("Routing error") || error_display.contains("tenant_id not found") {
                Ok(())
            } else {
                panic!("Expected routing error but got: {} (debug: {})", error_msg, error_display);
            }
        }
    }
}

#[tokio::test]
async fn test_query_invalid_tenant_id_error() -> Result<(), ProxyError> {
    let client = get_client().await?;
    let query = "SELECT id, tenant_id, data FROM tenants WHERE tenant_id = 3";
    let result = client.simple_query(query).await;
    
    match result {
        Ok(messages) => {
            for msg in messages {
                if let SimpleQueryMessage::Row(_) = msg {
                    panic!("Expected error but got a row");
                }
            }
            panic!("Expected error message but got none");
        }
        Err(e) => {
            let error_msg = e.to_string();
            let error_display = format!("{:?}", e);
            // Check if error message or debug contains routing error
            if error_msg.contains("Routing error") || error_msg.contains("Invalid tenant_id: 3") ||
               error_display.contains("Routing error") || error_display.contains("Invalid tenant_id: 3") {
                Ok(())
            } else {
                panic!("Expected routing error but got: {} (debug: {})", error_msg, error_display);
            }
        }
    }
}
