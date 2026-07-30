use pixels::{Pixels, SurfaceTexture};
use std::sync::Arc;
use winit::dpi::{LogicalSize, PhysicalSize};
use winit::event_loop::ActiveEventLoop;
use winit::window::Window;

const SCALE: f64 = 10.0;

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
                width as f64 * SCALE,
                height as f64 * SCALE,
            ));
        let window = Arc::new(
            event_loop
                .create_window(attributes)
                .expect("failed to create window"),
        );
        let size = window.inner_size();
        let surface_texture = SurfaceTexture::new(size.width, size.height, window.clone());
        let pixels =
            Pixels::new(width, height, surface_texture).expect("failed to create pixel buffer");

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

        self.pixels
            .resize_buffer(width, height)
            .expect("failed to resize pixel buffer");
        let _ = self.window.request_inner_size(LogicalSize::new(
            width as f64 * SCALE,
            height as f64 * SCALE,
        ));
        self.framebuffer.resize(width, height);
    }

    pub fn render(&mut self) -> Result<(), pixels::Error> {
        for (source, target) in self
            .framebuffer
            .pixels
            .iter()
            .zip(self.pixels.frame_mut().chunks_exact_mut(4))
        {
            let value = if *source { 255 } else { 0 };
            target.copy_from_slice(&[value, value, value, 255]);
        }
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

#[cfg(test)]
mod tests {
    use super::Framebuffer;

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
}
