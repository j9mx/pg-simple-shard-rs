# Rust PostgreSQL Sharding Proxy

**A high-performance, asynchronous SQL proxy built with Rust and Tokio.**

This project implements a **Layer 7 (Application Layer) proxy** that sits between a PostgreSQL client and multiple PostgreSQL backend nodes. It intercepts SQL queries, parses them to extract a sharding key (e.g., `tenant_id`), and routes the traffic to the appropriate database shard using a hash-based distribution strategy.

> **Note:** This project is currently in the **prototype/learning phase**, focused on mastering Rust's ownership model, async I/O with Tokio, and the PostgreSQL Wire Protocol.

## 🎯 Project Goals

*   **Virtual Server:** Act as a single endpoint for clients (psql, pgAdmin), masking the complexity of the sharded backend.
*   **Intelligent Routing:** Parse SQL on the fly to route `SELECT` and `INSERT` statements based on specific columns.
*   **Performance:** Leverage Rust's memory safety and Tokio's non-blocking I/O to handle concurrent connections efficiently.

## 🛠 Tech Stack

*   **Language:** Rust
*   **Runtime:** Tokio (Async I/O)
*   **Protocol:** `pgwire` / `postgres-protocol`
*   **Parser:** `sqlparser-rs` (AST generation)

## 🚀 Current Status & Roadmap

The proxy is now **fully functional** for Phase 2: SQL Parsing & Shard Routing (Read-only).

For a deep dive into the architecture and phase breakdown, please read the [Requirement Specifications](docs/requirement-specification.md).

*   [x] **Phase 1:** Basic TCP pass-through (Client ↔ Proxy ↔ Single Backend). ✅
*   [x] **Phase 2:** SQL Parsing & Shard Routing (Read-only). ✅
*   [ ] **Phase 3:** Write Support (`INSERT`/`UPDATE` routing). (Future work)
*   [ ] **Future:** Connection pooling and dynamic configuration.

*Limitations: This prototype does not currently support cross-shard joins or distributed transactions (2PC).*

## 📖 Usage

### Prerequisites

*   **Rust & Cargo**: Ensure you have the latest stable toolchain installed.
*   **Docker & Docker Compose**: Required for running the PostgreSQL shards. Refer to `docker-readme.md` for setup instructions.

### Setup

1.  **Start the PostgreSQL shards:**
    ```bash
    docker-compose up -d
    ```
    
    This will start two PostgreSQL instances:
    - **Shard A** on port `5433` (contains data for `tenant_id = 1`)
    - **Shard B** on port `5434` (contains data for `tenant_id = 2`)

2.  **Build the proxy:**
    ```bash
    cd pg-simple-shard-rs
    cargo build --release
    ```

3.  **Run the proxy:**
    ```bash
    cargo run --release
    # Output: PostgreSQL proxy listening on 0.0.0.0:5432
    ```

### Usage

The proxy listens on port `5432` and routes queries based on the `tenant_id` in the WHERE clause.

**Example queries:**

```bash
# Connect to the proxy
psql -h localhost -p 5432 -U postgres -d postgres

# Query tenant_id = 1 (routes to Shard A)
SELECT * FROM tenants WHERE tenant_id = 1;

# Query tenant_id = 2 (routes to Shard B)
SELECT * FROM tenants WHERE tenant_id = 2;

# Query without tenant_id (returns error)
SELECT * FROM tenants;
# Error: Routing Error: tenant_id not found in WHERE clause

# Invalid tenant_id (returns error)
SELECT * FROM tenants WHERE tenant_id = 3;
# Error: Routing Error: Invalid tenant_id: 3
```

### Testing

Run the integration tests:

```bash
cd pg-simple-shard-rs
cargo test --test integration
```

**Note:** Make sure the Docker containers are running before executing tests.

## 📄 Documentation

Detailed design docs, architecture diagrams, and implementation notes can be found in:
👉 **[requirement-specification.md](docs/requirement-specification.md)**

## ⚖️ License

[MIT](https://opensource.org/license/mit)