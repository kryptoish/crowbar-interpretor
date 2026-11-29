#![no_std] // For compatibility with npOS
#![no_main]

use core::panic::PanicInfo;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! { // panic handling for program
    loop {
        unsafe { core::arch::asm!("cli; hlt"); } 
    }
}

// Exposes main with C calling conventions
// TODO: adjust/fix when merging to npOS (submodule) (linker changes)
#[unsafe(no_mangle)]
pub extern "C" fn main(_argc: i32, _argv: *const *const u8) -> i32 { // temp unused args
    0
}

