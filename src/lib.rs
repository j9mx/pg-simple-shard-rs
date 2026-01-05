#[derive(Debug, Clone, PartialEq)]
pub enum ShardNode {
    NodeA, // Maps to Port 5433
    NodeB, // Maps to Port 5434
}

#[derive(Debug, thiserror::Error)]
pub enum ProxyError {
    #[error("SQL Parse Error: {0}")]
    SqlParseError(String),
    #[error("Routing Error: {0}")]
    RoutingError(String),
    #[error("Backend DB Error: {0}")]
    DbError(#[from] tokio_postgres::Error),
    #[error("Wire Protocol Error: {0}")]
    WireError(String),
}
