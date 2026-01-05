Generated: Dec 20th, 2025

## **1. Project Overview**

The goal is to build a **high-performance, asynchronous SQL proxy** in Rust that sits between a PostgreSQL client and multiple PostgreSQL backends. It will intercept SQL queries, extract sharding keys, and route traffic to the appropriate database node based on a hash-based distribution strategy.

## **2. System Architecture**

### **2.1 Proxy-Based (L7) Design**

The system will operate as a standalone binary. It acts as a **Virtual PostgreSQL Server**.

- **Frontend:** Handles client connections using the PostgreSQL Wire Protocol.
- **Logic Layer:** Parses incoming SQL, identifies the sharding key, and determines the target shard.
- **Backend:** Maintains a pool of connections to physical PostgreSQL instances.

### **2.2 Technology Stack**

- **Language:** Rust (Current focus: learning via implementation).
- **Runtime:** Tokio (For non-blocking I/O and concurrency).
- **Protocol:** pgwire or postgres-protocol (To avoid manual byte-level parsing).
- **SQL Parser:** sqlparser-rs (To extract AST from SELECT/INSERT statements).1

## **3. Sharding & Data Distribution**

### **3.1 Sharding Strategy**

- **Mechanism:** Hash-based sharding.
- **Sharding Key:** A single designated column (e.g., user_id).
- **Algorithm:** hash(key) % N, where $N$ is the number of configured shards.
- **Node Mapping:** A static configuration file (YAML or JSON) defining the backend connection strings.

### **3.2 Metadata Management**

For the prototype phase, metadata is **volatile and static**:

- **Source of Truth:** A local configuration file loaded at startup.
- **Scope:** Contains shard mappings and table-to-key definitions.
- **Persistence:** No dynamic updates or persistence to a database in Phase 1/2.

## **4. Functional Requirements**

### **4.1 Connection Handling**

- The proxy must accept standard PostgreSQL client connections (e.g., via psql or pgAdmin).
- Support for the **Startup Message** and **Authentication** (initially "Trust" or simple password pass-through).

### **4.2 Query Routing (Phase 2 Focus)**

- **Statement Parsing:** Use sqlparser-rs to identify the WHERE clause in SELECT statements.
- **Routing Logic:** * If the sharding key is found: Route to the specific shard.
- If the sharding key is missing: (Prototype limit) Return an error or broadcast to all shards (to be decided).

## **5. Implementation Roadmap**

### **Phase 1: The "Hello World" Proxy**

- Establish a TCP listener using Tokio.
- Receive a packet from a client and forward it to a single PG backend.
- Pipe the response back to the client.
- **Goal:** Successful connection via psql -h localhost -p [proxy_port].

### **Phase 2: Intelligence & Routing**

- Integrate pgwire to decode the PostgreSQL messages.
- Implement a basic router that looks for a user_id in a SELECT statement.
- Support two hardcoded backend shards.
- **Goal:** SELECT * FROM users WHERE user_id = 1 goes to Node A; user_id = 2 goes to Node B.

### **Phase 3: Write Support (Coordinator)**

- Extend the parser to handle INSERT and UPDATE.
- Ensure that writes are routed to the correct shard based on the payload.
- **Goal:** Data consistency across the sharded cluster.

## **6. Out of Scope (Non-Goals for Prototype)**

- **Rebalancing:** No logic for moving data between shards if $N$ changes.
- **Complex Joins:** Cross-shard joins are not supported.
- **Distributed Transactions:** No 2PC (Two-Phase Commit) implementation.
- **High Availability:** No automatic failover if a shard goes down.

## **7. Learning Objectives for the Developer**

- Mastering **Ownership and Borrowing** in the context of network buffers.
- Understanding **Async Trait** patterns and the Tokio ecosystem.
- Gaining deep familiarity with the **PostgreSQL Wire Protocol** state machine.
