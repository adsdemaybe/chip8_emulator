use pixels::Pixels;
use pixels::SurfaceTexture;
use std::sync::Arc;
use winit::dpi::LogicalSize;
use winit::event_loop::ActiveEventLoop;
use winit::window::Window;

const WHITE: u32 = 255;
const BLACK: u32 = 0;

pub struct Display {
    window: Arc<Window>,
    pixels: Pixels<'static>,
    width: u32,
    height: u32,
}

impl Display {
    pub fn new(event_loop: &ActiveEventLoop, width: u32, height: u32) -> Self {
        let attributes = Window::default_attributes()
            .with_title("CHIP-8 Emulator")
            .with_inner_size(LogicalSize::new(width as f64 * 10.0, height as f64 * 10.0));
        let window = Arc::new(event_loop.create_window(attributes).unwrap());
        let surface_texture = SurfaceTexture::new(width, height, window.clone());
        let pixels = Pixels::new(width, height, surface_texture).unwrap();

        Self {
            window,
            pixels,
            width,
            height,
        }
    }

    pub fn clear(&mut self) {
        let frame = self.pixels.frame_mut();
        for pixel in frame.chunks_exact_mut(4) {
            pixel[0] = BLACK as u8; // red
            pixel[1] = BLACK as u8; // green
            pixel[2] = BLACK as u8; // blue
            pixel[3] = 255; // alpha
        }
    }

    pub fn render(&self) -> Result<(), pixels::Error> {
        self.pixels.render()
    }

    pub fn request_redraw(&self) {
        self.window.request_redraw();
    }

    pub fn get_pix(&self, x: u32, y: u32) -> bool {
        assert!(x < self.width, "x coordinate is outside the display");
        assert!(y < self.height, "y coordinate is outside the display");

        let index = ((y * self.width + x) * 4) as usize;
        self.pixels.frame()[index] != BLACK as u8
    }

    // true: white
    // false: black
    pub fn set_pix(&mut self, x: u32, y: u32, color: bool) {
        assert!(x < self.width, "x coordinate is outside the display");
        assert!(y < self.height, "y coordinate is outside the display");

        let index = ((y * self.width + x) * 4) as usize;
        let value = if color { WHITE as u8 } else { BLACK as u8 };
        let frame = self.pixels.frame_mut();

        frame[index] = value;
        frame[index + 1] = value;
        frame[index + 2] = value;
        frame[index + 3] = 255;
    }
}
