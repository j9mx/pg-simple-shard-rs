# Docker Environment for PG Shard Proxy

This document provides instructions on how to set up and run the PostgreSQL shard environment using Docker Compose for the PG Shard Proxy project.

## Prerequisites

- Docker and Docker Compose installed on your system.

## Setup and Running the Shards

1.  **Navigate to the project root directory:**
    ```bash
    cd /path/to/your/pg-simple-shard-rs
    ```

2.  **Start the PostgreSQL shards:**
    The `docker-compose.yml` file defines two PostgreSQL services: `shard-a` and `shard-b`, listening on ports `5433` and `5434` respectively. These services are initialized with sample data for `tenant_id = 1` and `tenant_id = 2`.

    To start the services in detached mode (in the background):
    ```bash
    docker-compose up -d
    ```

3.  **Verify the services are running:**
    You can check the status of the running containers:
    ```bash
    docker-compose ps
    ```
    You should see `shard-a` and `shard-b` listed with a `healthy` or `Up` status.

4.  **Connect to a shard (optional):**
    You can connect to a specific shard using `psql` or any PostgreSQL client. For example, to connect to `shard-a`:
    ```bash
    psql -h localhost -p 5433 -U postgres -d postgres
    ```
    And for `shard-b`:
    ```bash
    psql -h localhost -p 5434 -U postgres -d postgres
    ```
    The password is `password`.

## Stopping and Cleaning Up

1.  **Stop the running services:**
    To stop the services gracefully:
    ```bash
    docker-compose stop
    ```

2.  **Stop and remove containers, networks, and volumes:**
    To remove all resources created by `docker-compose.yml`:
    ```bash
    docker-compose down
    ```

## Initial SQL Scripts

The `init_a.sql` and `init_b.sql` files are used to initialize the databases for `shard-a` and `shard-b` respectively.
- `init_a.sql`: Sets up a `tenants` table and inserts data for `tenant_id = 1`.
- `init_b.sql`: Sets up a `tenants` table and inserts data for `tenant_id = 2`.