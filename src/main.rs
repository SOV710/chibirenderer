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

    fn set_pixel(&mut self, x: usize, y: usize, color: [u8; 3]) {
        if x < self.width && y < self.height {
            self.pixels[y * self.width + x] = color;
        }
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

fn main() {
    let mut canvas = Canvas::new(400, 400);
    // a shallow line
    draw_line_v2(&mut canvas, 10, 50, 390, 80, [255, 255, 255]);
    // a steep line
    draw_line_v2(&mut canvas, 50, 10, 80, 390, [255, 0, 0]);
    // a 45-degree line
    draw_line_v2(&mut canvas, 10, 10, 390, 390, [0, 255, 0]);
    canvas.save_ppm("output.ppm");
}
