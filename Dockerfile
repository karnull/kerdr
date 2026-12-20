FROM debian:trixie-slim@sha256:62bd423aeee912639ca8ee681c2b762cb3e25137e0a92b20be455898a9f034ad AS base

# Configuration
ENV DEBIAN_FRONTEND=noninteractive
USER root

# Install dependencies
RUN apt update && apt upgrade -y \
    && apt install --no-install-recommends -y \
        ca-certificates \
        bash \
        make \
        gcc \
        libc6-dev \
        curl \
        xz-utils \
        git \
        python3 \
        procps \
        openssh-client \
    && apt clean \
    && apt autoremove \
    && rm -rf /var/lib/apt/lists/*

# zig and cargo-zigbuild cross-compile the release builds; libghostty-vt needs exactly zig 0.16.0
ARG ZIG_VERSION=0.16.0
RUN arch="$(uname -m)" \
    && case "$arch" in \
        x86_64)  sum=70e49664a74374b48b51e6f3fdfbf437f6395d42509050588bd49abe52ba3d00 ;; \
        aarch64) sum=ea4b09bfb22ec6f6c6ceac57ab63efb6b46e17ab08d21f69f3a48b38e1534f17 ;; \
        *) echo "No zig build pinned for $arch" >&2; exit 1 ;; \
    esac \
    && curl -fsSL -o /tmp/zig.tar.xz "https://ziglang.org/download/$ZIG_VERSION/zig-$arch-linux-$ZIG_VERSION.tar.xz" \
    && echo "$sum  /tmp/zig.tar.xz" | sha256sum -c - \
    && mkdir -p /opt/zig \
    && tar -xJf /tmp/zig.tar.xz -C /opt/zig --strip-components=1 \
    && rm /tmp/zig.tar.xz
ENV PATH=$PATH:/opt/zig

ARG CARGO_ZIGBUILD_VERSION=0.24.1
RUN arch="$(uname -m)" \
    && case "$arch" in \
        x86_64)  sum=32581c8e13f27a807bb244aaaac870522f5b51263c766cf77b1a99771ce9fa5c ;; \
        aarch64) sum=70bb4c9cc71a6d16211b9079996e3cd588671053312adeff4d043499ed887601 ;; \
        *) echo "No cargo-zigbuild build pinned for $arch" >&2; exit 1 ;; \
    esac \
    && release="cargo-zigbuild-$arch-unknown-linux-gnu" \
    && curl -fsSL -o /tmp/cargo-zigbuild.tar.xz \
        "https://github.com/rust-cross/cargo-zigbuild/releases/download/v$CARGO_ZIGBUILD_VERSION/$release.tar.xz" \
    && echo "$sum  /tmp/cargo-zigbuild.tar.xz" | sha256sum -c - \
    && tar -xJf /tmp/cargo-zigbuild.tar.xz -C /usr/local/bin --strip-components=1 "$release/cargo-zigbuild" \
    && rm /tmp/cargo-zigbuild.tar.xz

# the tests expect nextest's process per test, as herdr's own tooling runs them
ARG CARGO_NEXTEST_VERSION=0.9.154
RUN arch="$(uname -m)" \
    && case "$arch" in \
        x86_64)  sum=4168dffaa1d41dd9490c7027e4f59fe654d0a139cebcc96bf418d42c7c4b0e31 ;; \
        aarch64) sum=991bd6d0abb41769429936b95e3ae3f925e61a6098cc205d73aca3b1bffabe80 ;; \
        *) echo "No cargo-nextest build pinned for $arch" >&2; exit 1 ;; \
    esac \
    && curl -fsSL -o /tmp/cargo-nextest.tar.gz \
        "https://github.com/nextest-rs/nextest/releases/download/cargo-nextest-$CARGO_NEXTEST_VERSION/cargo-nextest-$CARGO_NEXTEST_VERSION-$arch-unknown-linux-gnu.tar.gz" \
    && echo "$sum  /tmp/cargo-nextest.tar.gz" | sha256sum -c - \
    && tar -xzf /tmp/cargo-nextest.tar.gz -C /usr/local/bin cargo-nextest \
    && rm /tmp/cargo-nextest.tar.gz

# Create non-root user
RUN groupadd --gid 1000 user \
    && useradd \
        --uid 1000 \
        --gid user \
        --create-home \
        --home-dir /home/user \
        --shell /bin/bash \
        --skel /etc/skel \
        user \
    && passwd -d user \
    && chown -R user:user /home/user

# Switch to non-root user
USER user
WORKDIR /home/user

# the same Rust as rust-toolchain.toml, in the home directory so the dev container's UID remap re-owns it for cargo and release.sh
COPY --from=rust:1.96.1-slim-trixie@sha256:31ee7fc65186be7e0e0ccb3f2ca305f14e4739e7642a1ae65753aa5d7b874523 --chown=user:user /usr/local/rustup /home/user/.rustup
COPY --from=rust:1.96.1-slim-trixie@sha256:31ee7fc65186be7e0e0ccb3f2ca305f14e4739e7642a1ae65753aa5d7b874523 --chown=user:user /usr/local/cargo /home/user/.cargo
ENV RUSTUP_HOME=/home/user/.rustup \
    CARGO_HOME=/home/user/.cargo \
    PATH=/home/user/.cargo/bin:$PATH
RUN rustup component add rustfmt clippy \
    && cargo --version && cargo-zigbuild --version && cargo nextest --version && zig version

# Reset frontend to interactive
ENV DEBIAN_FRONTEND=dialog
