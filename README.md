# Rust Middleware for E-commerce

A small CLI + REST service that reads products from a JSON file, exposes a minimal API, and persists updates back to the same file.

## Features

This project include the following list of features:

- Read products from JSON
- REST API:
  - `GET /products/:sku`
  - `PATCH /products/:sku` with body `{ "price": number?, "stock": number? }`
  - `GET /products/out-of-stock`
  - `GET /health`
- Persist changes back to the JSON file (atomic writes)
- Config via CLI and optional `config.toml`
- Unit tests for business logic

## Quick start

In order to build and launch the application follow the instructions:

```bash
git clone git@github.com:ernestoguevaraa/rust-middleware.git
cd rust-middleware
cp products.example.json products.json
cp config.example.toml config.toml

cargo build
cargo run -- --file products.json --port 8080
# or: cargo run
```

In order to test from the terminal, open a different terminal and lauch some test commands:

```bash
# Get a product
curl http://localhost:8080/products/TSHIRT-001

# Update stock and price
curl -X PATCH http://localhost:8080/products/TSHIRT-001 \
  -H "content-type: application/json" \
  -d '{"stock": 20, "price": 10.49}'

# List out of stock
curl http://localhost:8080/products/out-of-stock
```

## Run unit tests

In order to run the included unit tests run the command:

```bash
cargo test
```


