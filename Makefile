targets := help build release test check fmt lint bench docs examples placeville clean dist simulate placeville-history verify-history test-simulation bench-simulation placeville-life population-bench scenarios placeville-commerce commerce-scenarios commerce-bench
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

HISTORY := examples/placeville-history
simulate:
	cargo run --locked -- -C $(HISTORY) simulate
verify-history: simulate
	cargo run --locked -- -C $(HISTORY) replay --verify
placeville-history: verify-history
	cargo run --locked --example atlas -- $(HISTORY) dist/history
test-simulation:
	cargo test --locked --lib --test simulation --test history_cli
bench-simulation:
	cargo bench --locked --bench history

LIFE := examples/placeville-life
placeville-life:
	cargo run --release --locked -- -C $(LIFE) simulate
	cargo run --release --locked -- -C $(LIFE) replay --verify
	cargo run --release --locked -- -C $(LIFE) build
	cargo run --release --locked -- -C $(LIFE) population
	cargo run --release --locked --example atlas -- $(LIFE) dist/life
scenarios:
	cargo run --release --locked --example scenarios
population-bench: placeville-life
	cargo bench --locked --bench life

COMMERCE := examples/placeville-commerce
placeville-commerce:
	cargo run --release --locked -- -C $(COMMERCE) simulate
	cargo run --release --locked -- -C $(COMMERCE) replay --verify
	cargo run --release --locked -- -C $(COMMERCE) build
	cargo run --release --locked -- -C $(COMMERCE) commerce
	cargo run --release --locked --example atlas -- $(COMMERCE) dist/commerce
commerce-scenarios:
	cargo run --release --locked --example commerce_scenarios
commerce-bench:
	cargo build --release --locked --example commerce_bench
	@set -e; for n in 100 1000 10000; do for k in 1 16; do for model in life commerce; do target/release/examples/commerce_bench $$n $$k $$model; done; done; done
