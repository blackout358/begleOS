use core::fmt;

use crate::drivers::display::{
    colours::Colour, cursor::Cursor, display::DisplayDriver, font::Font,
};
const LINE_SPACING: usize = 4;

pub struct Console<'a> {
    display: DisplayDriver<'a>,
    font: Font<'static>,
    cursor: Cursor,
    cols: usize,
    rows: usize,
    fg: Colour,
    bg: Colour,
}

impl<'a> Console<'a> {
    pub fn new(display: DisplayDriver<'a>, font: Font<'static>) -> Self {
        let cols = display.width() / font.width();
        let rows = display.height() / font.height();
        let cursor = Cursor::new(
            display.width(),
            display.height(),
            font.width(),
            font.height(),
            LINE_SPACING,
        );

        Self {
            display,
            font,
            cursor,
            cols,
            rows,
            fg: Colour::White,
            bg: Colour::Black,
        }
    }

    pub fn set_colours(&mut self, fg: Colour, bg: Colour) {
        self.fg = fg;
        self.bg = bg;
    }

    pub fn clear(&mut self) {
        self.display.fill_with_colour(self.bg);
        self.cursor.reset();
    }

    pub fn put_char(&mut self, c: char) {
        match c {
            '\n' => self.new_line(),
            '\r' => self.carriage_return(),
            _ => {
                let glyph = self.font.get_glyph(c);
                self.draw_glyph(&glyph);
                self.cursor.advance();
            }
        }
    }

    fn draw_glyph(&mut self, glyph: &[u8]) {
        for row in 0..self.font.height() {
            for col in 0..self.font.width() {
                if glyph[row] & (0x80 >> col) != 0 {
                    self.display
                        .draw_pixel(self.cursor.x + col, self.cursor.y + row, self.fg);
                }
            }
        }
    }

    pub fn new_line(&mut self) {
        self.cursor.new_line();
    }

    pub fn carriage_return(&mut self) {
        self.cursor.carriage_return();
    }

    pub fn print_char_set(&mut self) {
        for n in 0..=(self.font.get_font_count() - 1) as u8 {
            self.put_char(n as char);
        }
    }
}

impl fmt::Write for Console<'_> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for c in s.chars() {
            self.put_char(c);
        }
        Ok(())
    }
}

// #[macro_export]
// macro_rules! println {
//     ($($arg:tt)*) => {
//         let _ = write!($crate::drivers::display::console::Console, $($arg)*);
//         let _ = write!($crate::print::GenericWriter, "\n");
//     };
// }
// #[macro_export]
// macro_rules! kprint {
//     ($($arg:tt)*) => {
//         let _ = write!($crate::print::GenericWriter, $($arg)*);
//     };
// }
