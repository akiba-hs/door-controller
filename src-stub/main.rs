#![no_std]
#![no_main]

// Empty program to cache dependencies in Docker

use core::panic::PanicInfo;

#[no_mangle]
pub extern fn main() {
}

#[panic_handler]
fn handler(_info: &PanicInfo) -> ! {
    loop {}
}