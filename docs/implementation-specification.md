## 1. System Overview & Architecture

* **Objective:** Build a simplified PostgreSQL proxy that routes `SELECT` queries to specific backend shards based on a `tenant_id` found in the `WHERE` clause.
* **Architectural Pattern:** Protocol Terminating Proxy (Layer 7).
* **High-Level Data Flow:**
Client  Proxy (Decode)  Parser (Analyze)  Router (Decide)  Backend Connection (Forward)  Translation (Re-encode)  Client.
* **Target Topology:**
* **Proxy:** Port 5432
* **Shard A:** Port 5433 (Holds `tenant_id = 1`)
* **Shard B:** Port 5434 (Holds `tenant_id = 2`)


## 2. Technical Stack & Dependencies

**Core Language:** Rust (2024 Edition).

**`Cargo.toml` Dependencies (Pinned):**
Use these exact versions to ensure compatibility.

```toml
[dependencies]
tokio = { version = "1.36", features = ["full"] }
pgwire = "0.24"            # Server Protocol
sqlparser = "0.43"         # SQL AST Parsing
tokio-postgres = "0.7.10"  # Backend Client
postgres-types = "0.2.6"   # Type definitions
thiserror = "1.0"          # Error handling
futures = "0.3"            # Async Utilities

```

**Shared Types (`src/lib.rs`):**
These types are used across all modules.

```rust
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

```

---

## 3. Component Implementation Details

### **3.1 Entry Point (`src/main.rs`)**

**Responsibility:** Initialize the Async Runtime and bind the TCP port.

**Logic:**

1. Initialize `tokio::main`.
2. Create a `pgwire::api::MakeHandler` instance wrapping our `ProxyQueryHandler`.
3. Bind a TCP listener to `0.0.0.0:5432`.
4. **Loop:** Accept incoming sockets and spawn a `tokio::spawn` task to handle the connection lifecycle.


### **3.2 Frontend Handler (`src/handler.rs`)**

**Responsibility:** Speak the "Server" side of the Postgres Protocol.

**Struct:**
```rust
pub struct ProxyQueryHandler; // Stateless

```


**Traits to Implement:**
* **`StartupHandler`:** Use `pgwire::api::auth::noop::NoopStartupHandler` (Bypass password check).
* **`SimpleQueryHandler`:** Implement the `do_query` method.


**Logic for `do_query(&self, client, query: &str)`:**
1. **Log** the incoming query.
2. **Route:** Call `router::route_query(query)`.
   * If error (e.g., missing tenant_id), return `Err` immediately.
3. **Execute:** Call `backend::execute_query(target_node, query)`.
4. **Respond:** Take the results (fields, rows) from the backend and wrap them in `pgwire::messages::response::QueryResponse`.



### **3.3 The Router (`src/router.rs`)**

**Responsibility:** Pure logic. Parse SQL text, return a ShardNode decision.

**Function Signature:**
```rust
pub fn route_query(sql: &str) -> Result<ShardNode, ProxyError>;

```


**Logic:**
1. **Parse:** `sqlparser::parser::Parser::parse_sql` (Dialect: `PostgreSqlDialect`).
2. **Validate:** Ensure statement is `Statement::Query`.
3. **Traverse:** `Query`  `SetExpr::Select`  `selection` (WHERE clause).
4. **Match:** Recursive search for `BinaryExpr` (`left = right`).
   * Look for `Expr::Identifier("tenant_id")`.
   * Look for `Expr::Value(Value::Number(n))`.
5. **Decide:**
   * `n == "1"`  `Ok(ShardNode::NodeA)`
   * `n == "2"`  `Ok(ShardNode::NodeB)`
   * Else  `Err(ProxyError::RoutingError)`





### **3.4 The Backend Bridge (`src/backend.rs`)**

**Responsibility:** Connect to the real DB and **Convert Types**.

**Function Signature:**
```rust
pub async fn execute_query(
    node: ShardNode,
    query: &str
) -> Result<(Vec<FieldInfo>, Vec<DataRow>, CommandComplete), ProxyError>;

```

**Connection Logic:**
* Open a **new connection** per query (MVP scope).
* `ShardNode::NodeA`  `host=localhost port=5433`
* `ShardNode::NodeB`  `host=localhost port=5434`


**Type Translation Table (The "Hard" Part):**
Iterate over `tokio_postgres::Row`. You must map the backend `Type` to `pgwire` encoders.
| Postgres Type | Rust Type | pgwire Encoder Method |
| --- | --- | --- |
| `Type::INT4` | `i32` | `encoder.encode_field(&row.get::<_, i32>(i))` |
| `Type::INT8` | `i64` | `encoder.encode_field(&row.get::<_, i64>(i))` |
| `Type::VARCHAR` | `String` | `encoder.encode_field(&row.get::<_, String>(i))` |
| `Type::TEXT` | `String` | `encoder.encode_field(&row.get::<_, String>(i))` |
| `Type::BOOL` | `bool` | `encoder.encode_field(&row.get::<_, bool>(i))` |


*Note: If `row.get` returns `None` (NULL), encode as SQL NULL.*

---

## 4. Infrastructure & Verification

### **4.1 Docker Environment (`docker-compose.yml`)**

```yaml
services:
  shard-a:
    image: postgres:15-alpine
    ports: ["5433:5432"]
    environment: { POSTGRES_PASSWORD: password }
    volumes: [ "./init_a.sql:/docker-entrypoint-initdb.d/init.sql" ]

  shard-b:
    image: postgres:15-alpine
    ports: ["5434:5432"]
    environment: { POSTGRES_PASSWORD: password }
    volumes: [ "./init_b.sql:/docker-entrypoint-initdb.d/init.sql" ]

```

### **4.2 Functional Test (`tests/integration.rs`)**

**Strategy:** Black-box integration testing.

1. **Setup:** Connect to Shard A & B directly to verify they are running.
2. **Test Case 1:** Connect to `localhost:5432` (Proxy). Execute `SELECT ... WHERE tenant_id = 1`. Assert result comes from Shard A data.
3. **Test Case 2:** Execute `SELECT ... WHERE tenant_id = 2`. Assert result comes from Shard B data.
4. **Test Case 3:** Execute `SELECT ...` (no WHERE clause). Assert `Err`.

---

## 5. MVP Boundaries & Limitations

**Scope Freeze:**
* **No Transactions:** Only auto-commit `SELECT` statements.
* **No `INSERT/UPDATE`:** Read-only for now.
* **No Prepared Statements:** Only Simple Query Protocol.
* **No Connection Pooling:** Connections are created and dropped per request.

