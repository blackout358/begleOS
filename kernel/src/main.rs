#![no_std]
#![no_main]

pub mod drivers;
pub mod library;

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
        console.print_char_set();
        let usize_size = usize::MAX;

        console.write_char('3');
        // println!("Hello");
        let number = 6_u8;
        // console.write_char(number);

        let number_formatted = format_args!("{}", number);
        console.write_fmt(number_formatted);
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
