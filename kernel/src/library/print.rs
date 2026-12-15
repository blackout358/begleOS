use core::fmt;
use core::sync::atomic::AtomicUsize;

use crate::drivers::display::console::Console;

// use crate::spin_lock::Spinlock;

static mut PRINT_FN: Option<fn(*mut (), &str)> = None;
static mut PRINT_CTX: *mut () = core::ptr::null_mut();

pub struct GenericWriter;
impl fmt::Write for GenericWriter {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        unsafe {
            if let Some(f) = PRINT_FN {
                f(PRINT_CTX, s);
            }
        }
        Ok(())
    }
}

pub fn set_print_function(f: fn(*mut (), &str), ctx: *mut ()) {
    unsafe {
        PRINT_FN = Some(f);
        PRINT_CTX = ctx;
    }
}

#[macro_export]
macro_rules! println {
    ($($arg:tt)*) => {
        let _ = write!($crate::library::print::GenericWriter, $($arg)*);
        let _ = write!($crate::library::print::GenericWriter, "\n");
    };
}
#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => {
        let _ = write!($crate::library::print::GenericWriter, $($arg)*);
    };
}
