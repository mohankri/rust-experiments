#![no_std]
#![no_main]

use core::panic::PanicInfo;

#[no_mangle]
pub extern "C" fn Reset() -> ! {
    main()
}

fn main() -> ! {
    let mut _counter: u32 = 0;

    loop {
        unsafe { core::ptr::read_volatile(&_counter) };
    }
}

#[link_section = ".vector_table.reset_vector"]
#[no_mangle]
pub static RESET_VECTOR: unsafe extern "C" fn() -> ! = Reset;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

