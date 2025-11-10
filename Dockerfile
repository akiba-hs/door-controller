FROM rustlang/rust:nightly
WORKDIR /app
RUN apt update && apt install -y gcc-avr avr-libc
RUN rustup component add rust-src --toolchain nightly-x86_64-unknown-linux-gnu
COPY .cargo .cargo
COPY src-stub src
COPY Cargo.toml Cargo.toml
COPY Cargo.lock Cargo.lock
RUN sed -i '/^lock/d' Cargo.toml

# Cache deps
RUN cargo build --release

# Actual app
COPY . /app
RUN cargo build --release
RUN cp target/atmega168pa/release/arduino-door-controller.elf image.elf
