run: build
	sudo avrdude -patmega328p -carduino -P/dev/ttyACM0 -b115200 -D -Uflash:w:target/avr-atmega328p/release/arduino-door-controller.elf:e

build:
	cargo build -Z build-std=core --target avr-atmega328p.json --release