.PHONY: help build release test fmt clippy clean install uninstall

help:
	@echo "jvm — Java Version Manager"
	@echo ""
	@echo "Available commands:"
	@echo "  make build       Build debug binary"
	@echo "  make release     Build optimized release binary"
	@echo "  make test        Run tests"
	@echo "  make fmt         Format code"
	@echo "  make clippy      Run clippy linter"
	@echo "  make clean       Remove build artifacts"
	@echo "  make install     Install globally (requires release build)"
	@echo "  make uninstall   Remove global installation"
	@echo ""

build:
	cargo build

release:
	cargo build --release

test:
	cargo test

test-verbose:
	cargo test -- --nocapture

fmt:
	cargo fmt

fmt-check:
	cargo fmt -- --check

clippy:
	cargo clippy -- -D warnings

clean:
	cargo clean

install: release
	@echo "Installing jvm..."
	@bash scripts/install.sh

uninstall:
	@echo "Uninstalling jvm..."
	@rm -rf ~/.jvm

doc:
	cargo doc --open

check:
	cargo check

run:
	cargo run -- --help
