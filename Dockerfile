FROM rustlang/rust@sha256:102544a849239fbaef0ab35c4d8f28855984124751174420e92db219aa419095
ARG TARGET_CPU=atmega168pa
WORKDIR /app
RUN apt update && apt install -y gcc-avr avr-libc
RUN rustup component add rust-src --toolchain nightly-x86_64-unknown-linux-gnu
COPY ${TARGET_CPU}.json ${TARGET_CPU}.json
COPY .cargo .cargo
COPY src-stub src
RUN mkdir -p lock/src && echo "#![no_std]" > lock/src/lib.rs
COPY lock/Cargo.toml lock/Cargo.toml
COPY Cargo.toml Cargo.toml
COPY Cargo.lock Cargo.lock

# Cache deps
RUN cargo build --release --target atmega168pa.json -Z build-std=core

# Actual app
COPY . /app
RUN cargo build --release --target atmega168pa.json -Z build-std=core
RUN cp target/${TARGET_CPU}/release/arduino-door-controller.elf image.elf
