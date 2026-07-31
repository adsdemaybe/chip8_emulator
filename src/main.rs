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

const CPU_INTERVAL: Duration = Duration::from_micros(1_000);
const TIMER_INTERVAL: Duration = Duration::from_nanos(16_666_667);
const FRAME_INTERVAL: Duration = Duration::from_nanos(16_666_667);
const MAX_CPU_STEPS_PER_UPDATE: usize = 20;

struct Emulator {
    cpu: Cpu,
    display: Option<Display>,
    pressed_keys: u16,
    last_cpu_cycle: Instant,
    last_timer_tick: Instant,
    last_redraw_request: Instant,
    display_dirty: bool,
}

impl ApplicationHandler for Emulator {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.display.is_none() {
            self.display = Some(Display::new(event_loop, 64, 32));
            self.display_dirty = true;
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
                    self.display_dirty = true;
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

        while now.duration_since(self.last_timer_tick) >= TIMER_INTERVAL {
            self.cpu.tick_timers();
            self.last_timer_tick += TIMER_INTERVAL;
        }

        let mut cpu_steps = 0;
        while now.duration_since(self.last_cpu_cycle) >= CPU_INTERVAL
            && cpu_steps < MAX_CPU_STEPS_PER_UPDATE
        {
            if let Some(display) = self.display.as_mut() {
                match self.cpu.step(display, self.pressed_keys) {
                    StepResult::Continue => {}
                    StepResult::DisplayChanged => self.display_dirty = true,
                    StepResult::Exit => {
                        event_loop.exit();
                        return;
                    }
                }
            }
            self.last_cpu_cycle += CPU_INTERVAL;
            cpu_steps += 1;
        }

        if cpu_steps == MAX_CPU_STEPS_PER_UPDATE {
            self.last_cpu_cycle = now;
        }

        if self.display_dirty && now.duration_since(self.last_redraw_request) >= FRAME_INTERVAL {
            if let Some(display) = &self.display {
                display.request_redraw();
            }
            self.last_redraw_request = now;
            self.display_dirty = false;
        }

        let next_cpu = self.last_cpu_cycle + CPU_INTERVAL;
        let next_timer = self.last_timer_tick + TIMER_INTERVAL;
        let next_wakeup = next_cpu.min(next_timer);
        event_loop.set_control_flow(ControlFlow::WaitUntil(next_wakeup));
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
        last_redraw_request: now - FRAME_INTERVAL,
        display_dirty: false,
    };

    event_loop
        .run_app(&mut emulator)
        .expect("failed to run emulator");
}
