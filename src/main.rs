struct Canvas {
    width: usize,
    height: usize,
    pixels: Vec<[u8; 3]>, // every pixels RGB
}

impl Canvas {
    fn new(width: usize, height: usize) -> Self {
        Canvas {
            width,
            height,
            pixels: vec![[0, 0, 0]; width * height], // all black
        }
    }

    fn set_pixel(&mut self, x: i32, y: i32, color: [u8; 3]) {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return; // clip out-of-bounds pixels
        }
        self.pixels[y as usize * self.width + x as usize] = color;
    }

    fn save_ppm(&self, path: &str) {
        use std::fmt::Write;
        let mut out = format!("P3\n{} {}\n255\n", self.width, self.height);
        for pixel in &self.pixels {
            write!(out, "{} {} {}  ", pixel[0], pixel[1], pixel[2]).unwrap();
        }
        std::fs::write(path, out).unwrap();
    }
}

#[cfg(any())]
fn draw_line_v1(canvas: &mut Canvas, x0: usize, y0: usize, x1: usize, y1: usize, color: [u8; 3]) {
    let mut t = 0.0_f32;
    while t < 1.0 {
        let x = (x0 as f32 + t * (x1 as f32 - x0 as f32)) as usize;
        let y = (y0 as f32 + t * (y1 as f32 - y0 as f32)) as usize;
        canvas.set_pixel(x, y, color);
        t += 0.01;
    }
}

#[cfg(any())]
fn draw_line_v2(canvas: &mut Canvas, x0: usize, y0: usize, x1: usize, y1: usize, color: [u8; 3]) {
    let dx = (x1 as i32 - x0 as i32).abs();
    let dy = (y1 as i32 - y0 as i32).abs();
    let steps = dx.max(dy) as usize;

    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let x = (x0 as f32 + t * (x1 as f32 - x0 as f32)).round() as usize;
        let y = (y0 as f32 + t * (y1 as f32 - y0 as f32)).round() as usize;
        canvas.set_pixel(x, y, color);
    }
}

// The original function signature uses usize for coordinates.
// usize cannot represent negative numbers, which causes two problems:
// 1. Lines drawn right-to-left or bottom-to-top will panic or wrap around silently.
// 2. Coordinates from camera transforms can be negative before clipping,
//    so forcing them into usize at the API boundary is a bug waiting to happen.
// Fix: use i32 for all coordinates, and do bounds checking inside set_pixel.

#[cfg(any())]
fn draw_line_v3(canvas: &mut Canvas, x0: i32, y0: i32, x1: i32, y1: i32, color: [u8; 3]) {
    let dx = (x1 - x0).abs();
    let dy = (y1 - y0).abs();
    let steps = dx.max(dy);
    if steps == 0 {
        canvas.set_pixel(x0, y0, color);
        return;
    }
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let x = (x0 as f32 + t * (x1 - x0) as f32).round() as i32;
        let y = (y0 as f32 + t * (y1 - y0) as f32).round() as i32;
        canvas.set_pixel(x, y, color);
    }
}

// Bresenham Line Algorithm
fn draw_line(canvas: &mut Canvas, x0: i32, y0: i32, x1: i32, y1: i32, color: [u8; 3]) {
    let dx = (x1 - x0).abs();
    let dy = (y1 - y0).abs();

    // step direction for each axis
    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };

    let mut x = x0;
    let mut y = y0;

    // initial error: offset by dx/2 to center the rounding
    let mut err = dx - dy;

    loop {
        canvas.set_pixel(x, y, color);

        if x == x1 && y == y1 {
            break;
        }

        let e2 = 2 * err;

        // if error exceeds threshold, step in x
        if e2 > -dy {
            err -= dy;
            x += sx;
        }

        // if error exceeds threshold, step in y
        if e2 < dx {
            err += dx;
            y += sy;
        }
    }
}

fn main() {
    let mut canvas = Canvas::new(400, 400);
    // a shallow line
    draw_line(&mut canvas, 10, 50, 390, 80, [255, 255, 255]);
    // a steep line
    draw_line(&mut canvas, 50, 10, 80, 390, [255, 0, 0]);
    // a 45-degree line
    draw_line(&mut canvas, 10, 10, 390, 390, [0, 255, 0]);
    // a right-to-left line
    draw_line(&mut canvas, 390, 50, 10, 50, [255, 255, 0]);
    // a out-of-canvas line
    draw_line(&mut canvas, 10, 10, 500, 300, [255, 0, 255]);
    // a negative coordinates
    draw_line(&mut canvas, 10, 300, 390, -50, [0, 0, 255]);

    canvas.save_ppm("output.ppm");
}
