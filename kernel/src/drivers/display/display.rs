use bootloader_api::info::{FrameBuffer, PixelFormat};

use crate::drivers::display::{colours::Colour, cursor::Cursor, font::Font};

const BYTES_PER_PIXEL: usize = 4;

pub struct DisplayDriver<'a> {
    buffer: &'a mut [u8],
    stride: usize,
    width: usize,
    height: usize,
    pixel_format: PixelFormat,
}

impl<'a> DisplayDriver<'a> {
    pub fn new(framebuffer: &'a mut FrameBuffer) -> Self {
        let info = framebuffer.info();
        let buff_mut = framebuffer.buffer_mut();

        let mut display = Self {
            buffer: buff_mut,
            stride: info.stride,
            width: info.width,
            height: info.height,
            pixel_format: info.pixel_format,
        };
        display.fill_with_colour(Colour::Black);
        display
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    #[inline(always)]
    fn format_pixel(&self, colour: Colour) -> [u8; 4] {
        let [r, g, b] = colour.as_rgb();

        let raw_colour = match self.pixel_format {
            bootloader_api::info::PixelFormat::Bgr => [b, g, r, 0x00],
            bootloader_api::info::PixelFormat::Rgb => [r, g, b, 0x00],
            _ => [r, g, b, 0x00],
        };

        raw_colour
    }

    pub fn fill_with_colour(&mut self, colour: Colour) {
        let raw_colour = self.format_pixel(colour);

        for chunk in self.buffer.chunks_exact_mut(BYTES_PER_PIXEL) {
            chunk.copy_from_slice(&raw_colour);
        }
    }

    pub fn draw_pixel(&mut self, x: usize, y: usize, colour: Colour) {
        if x >= self.width || y >= self.height {
            return;
        }

        let raw_pixel = self.format_pixel(colour);

        let offset = (y * self.stride + x) * BYTES_PER_PIXEL;

        self.buffer[offset..offset + BYTES_PER_PIXEL].copy_from_slice(&raw_pixel);
    }

    pub fn draw_hline(&mut self, x: usize, y: usize, len: usize, colour: Colour) {
        if y >= self.height || x >= self.width {
            return;
        }
        let raw = self.format_pixel(colour);
        let x_end = x.saturating_add(len).min(self.width);
        let start = (y * self.stride + x) * BYTES_PER_PIXEL;
        let end = (y * self.stride + x_end) * BYTES_PER_PIXEL;

        for chunk in self.buffer[start..end].chunks_exact_mut(BYTES_PER_PIXEL) {
            chunk.copy_from_slice(&raw);
        }
    }

    pub fn draw_vline(&mut self, x: usize, y: usize, len: usize, colour: Colour) {
        let y_end = y.saturating_add(len).min(self.height);
        for row in y..y_end {
            self.draw_pixel(x, row, colour);
        }
    }

    pub fn draw_rect(&mut self, x: usize, y: usize, w: usize, h: usize, colour: Colour) {
        if w == 0 || h == 0 {
            return;
        }
        self.draw_hline(x, y, w, colour); // top
        self.draw_hline(x, y + h - 1, w, colour); // bottom
        self.draw_vline(x, y, h, colour); // left
        self.draw_vline(x + w - 1, y, h, colour); // right
    }

    pub fn fill_rect(&mut self, x: usize, y: usize, w: usize, h: usize, colour: Colour) {
        let y_end = y.saturating_add(h).min(self.height);
        for row in y..y_end {
            self.draw_hline(x, row, w, colour);
        }
    }
}
