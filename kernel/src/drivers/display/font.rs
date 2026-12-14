const PSF1_HEADER: usize = 4;

pub struct Font<'a> {
    glyphs: &'a [u8],
    count: usize,
    width: usize,
    height: usize,
    glyph_size: usize,
}

impl<'a> Font<'a> {
    pub fn parse(data: &'a [u8]) -> Self {
        let count: usize = if data[2] & 1 != 0 { 512 } else { 256 };
        let glyph_size: usize = data[3] as usize;

        Self {
            glyphs: &data[PSF1_HEADER..],
            count,
            width: 8,
            height: glyph_size,
            glyph_size,
        }
    }

    pub fn get_glyph(&self, c: char) -> &'a [u8] {
        let mut idx = c as usize;

        if idx >= self.count {
            idx = b'?' as usize;
        }

        let start = idx * self.glyph_size;
        let end = start + self.glyph_size;

        &self.glyphs[start..end]
    }

    pub fn width(&self) -> usize {
        self.width
    }
    pub fn height(&self) -> usize {
        self.height
    }

    pub fn get_font_count(&self) -> usize {
        self.count
    }
}
