# Project tasks. CI runs format-dry-run, build, test and release.

# every binary the release ships
BINARIES := kerdr
# CI passes the version it releases; local builds fall back to git describe, then Cargo.toml
ifndef VERSION
VERSION := $(or $(patsubst v%,%,$(shell git describe --tags --match 'v[0-9]*' 2>/dev/null)),$(shell sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1))
endif
RELEASE_TARGETS := linux-arm64 linux-x64 macOS-intel macOS-apple-silicon

# the binaries compile this in, and cargo rebuilds whenever it changes
export PROJECT_VERSION := $(VERSION)

# the macOS runner builds the Apple targets natively, and the dev container the rest
export APPLE_NATIVE := true

ifeq ($(shell uname -s),Darwin)
# the same Rust as the dev container, read from the Dockerfile so it is pinned in one place
export RUSTUP_TOOLCHAIN := $(shell sed -n 's|^COPY --from=rust:\([0-9.]*\)-.*|\1|p' Dockerfile | head -n 1)
# libghostty-vt builds only with this zig, which native-setup installs beside the build
ZIG_VERSION := $(shell sed -n 's|^ARG ZIG_VERSION=||p' Dockerfile)
ZIG_DIR := $(CURDIR)/target/zig-$(ZIG_VERSION)
export ZIG := $(ZIG_DIR)/zig
endif

.PHONY: build format format-dry-run test release native-setup

build:
	cargo build --locked --workspace

format:
	cargo fmt

format-dry-run:
	cargo fmt --check

test:
	cargo clippy --locked --workspace --all-targets -- -D warnings
	cargo nextest run --locked --workspace

release:
	./scripts/release.sh "$(BINARIES)" $(RELEASE_TARGETS)

# CI's macOS job runs this first, as the runner has rustup but not the pinned Rust
native-setup:
	@command -v rustup > /dev/null || { echo "native-setup needs rustup, from https://rustup.rs" >&2; exit 1; }
	rustup toolchain install $(RUSTUP_TOOLCHAIN) --profile minimal --component rustfmt,clippy
	@arch="$$(uname -m | sed 's/arm64/aarch64/')"; \
	case "$$arch" in \
	    aarch64) sum=b23d70deaa879b5c2d486ed3316f7eaa53e84acf6fc9cc747de152450d401489 ;; \
	    x86_64)  sum=0387557ed1877bc6a2e1802c8391953baddba76081876301c522f52977b52ba7 ;; \
	    *) echo "No zig build pinned for $$arch" >&2; exit 1 ;; \
	esac; \
	mkdir -p "$(ZIG_DIR)" && \
	curl -fsSL -o "$(ZIG_DIR).tar.xz" "https://ziglang.org/download/$(ZIG_VERSION)/zig-$$arch-macos-$(ZIG_VERSION).tar.xz" && \
	echo "$$sum  $(ZIG_DIR).tar.xz" | shasum -a 256 -c - && \
	tar -xJf "$(ZIG_DIR).tar.xz" -C "$(ZIG_DIR)" --strip-components=1 && \
	rm "$(ZIG_DIR).tar.xz"
	@nextest="$$(sed -n 's|^ARG CARGO_NEXTEST_VERSION=||p' Dockerfile)"; \
	curl -fsSL -o "$(CURDIR)/target/cargo-nextest.tar.gz" \
	    "https://github.com/nextest-rs/nextest/releases/download/cargo-nextest-$$nextest/cargo-nextest-$$nextest-universal-apple-darwin.tar.gz" && \
	echo "0418664e66de28e13d9e2cf8c3e0db947b2f59c6d5133c593538aef4e23f4ca8  $(CURDIR)/target/cargo-nextest.tar.gz" | shasum -a 256 -c - && \
	mkdir -p "$${CARGO_HOME:-$$HOME/.cargo}/bin" && \
	tar -xzf "$(CURDIR)/target/cargo-nextest.tar.gz" -C "$${CARGO_HOME:-$$HOME/.cargo}/bin" cargo-nextest && \
	rm "$(CURDIR)/target/cargo-nextest.tar.gz"
