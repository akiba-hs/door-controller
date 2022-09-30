FROM rustlang/rust:nightly
WORKDIR /app
COPY . /app
RUN make build