FROM rust:1.87-alpine AS builder
WORKDIR /app
COPY . .
RUN cargo build --release

FROM alpine:3.21
COPY --from=builder /app/target/release/simple-rofl /usr/local/bin/simple-rofl
CMD ["simple-rofl"]
