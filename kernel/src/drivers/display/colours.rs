#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Colour {
    Black,
    Red,
    Green,
    Yellow,
    Blue,
    Magenta,
    Cyan,
    White,
    DarkGray,
    BrightRed,
    BrightGreen,
    BrightYellow,
    BrightBlue,
    BrightMagenta,
    BrightCyan,
    BrightWhite,
    PanicOrange,
}

impl Colour {
    pub fn as_rgb(self) -> [u8; 3] {
        match self {
            Colour::Black => [0, 0, 0],
            Colour::Red => [170, 0, 0],
            Colour::Green => [0, 170, 0],
            Colour::Yellow => [170, 170, 0],
            Colour::Blue => [0, 0, 170],
            Colour::Magenta => [170, 0, 170],
            Colour::Cyan => [0, 170, 170],
            Colour::White => [170, 170, 170],
            Colour::DarkGray => [85, 85, 85],
            Colour::BrightRed => [255, 85, 85],
            Colour::BrightGreen => [85, 255, 85],
            Colour::BrightYellow => [255, 255, 85],
            Colour::BrightBlue => [85, 85, 255],
            Colour::BrightMagenta => [255, 85, 255],
            Colour::BrightCyan => [85, 255, 255],
            Colour::BrightWhite => [255, 255, 255],
            Colour::PanicOrange => [255, 140, 0],
        }
    }
}
