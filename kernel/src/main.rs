#![no_std]
#![no_main]

pub mod drivers;

use core::fmt::Write;

use bootloader_api::{BootInfo, entry_point};

use crate::drivers::display::{
    colours::Colour, console::Console, display::DisplayDriver, font::Font, pixel_art,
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
        let _ = console.write_char('3');
        let _ = console.write_str("\nHello Begle!\n");
        let _ = console.write_str("\nIt is 2026-12-12 00:39\n");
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
