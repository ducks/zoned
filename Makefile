targets := help build release test check fmt lint bench docs examples placeville clean dist
.PHONY: $(targets)
help:
	@echo $(targets)
build:
	cargo build --locked
release:
	cargo build --release --locked
test:
	cargo test --workspace --locked
check: lint test
	cargo fmt --all --check
fmt:
	cargo fmt --all
lint:
	cargo clippy --locked --workspace --all-targets -- -D warnings
bench:
	cargo bench --locked
docs:
	cargo doc --locked --no-deps
examples: placeville
	cargo run --locked -- -C examples/connected validate
	cargo run --locked -- -C examples/minimal build
	cargo run --locked -- -C examples/neighborhoods build
placeville:
	cargo run --locked -- -C examples/placeville build
clean:
	cargo clean
dist: check release
	mkdir -p dist
	tar -czf dist/zoned-$$(rustc -vV | awk '/^host/ {print $$2}').tar.gz -C target/release zoned
