use core::fmt::{self, Write};

static mut PRINTER: Option<*mut dyn Write> = None;

pub fn set_printer(w: &mut (dyn Write + 'static)) {
    unsafe { PRINTER = Some(w) };
}

pub fn _print(args: fmt::Arguments) {
    unsafe {
        if let Some(w) = PRINTER {
            let _ = (*w).write_fmt(args);
        }
    }
}

#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => { $crate::library::print::_print(format_args!($($arg)*)) };
}

#[macro_export]
macro_rules! println {
    () => { $crate::print!("\n") };
    ($($arg:tt)*) => {
        $crate::library::print::_print(format_args!("{}\n", format_args!($($arg)*)))
    };
}
