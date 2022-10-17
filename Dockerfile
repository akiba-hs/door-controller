FROM rustlang/rust:nightly
ARG TARGET_CPU=atmega168pa
WORKDIR /app
RUN apt update && apt install -y gcc-avr avr-libc
RUN rustup component add rust-src --toolchain nightly-x86_64-unknown-linux-gnu
COPY ${TARGET_CPU}.json ${TARGET_CPU}.json
COPY .cargo .cargo
COPY src-stub src
COPY Cargo.toml Cargo.toml
COPY Cargo.lock Cargo.lock

# Cache deps
RUN cargo build --release

# Actual app
COPY . /app
RUN cargo build --release
RUN cp target/${TARGET_CPU}/release/arduino-door-controller.elf image.elf
