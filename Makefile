run: build
	sudo avrdude -patmega168 -carduino -P/dev/tty.usbserial-A50285BI -b19200 -D -Uflash:w:target/atmega168pa/release/arduino-door-controller.elf:e

build: src
	cargo build --release

terminal:
	sudo screen /dev/tty.usbserial-A50285BI 9600