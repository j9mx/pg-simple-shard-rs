use pg_shard_proxy::{ShardNode, ProxyError};
use sqlparser::ast::{Expr, Statement, Value, BinaryOperator};
use sqlparser::dialect::PostgreSqlDialect;
use sqlparser::parser::Parser;

pub fn route_query(sql: &str) -> Result<ShardNode, ProxyError> {
    let dialect = PostgreSqlDialect {};
    let ast = Parser::parse_sql(&dialect, sql)
        .map_err(|e| ProxyError::SqlParseError(e.to_string()))?;

    // Ensure we have exactly one statement
    if ast.len() != 1 {
        return Err(ProxyError::RoutingError(
            "Expected exactly one SQL statement".to_string(),
        ));
    }

    let statement = &ast[0];
    
    // Validate it's a Query statement
    let query = match statement {
        Statement::Query(q) => q,
        _ => {
            return Err(ProxyError::RoutingError(
                "Only SELECT queries are supported".to_string(),
            ));
        }
    };

    // Traverse to find WHERE clause
    let selection = match query.body.as_ref() {
        sqlparser::ast::SetExpr::Select(select) => &select.selection,
        _ => {
            return Err(ProxyError::RoutingError(
                "Only SELECT statements are supported".to_string(),
            ));
        }
    };

    // Find tenant_id in WHERE clause
    if let Some(where_clause) = selection {
        if let Some(tenant_id) = extract_tenant_id(where_clause) {
            match tenant_id.as_str() {
                "1" => return Ok(ShardNode::NodeA),
                "2" => return Ok(ShardNode::NodeB),
                n => {
                    return Err(ProxyError::RoutingError(format!(
                        "Invalid tenant_id: {}",
                        n
                    )));
                }
            }
        }
    }

    Err(ProxyError::RoutingError(
        "tenant_id not found in WHERE clause".to_string(),
    ))
}

fn extract_tenant_id(expr: &Expr) -> Option<String> {
    match expr {
        Expr::BinaryOp { left, op, right } => {
            if *op == BinaryOperator::Eq {
                // Check if left is tenant_id identifier
                if let Expr::Identifier(ident) = left.as_ref() {
                    if ident.value.to_lowercase() == "tenant_id" {
                        // Extract value from right side
                        if let Expr::Value(Value::Number(n, _)) = right.as_ref() {
                            return Some(n.clone());
                        }
                    }
                }
                // Check if right is tenant_id identifier
                if let Expr::Identifier(ident) = right.as_ref() {
                    if ident.value.to_lowercase() == "tenant_id" {
                        // Extract value from left side
                        if let Expr::Value(Value::Number(n, _)) = left.as_ref() {
                            return Some(n.clone());
                        }
                    }
                }
            }
            // Recursively search in left and right
            extract_tenant_id(left.as_ref()).or_else(|| extract_tenant_id(right.as_ref()))
        }
        Expr::Nested(expr) => extract_tenant_id(expr.as_ref()),
        _ => None,
    }
}
