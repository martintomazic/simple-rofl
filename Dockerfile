FROM rust:1.87-alpine AS builder
WORKDIR /app
RUN apk add --no-cache musl-dev
COPY . .
RUN cargo build --release

FROM alpine:3.21
COPY --from=builder /app/target/release/simple-rofl /usr/local/bin/simple-rofl
EXPOSE 8080
CMD ["simple-rofl"]
