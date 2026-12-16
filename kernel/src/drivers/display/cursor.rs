pub struct Cursor {
    pub x: usize,
    pub y: usize,
    cell_w: usize,
    cell_h: usize, // glyph height + line spacing
    screen_w: usize,
    screen_h: usize,
}

impl Cursor {
    pub fn new(
        screen_w: usize,
        screen_h: usize,
        glyph_w: usize,
        glyph_h: usize,
        line_spacing: usize,
    ) -> Self {
        Self {
            x: 0,
            y: 0,
            cell_w: glyph_w,
            cell_h: glyph_h + line_spacing,
            screen_w,
            screen_h,
        }
    }

    pub fn reset(&mut self) {
        self.x = 0;
        self.y = 0;
    }

    pub fn cell_height(&self) -> usize {
        self.cell_h
    }

    #[inline]
    pub fn carriage_return(&mut self) {
        self.x = 0;
    }

    pub fn new_line(&mut self) {
        self.y += self.cell_h;
        self.carriage_return();
    }

    pub fn advance(&mut self) {
        self.x += self.cell_w;
        if self.x + self.cell_w > self.screen_w {
            self.new_line();
        }
    }
}
