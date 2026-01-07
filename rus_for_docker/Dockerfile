FROM rust:1.72

WORKDIR /rust

COPY . .

RUN cargo build --release

CMD ["cargo", "test"]