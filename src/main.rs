mod cpu;
mod display;
mod memory;

use cpu::{Cpu, StepResult};
use display::Display;
use std::env;
use std::fs;
use std::time::{Duration, Instant};
use winit::application::ApplicationHandler;
use winit::event::{ElementState, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::WindowId;

struct Emulator {
    cpu: Cpu,
    display: Option<Display>,
    pressed_keys: u16,
    last_cpu_cycle: Instant,
    last_timer_tick: Instant,
}

impl ApplicationHandler for Emulator {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.display.is_none() {
            self.display = Some(Display::new(event_loop, 64, 32));
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                if let Some(display) = self.display.as_mut() {
                    display.resize_surface(size);
                }
            }
            WindowEvent::RedrawRequested => {
                if let Some(display) = self.display.as_mut() {
                    display.render().expect("failed to render display");
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if let PhysicalKey::Code(key_code) = event.physical_key
                    && let Some(chip8_key) = chip8_key(key_code)
                {
                    let mask = 1u16 << chip8_key;
                    match event.state {
                        ElementState::Pressed => self.pressed_keys |= mask,
                        ElementState::Released => self.pressed_keys &= !mask,
                    }
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        let now = Instant::now();

        if now.duration_since(self.last_timer_tick) >= Duration::from_millis(16) {
            self.cpu.tick_timers();
            self.last_timer_tick = now;
        }

        if now.duration_since(self.last_cpu_cycle) >= Duration::from_micros(1_400) {
            if let Some(display) = self.display.as_mut() {
                if matches!(self.cpu.step(display, self.pressed_keys), StepResult::Exit) {
                    event_loop.exit();
                    return;
                }
                display.request_redraw();
            }
            self.last_cpu_cycle = now;
        }

        event_loop.set_control_flow(ControlFlow::WaitUntil(now + Duration::from_micros(500)));
    }
}

fn chip8_key(key_code: KeyCode) -> Option<u8> {
    match key_code {
        KeyCode::Digit1 => Some(0x1),
        KeyCode::Digit2 => Some(0x2),
        KeyCode::Digit3 => Some(0x3),
        KeyCode::Digit4 => Some(0xC),
        KeyCode::KeyQ => Some(0x4),
        KeyCode::KeyW => Some(0x5),
        KeyCode::KeyE => Some(0x6),
        KeyCode::KeyR => Some(0xD),
        KeyCode::KeyA => Some(0x7),
        KeyCode::KeyS => Some(0x8),
        KeyCode::KeyD => Some(0x9),
        KeyCode::KeyF => Some(0xE),
        KeyCode::KeyZ => Some(0xA),
        KeyCode::KeyX => Some(0x0),
        KeyCode::KeyC => Some(0xB),
        KeyCode::KeyV => Some(0xF),
        _ => None,
    }
}

fn main() {
    let rom_path = env::args()
        .nth(1)
        .expect("usage: chip8_emulator <rom-path>");
    let rom = fs::read(&rom_path).expect("failed to read ROM");

    let mut cpu = Cpu::new();
    cpu.load_rom(&rom);

    let event_loop = EventLoop::new().expect("failed to create event loop");
    let now = Instant::now();
    let mut emulator = Emulator {
        cpu,
        display: None,
        pressed_keys: 0,
        last_cpu_cycle: now,
        last_timer_tick: now,
    };

    event_loop
        .run_app(&mut emulator)
        .expect("failed to run emulator");
}
