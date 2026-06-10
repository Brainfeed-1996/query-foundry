.PHONY: dev build test benchmark lint clean run-server run-cli

dev:
	docker-compose up -d --build

build:
	cargo build --release
	cd frontend && npm run build

test:
	cargo test --workspace

benchmark:
	cargo run --release -p query-foundry-benchmarks

lint:
	cargo clippy --workspace
	cargo fmt -- --check
	cd frontend && npm run lint

clean:
	cargo clean
	rm -rf frontend/dist

run-server:
	cargo run --release -p query-foundry-server

run-cli:
	cargo run --release -p query-foundry-cli -- "SELECT * FROM users"