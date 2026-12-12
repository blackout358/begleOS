use crate::drivers::display::{colours::Colour, display::DisplayDriver};

const RED_SMILE: [(usize, usize); 12] = [
    (2, 0),
    (5, 0), // eyes
    (2, 1),
    (5, 1),
    (0, 3),
    (7, 3), // smile
    (1, 4),
    (6, 4),
    (2, 5),
    (3, 5),
    (4, 5),
    (5, 5),
];

pub fn draw_smile(display: &mut DisplayDriver, colour: &Colour) {
    const SCALE: usize = 8;
    let (ox, oy) = (40, 40);

    for &(x, y) in RED_SMILE.iter() {
        for dy in 0..SCALE {
            for dx in 0..SCALE {
                display.draw_pixel(ox + x * SCALE + dx, oy + y * SCALE + dy, *colour);
            }
        }
    }
}

pub fn draw_traffic_light(display: &mut DisplayDriver, x: usize, y: usize) {
    display.fill_rect(x, y, 40, 110, Colour::DarkGray); // body
    display.fill_rect(x + 8, y + 8, 24, 24, Colour::BrightRed); // top lamp
    display.fill_rect(x + 8, y + 43, 24, 24, Colour::BrightYellow); // middle lamp
    display.fill_rect(x + 8, y + 78, 24, 24, Colour::BrightGreen); // bottom lamp
}

pub fn draw_tunnel(display: &mut DisplayDriver, x: usize, y: usize) {
    const COLOURS: [Colour; 6] = [
        Colour::BrightRed,
        Colour::BrightYellow,
        Colour::BrightGreen,
        Colour::BrightCyan,
        Colour::BrightBlue,
        Colour::BrightMagenta,
    ];
    let (size, step) = (200, 10);

    for i in 0..10 {
        let inset = i * step;
        display.fill_rect(
            x + inset,
            y + inset,
            size - 2 * inset,
            size - 2 * inset,
            COLOURS[i % COLOURS.len()],
        );
    }
}

pub fn draw_robot(d: &mut DisplayDriver, x: usize, y: usize) {
    // Antenna
    d.fill_rect(x + 45, y + 8, 2, 10, Colour::White);
    d.fill_rect(x + 40, y, 12, 8, Colour::BrightRed);

    // Head with eyes and a mouth
    d.fill_rect(x + 16, y + 18, 60, 44, Colour::White);
    d.draw_rect(x + 16, y + 18, 60, 44, Colour::Black);
    d.fill_rect(x + 28, y + 30, 12, 12, Colour::BrightCyan);
    d.fill_rect(x + 52, y + 30, 12, 12, Colour::BrightCyan);
    d.fill_rect(x + 28, y + 50, 36, 6, Colour::Black);
    for i in 1..4 {
        d.draw_vline(x + 28 + i * 9, y + 50, 6, Colour::White); // teeth
    }

    // Neck
    d.fill_rect(x + 40, y + 62, 12, 6, Colour::DarkGray);

    // Body with a control panel
    d.fill_rect(x + 13, y + 68, 66, 50, Colour::BrightBlue);
    d.draw_rect(x + 13, y + 68, 66, 50, Colour::Black);
    d.fill_rect(x + 26, y + 78, 40, 24, Colour::DarkGray);
    d.fill_rect(x + 32, y + 84, 8, 8, Colour::BrightRed);
    d.fill_rect(x + 44, y + 84, 8, 8, Colour::BrightYellow);
    d.fill_rect(x + 56, y + 84, 8, 8, Colour::BrightGreen);

    // Arms
    d.fill_rect(x, y + 70, 12, 40, Colour::DarkGray);
    d.fill_rect(x + 80, y + 70, 12, 40, Colour::DarkGray);

    // Legs and feet
    d.fill_rect(x + 26, y + 118, 12, 20, Colour::DarkGray);
    d.fill_rect(x + 56, y + 118, 12, 20, Colour::DarkGray);
    d.fill_rect(x + 20, y + 138, 24, 8, Colour::Black);
    d.fill_rect(x + 50, y + 138, 24, 8, Colour::Black);
}
