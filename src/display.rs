use pixels::{Pixels, SurfaceTexture};
use std::sync::Arc;
use winit::dpi::{LogicalSize, PhysicalSize};
use winit::event_loop::ActiveEventLoop;
use winit::window::Window;

const SCALE: f64 = 10.0;
const DISPLAY_AREA_WIDTH: u32 = 128;
const DISPLAY_AREA_HEIGHT: u32 = 64;
const LEGEND_HEIGHT: u32 = 32;
const PRESENTATION_HEIGHT: u32 = DISPLAY_AREA_HEIGHT + LEGEND_HEIGHT;
const KEY_LEGEND: [&str; 4] = [
    "1 2 3 4: 1 2 3 C",
    "Q W E R: 4 5 6 D",
    "A S D F: 7 8 9 E",
    "Z X C V: A 0 B F",
];

struct Framebuffer {
    pixels: Vec<bool>,
    width: u32,
    height: u32,
}

impl Framebuffer {
    fn new(width: u32, height: u32) -> Self {
        Self {
            pixels: vec![false; (width * height) as usize],
            width,
            height,
        }
    }

    fn clear(&mut self) {
        self.pixels.fill(false);
    }

    fn resize(&mut self, width: u32, height: u32) {
        self.width = width;
        self.height = height;
        self.pixels = vec![false; (width * height) as usize];
    }

    fn get(&self, x: u32, y: u32) -> bool {
        self.pixels[self.index(x, y)]
    }

    fn set(&mut self, x: u32, y: u32, color: bool) {
        let index = self.index(x, y);
        self.pixels[index] = color;
    }

    fn scroll_down(&mut self, rows: u32) {
        if rows == 0 {
            return;
        }

        let mut next = vec![false; self.pixels.len()];
        for y in rows..self.height {
            for x in 0..self.width {
                let destination = (y * self.width + x) as usize;
                next[destination] = self.get(x, y - rows);
            }
        }
        self.pixels = next;
    }

    fn scroll_right(&mut self, columns: u32) {
        self.scroll_horizontal(columns as i32);
    }

    fn scroll_left(&mut self, columns: u32) {
        self.scroll_horizontal(-(columns as i32));
    }

    fn scroll_horizontal(&mut self, offset: i32) {
        let mut next = vec![false; self.pixels.len()];
        for y in 0..self.height {
            for x in 0..self.width {
                let source_x = x as i32 - offset;
                if (0..self.width as i32).contains(&source_x) {
                    let destination = (y * self.width + x) as usize;
                    next[destination] = self.get(source_x as u32, y);
                }
            }
        }
        self.pixels = next;
    }

    fn index(&self, x: u32, y: u32) -> usize {
        assert!(x < self.width, "x coordinate is outside the display");
        assert!(y < self.height, "y coordinate is outside the display");
        (y * self.width + x) as usize
    }
}

pub struct Display {
    window: Arc<Window>,
    pixels: Pixels<'static>,
    framebuffer: Framebuffer,
}

impl Display {
    pub fn new(event_loop: &ActiveEventLoop, width: u32, height: u32) -> Self {
        let attributes = Window::default_attributes()
            .with_title("CHIP-8 Emulator")
            .with_inner_size(LogicalSize::new(
                DISPLAY_AREA_WIDTH as f64 * SCALE,
                PRESENTATION_HEIGHT as f64 * SCALE,
            ));
        let window = Arc::new(
            event_loop
                .create_window(attributes)
                .expect("failed to create window"),
        );
        let size = window.inner_size();
        let surface_texture = SurfaceTexture::new(size.width, size.height, window.clone());
        let pixels = Pixels::new(DISPLAY_AREA_WIDTH, PRESENTATION_HEIGHT, surface_texture)
            .expect("failed to create pixel buffer");

        Self {
            window,
            pixels,
            framebuffer: Framebuffer::new(width, height),
        }
    }

    pub fn clear(&mut self) {
        self.framebuffer.clear();
    }

    pub fn set_resolution(&mut self, width: u32, height: u32) {
        if self.width() == width && self.height() == height {
            return;
        }

        self.framebuffer.resize(width, height);
    }

    pub fn render(&mut self) -> Result<(), pixels::Error> {
        let framebuffer = &self.framebuffer;
        let frame = self.pixels.frame_mut();
        for pixel in frame.chunks_exact_mut(4) {
            pixel.copy_from_slice(&[0, 0, 0, 255]);
        }

        let pixel_scale = DISPLAY_AREA_WIDTH / framebuffer.width;
        debug_assert_eq!(framebuffer.height * pixel_scale, DISPLAY_AREA_HEIGHT);
        for y in 0..framebuffer.height {
            for x in 0..framebuffer.width {
                if !framebuffer.get(x, y) {
                    continue;
                }

                for scaled_y in 0..pixel_scale {
                    for scaled_x in 0..pixel_scale {
                        write_pixel(
                            frame,
                            x * pixel_scale + scaled_x,
                            y * pixel_scale + scaled_y,
                            [255, 255, 255, 255],
                        );
                    }
                }
            }
        }

        draw_key_legend(frame);
        self.pixels.render()
    }

    pub fn request_redraw(&self) {
        self.window.request_redraw();
    }

    pub fn resize_surface(&mut self, size: PhysicalSize<u32>) {
        if size.width == 0 || size.height == 0 {
            return;
        }

        self.pixels
            .resize_surface(size.width, size.height)
            .expect("failed to resize display surface");
    }

    pub fn width(&self) -> u32 {
        self.framebuffer.width
    }

    pub fn height(&self) -> u32 {
        self.framebuffer.height
    }

    pub fn get_pix(&self, x: u32, y: u32) -> bool {
        self.framebuffer.get(x, y)
    }

    pub fn set_pix(&mut self, x: u32, y: u32, color: bool) {
        self.framebuffer.set(x, y, color);
    }

    pub fn scroll_down(&mut self, rows: u32) {
        self.framebuffer.scroll_down(rows);
    }

    pub fn scroll_right(&mut self, columns: u32) {
        self.framebuffer.scroll_right(columns);
    }

    pub fn scroll_left(&mut self, columns: u32) {
        self.framebuffer.scroll_left(columns);
    }
}

fn write_pixel(frame: &mut [u8], x: u32, y: u32, color: [u8; 4]) {
    let index = ((y * DISPLAY_AREA_WIDTH + x) * 4) as usize;
    frame[index..index + 4].copy_from_slice(&color);
}

fn draw_key_legend(frame: &mut [u8]) {
    for (line, text) in KEY_LEGEND.iter().enumerate() {
        let text_width = text.chars().count() as u32 * 4 - 1;
        let x = (DISPLAY_AREA_WIDTH - text_width) / 2;
        let y = DISPLAY_AREA_HEIGHT + 2 + line as u32 * 7;
        draw_text(frame, x, y, text);
    }
}

fn draw_text(frame: &mut [u8], start_x: u32, y: u32, text: &str) {
    for (character_index, character) in text.chars().enumerate() {
        let x = start_x + character_index as u32 * 4;
        for (row, bits) in glyph(character).iter().enumerate() {
            for column in 0..3 {
                if bits & (1 << (2 - column)) != 0 {
                    write_pixel(frame, x + column, y + row as u32, [96, 210, 210, 255]);
                }
            }
        }
    }
}

fn glyph(character: char) -> [u8; 5] {
    match character {
        '0' => [0b111, 0b101, 0b101, 0b101, 0b111],
        '1' => [0b010, 0b110, 0b010, 0b010, 0b111],
        '2' => [0b111, 0b001, 0b111, 0b100, 0b111],
        '3' => [0b111, 0b001, 0b111, 0b001, 0b111],
        '4' => [0b101, 0b101, 0b111, 0b001, 0b001],
        '5' => [0b111, 0b100, 0b111, 0b001, 0b111],
        '6' => [0b111, 0b100, 0b111, 0b101, 0b111],
        '7' => [0b111, 0b001, 0b010, 0b010, 0b010],
        '8' => [0b111, 0b101, 0b111, 0b101, 0b111],
        '9' => [0b111, 0b101, 0b111, 0b001, 0b111],
        'A' => [0b010, 0b101, 0b111, 0b101, 0b101],
        'B' => [0b110, 0b101, 0b110, 0b101, 0b110],
        'C' => [0b111, 0b100, 0b100, 0b100, 0b111],
        'D' => [0b110, 0b101, 0b101, 0b101, 0b110],
        'E' => [0b111, 0b100, 0b110, 0b100, 0b111],
        'F' => [0b111, 0b100, 0b110, 0b100, 0b100],
        'Q' => [0b111, 0b101, 0b101, 0b111, 0b001],
        'R' => [0b110, 0b101, 0b110, 0b101, 0b101],
        'S' => [0b111, 0b100, 0b111, 0b001, 0b111],
        'V' => [0b101, 0b101, 0b101, 0b101, 0b010],
        'W' => [0b101, 0b101, 0b101, 0b111, 0b101],
        'X' => [0b101, 0b101, 0b010, 0b101, 0b101],
        'Z' => [0b111, 0b001, 0b010, 0b100, 0b111],
        ':' => [0b000, 0b010, 0b000, 0b010, 0b000],
        _ => [0b000; 5],
    }
}

#[cfg(test)]
mod tests {
    use super::{
        DISPLAY_AREA_HEIGHT, DISPLAY_AREA_WIDTH, Framebuffer, PRESENTATION_HEIGHT, draw_key_legend,
    };

    #[test]
    fn scrolling_moves_pixels_and_clears_the_exposed_area() {
        let mut framebuffer = Framebuffer::new(8, 4);
        framebuffer.set(0, 0, true);
        framebuffer.set(3, 1, true);

        framebuffer.scroll_right(2);
        framebuffer.scroll_down(1);

        assert!(framebuffer.get(2, 1));
        assert!(framebuffer.get(5, 2));
        assert!(!framebuffer.get(0, 0));
    }

    #[test]
    fn key_legend_is_drawn_below_the_emulated_display() {
        let mut frame = vec![0; (DISPLAY_AREA_WIDTH * PRESENTATION_HEIGHT * 4) as usize];
        draw_key_legend(&mut frame);

        let display_bytes = (DISPLAY_AREA_WIDTH * DISPLAY_AREA_HEIGHT * 4) as usize;
        assert!(frame[..display_bytes].iter().all(|byte| *byte == 0));
        assert!(frame[display_bytes..].iter().any(|byte| *byte != 0));
    }
}
