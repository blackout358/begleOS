#![no_std]
#![no_main]

pub mod drivers;
pub mod library;

use core::fmt::{self, Write};

use bootloader_api::{BootInfo, entry_point};

use crate::{
    drivers::display::{console::Console, display::DisplayDriver, font::Font},
    library::print::set_printer,
};

const FONT_DATA: &[u8] = include_bytes!("../assets/ter-116n.psf");

entry_point!(kernel_main);

fn kernel_main(bootinfo: &'static mut BootInfo) -> ! {
    if let Some(framebuffer) = bootinfo.framebuffer.as_mut() {
        let font = Font::parse(FONT_DATA);
        let mut display = DisplayDriver::new(framebuffer);
        let mut console = Console::new(display, font);
        console.print_char_set();
        console.new_line();
        console.print_char_set();

        set_printer(&mut console);

        let u_max = usize::MAX;
        let mut u_mut = u_max;
        let mut count = 0;

        while u_mut != 0 {
            count += 1;
            u_mut >>= 1;
        }

        println!("usize max: {}", u_max);
        println!("Bit Count: {}", count);

        println!("Hello");
        let usize_max = usize::MAX;
        println!("{}", usize_max);
    }

    loop {
        unsafe { core::arch::asm!("hlt") }
    }
}

#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    loop {
        unsafe {
            core::arch::asm!("hlt");
        }
    }
}
