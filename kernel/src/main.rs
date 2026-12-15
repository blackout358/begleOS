#![no_std]
#![no_main]

pub mod drivers;
pub mod library;

use core::fmt::{self, Write};

use bootloader_api::{BootInfo, entry_point};

use crate::{
    drivers::display::{console::Console, display::DisplayDriver, font::Font},
    library::print::set_print_function,
};

const FONT_DATA: &[u8] = include_bytes!("../assets/ter-116n.psf");

entry_point!(kernel_main);

fn kernel_main(bootinfo: &'static mut BootInfo) -> ! {
    if let Some(framebuffer) = bootinfo.framebuffer.as_mut() {
        let font = Font::parse(FONT_DATA);
        let mut display = DisplayDriver::new(framebuffer);
        let mut console = Console::new(display, font);
        // PRINT_CALLBACK = Some(console_helper);
        console.print_char_set();
        console.new_line();
        console.print_char_set();
        let usize_size = usize::MAX;
        // let console_ptr: usize = unsafe { core::mem::transmute(console) };
        let m: fn(&mut Console<'static>, &str) -> fmt::Result =
            <Console<'static> as fmt::Write>::write_str;
        let f: fn(*mut (), &str) = unsafe { core::mem::transmute(m) };
        set_print_function(f, &mut console as *mut Console as *mut ());
        // let asd = console.write_str as usize;

        // console.write_char('3');
        println!("Hello");
        print!("Hello");
        let number = 6_u8;
        // console.write_char(number);

        let number_formatted = format_args!("{}", number);
        // console.write_fmt(number_formatted);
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
