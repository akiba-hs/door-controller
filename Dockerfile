FROM rustlang/rust:nightly
WORKDIR /app
RUN apt update && apt install -y gcc-avr avr-libc
RUN rustup component add rust-src --toolchain nightly-x86_64-unknown-linux-gnu
COPY avr-atmega328p.json avr-atmega328p.json 
COPY .cargo .cargo
COPY src-stub src
COPY Cargo.toml Cargo.toml
COPY Cargo.lock Cargo.lock

# Cache deps
RUN cargo build --release

# Actual app
COPY . /app
RUN cargo build --release
RUN cp target/avr-atmega328p/release/arduino-door-controller.elf image.elf