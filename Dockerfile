# Builder Stage
FROM rust:1.75-slim-bookworm as builder

WORKDIR /app
COPY . .

# Build release binary
RUN cargo build --release

# Runtime Stage
FROM debian:bookworm-slim

# The app shells out to 'git', so it must be installed in the runtime image
RUN apt-get update && \
    apt-get install -y git ca-certificates openssl && \
    rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy binary from builder
COPY --from=builder /app/target/release/kratix-hcl-generator /usr/local/bin/kratix-hcl-generator

# Ensure we have a directory for the volume mount
RUN mkdir -p /repo

# Environment defaults
ENV GIT_REPO_PATH="/repo"
ENV PORT=3000
ENV RUST_LOG=info

CMD ["kratix-hcl-generator"]
