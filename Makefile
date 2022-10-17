run: build
	sudo avrdude -patmega168 -carduino -P/dev/ttyUSB0 -b19200 -D -Uflash:w:target/atmega168pa/release/arduino-door-controller.elf:e

build: src
	cargo build -Z build-std=core --target ./atmega168pa.json --release

terminal:
	sudo screen /dev/ttyACM0 9600