FROM node:26-bookworm-slim AS web-build
WORKDIR /workspace/web
COPY web/package.json web/package-lock.json ./
RUN npm ci
COPY web/ ./
RUN npm run build

FROM rust:1.98.1-bookworm AS server-build
WORKDIR /workspace
COPY Cargo.toml Cargo.lock ./
COPY src/ src/
COPY dic/ dic/
COPY server/ server/
RUN cargo build --release --locked -p segzify-server

FROM debian:bookworm-slim AS runtime
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 --create-home segzify
WORKDIR /app
COPY --from=server-build /workspace/target/release/segzify-server /app/segzify-server
COPY --from=web-build /workspace/web/build/ /app/static/
ENV PORT=8080
ENV STATIC_DIR=/app/static
USER 10001:10001
EXPOSE 8080
CMD ["/app/segzify-server"]
