FROM rust:1.100.1-bookworm@sha256:e8e9a26557403bec5a37ba8b0c3f57ec0992f984ade7dee820071ab418a86b85 AS toolchain
WORKDIR /build

FROM toolchain AS app-build
COPY Cargo.toml Cargo.lock ./
COPY src/ src/
RUN cargo build --release --locked --bin http-example-server

FROM toolchain AS migrate-build
RUN cargo install sqlx-cli --version 0.8.6 --locked --no-default-features --features rustls,postgres --root /out

FROM debian:bookworm-slim@sha256:e67eeead736ff7bbe258ef088bff683635c561b1fcfefad0806c1df4ab49ce0e AS runtime
# The Rust builder includes Debian's CA bundle; native-root Rustls clients use it at runtime.
COPY --from=toolchain /etc/ssl/certs/ca-certificates.crt /etc/ssl/certs/ca-certificates.crt
WORKDIR /app
USER 10001:10001

FROM runtime AS migrate
COPY --from=migrate-build /out/bin/sqlx /usr/local/bin/sqlx
COPY migrations/ migrations/
ENTRYPOINT ["/usr/local/bin/sqlx"]
CMD ["migrate", "run"]

FROM runtime AS app
COPY --from=app-build /build/target/release/http-example-server /usr/local/bin/http-example-server
ENV APP_ENVIRONMENT=production \
    APP_SERVER__HOST=0.0.0.0 \
    APP_SERVER__PORT=8080 \
    APP_LOGGING__JSON_FORMAT=true
EXPOSE 8080/tcp
ENTRYPOINT ["/usr/local/bin/http-example-server"]
