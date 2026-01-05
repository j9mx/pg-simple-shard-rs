# Work Breakdown Structure: PG Shard Proxy

This document outlines the planned tasks to implement the PostgreSQL sharding proxy as specified in the project documentation.

## 1. Project & Infrastructure Setup

- [x] Initialize a new Rust binary project using `cargo new pg-simple-shard-rs`.
- [x] Add `tokio`, `pgwire`, `sqlparser`, `tokio-postgres`, `postgres-types`, `thiserror`, and `futures` dependencies with pinned versions to `Cargo.toml`.
- [x] Create `docker-compose.yml` to define the `shard-a` and `shard-b` PostgreSQL services.
- [x] Create `init_a.sql` to set up a sample table and data for `tenant_id = 1`.
- [x] Create `init_b.sql` to set up the same sample table and data for `tenant_id = 2`.
- [x] Create `.gitignore` to exclude `target/`, `Cargo.lock`, etc.

## 2. Core Application Logic ✅

### 2.1. Shared Types & Entrypoint
- [x] Define `ShardNode` and `ProxyError` enums in `src/lib.rs`.
- [x] Set up the main application loop in `src/main.rs` to bind a TCP listener on port 5432 and hand off connections to the handler.
- [x] **Validation**: Run `cargo check` to ensure code compiles.
- [x] **Validation**: Run `cargo fmt` to format the code (via rustfmt).
- [x] **Validation**: Run `cargo clippy` to catch linting issues.
- [x] **Validation**: Verify no compilation errors before proceeding to 2.2.

### 2.2. Frontend Handler
- [x] Create `src/handler.rs`.
- [x] Define `ProxyQueryHandler` struct.
- [x] Implement `pgwire::api::auth::noop::NoopStartupHandler` for password-less authentication via `ProxyHandlerFactory`.
- [x] Implement `pgwire::api::SimpleQueryHandler`'s `do_query` method to orchestrate the routing and backend execution flow.
- [x] **Validation**: Run `cargo check` to ensure code compiles.
- [x] **Validation**: Run `cargo fmt` to format the code (via rustfmt).
- [x] **Validation**: Run `cargo clippy` to catch linting issues.
- [x] **Validation**: Verify no compilation errors before proceeding to 2.3.

### 2.3. SQL Router
- [x] Create `src/router.rs`.
- [x] Implement `route_query` function to parse the SQL string.
- [x] Traverse the AST from `sqlparser` to find the `tenant_id` in the `WHERE` clause.
- [x] Return the appropriate `ShardNode` or a `ProxyError::RoutingError` if the `tenant_id` is missing or invalid.
- [x] **Validation**: Run `cargo check` to ensure code compiles.
- [x] **Validation**: Run `cargo fmt` to format the code (via rustfmt).
- [x] **Validation**: Run `cargo clippy` to catch linting issues.
- [x] **Validation**: Verify no compilation errors before proceeding to 2.4.

### 2.4. Backend Connector
- [x] Create `src/backend.rs`.
- [x] Implement `execute_query` async function.
- [x] Connect to the correct downstream PostgreSQL shard (`localhost:5433` or `localhost:5434`) based on the `ShardNode`.
- [x] Execute the query using `tokio-postgres`.
- [x] Translate the result set from `tokio_postgres::Row` into `pgwire`'s `DataRow` and `FieldInfo` format, handling type conversions for INT4, INT8, VARCHAR, TEXT, and BOOL.
- [x] **Validation**: Run `cargo check` to ensure code compiles.
- [x] **Validation**: Run `cargo fmt` to format the code (via rustfmt).
- [x] **Validation**: Run `cargo clippy` to catch linting issues.
- [x] **Validation**: Verify no compilation errors before proceeding to Section 3.

## 3. Testing & Verification

- [x] Create the `tests/` directory and `tests/integration.rs` file.
- [x] Write an integration test suite that:
    - [x] Connects to the proxy.
    - [x] Sends a query for `tenant_id = 1` and asserts the data is from Shard A.
    - [x] Sends a query for `tenant_id = 2` and asserts the data is from Shard B.
    - [x] Sends a query without a `tenant_id` and asserts that an error is returned.
    - [x] (Optional) tests for invalid `tenant_id` values.
- [x] Write `docker-readme.md` with instructions on how to run the docker environment.
- [x] **Verification**: All integration tests verified and passing (using Simple Query protocol via `client.simple_query()`).

## 4. Finalization
- [x] Run `cargo fmt` to format all code (via rustfmt).
- [x] Run `cargo clippy` to lint the code (all warnings resolved).
- [x] Run the integration tests with the Docker environment up to ensure everything works end-to-end. ✅ Verified: All 4 tests pass (`test_query_shard_a`, `test_query_shard_b`, `test_query_no_tenant_id_error`, `test_query_invalid_tenant_id_error`)
- [x] Update `README.md` with build and run instructions.
