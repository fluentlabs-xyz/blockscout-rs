#![no_std]

#[no_mangle]
pub extern "C" fn add(left: u32, right: u32) -> u32 {
    left.wrapping_add(right)
}

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}
