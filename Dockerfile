# ─── Stage 1: Builder ─────────────────────────────────────────────────────────
# Gunakan official Rust image untuk compile binary.
# Pisahkan build stage agar final image tidak membawa Rust toolchain (~1GB).
FROM rust:1.92-slim AS builder

WORKDIR /app

# Install build dependencies
RUN apt-get update && apt-get install -y pkg-config libssl-dev && rm -rf /var/lib/apt/lists/*

# Copy manifest dulu untuk cache layer dependencies.
# Kalau Cargo.toml/Cargo.lock tidak berubah, layer ini di-cache dan build lebih cepat.
COPY Cargo.toml Cargo.lock ./

# Dummy build untuk cache dependencies
RUN mkdir src && echo "fn main() {}" > src/main.rs && echo "pub fn dummy() {}" > src/lib.rs
RUN cargo build --release --bin clipper-server 2>/dev/null || true
RUN rm -rf src

# Copy source dan build final binary
COPY src ./src
RUN touch src/main.rs src/lib.rs src/server.rs && cargo build --release --bin clipper-server

# ─── Stage 2: Runtime ─────────────────────────────────────────────────────────
# Image minimal — hanya binary + runtime dependencies (ffmpeg, yt-dlp, curl).
# Tidak ada Rust toolchain, tidak ada source code.
FROM debian:bookworm-slim

# Install runtime dependencies:
#   ffmpeg  — video processing (clip, transcode)
#   yt-dlp  — YouTube video download
#   curl    — Gemini API calls dari dalam binary
#   ca-certificates — HTTPS support
RUN apt-get update && apt-get install -y \
    ffmpeg \
    curl \
    ca-certificates \
    python3 \
    && curl -L https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp -o /usr/local/bin/yt-dlp \
    && chmod +x /usr/local/bin/yt-dlp \
    && rm -rf /var/lib/apt/lists/*

# Copy binary dari builder stage
COPY --from=builder /app/target/release/clipper-server /usr/local/bin/clipper-server

# Working directory untuk output files (clips hasil processing)
WORKDIR /workspace

# Port default — bisa di-override via PORT env var
EXPOSE 8080

# Jalankan HTTP server
CMD ["clipper-server"]
