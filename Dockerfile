# Build the two listeners and their embedded browser runtimes directly from this checkout.
FROM node:26.5.0-bookworm-slim AS node
FROM rust:1.99.0-bookworm AS cowork-build
ARG CARGO_BUILD_JOBS=4
COPY --from=node /usr/local/bin/node /usr/local/bin/node
COPY --from=node /usr/local/lib/node_modules/npm /opt/npm
RUN apt-get update && apt-get install -y --no-install-recommends cmake \
    && rustup target add wasm32-unknown-unknown \
    && cargo install wasm-bindgen-cli --version 0.2.129 --locked
WORKDIR /src
COPY . .
RUN node /opt/npm/bin/npm-cli.js ci --ignore-scripts \
    && cargo run --release --locked -p richview-build -- --cowork \
    && mkdir -p /out/notices && cp target/release/richview target/release/richview-sql-worker /out/ \
    && cp LICENSE tmp/THIRD-PARTY-NOTICES.txt /out/notices/ \
    && cp -r crates/richview-chart-spec/assets/font-licenses /out/notices/report-fonts \
    && cp -r assets/showcase/fonts/licenses /out/notices/showcase-fonts

FROM debian:bookworm-slim
RUN groupadd --gid 10001 richview && useradd --uid 10001 --gid 10001 --no-create-home richview \
    && mkdir /data && chown richview:richview /data
COPY --from=cowork-build /out/richview /out/richview-sql-worker /usr/local/bin/
COPY --from=cowork-build /out/notices /usr/share/doc/richview
WORKDIR /data
ENV RICHVIEW_BIND=0.0.0.0 RICHVIEW_DATA_DIR=/data PORT=8080 \
    RICHVIEW_PUBLIC_URL=http://127.0.0.1:8080 RICHVIEW_REPORT_ORIGIN=http://localhost:8081
USER 10001:10001
VOLUME ["/data"]
EXPOSE 8080 8081
CMD ["richview", "server"]
