# Build natively for the selected Docker platform (amd64 or arm64).
FROM rust:1.91.1-slim-bookworm AS build
WORKDIR /build
RUN rustup component add --toolchain 1.91.1 rustfmt clippy
ENV CARGO_NET_OFFLINE=true
COPY . .
RUN cargo test --locked --offline \
    && cargo build --release --locked --offline

FROM debian:bookworm-slim AS runtime
COPY --from=build /build/target/release/neurocore-lab /usr/local/bin/neurocore-lab
USER 65532:65532
WORKDIR /tmp
ENTRYPOINT ["/usr/local/bin/neurocore-lab"]
CMD ["--ticks", "20"]
