use crate::display::Display;
use crate::memory::{Memory, large_font_address};

const PROGRAM_START: u16 = 0x200;
const LOW_RESOLUTION: (u32, u32) = (64, 32);
const HIGH_RESOLUTION: (u32, u32) = (128, 64);

pub enum StepResult {
    Continue,
    DisplayChanged,
    Exit,
}

pub struct Cpu {
    registers: [u8; 16],
    memory: Memory,
    index: u16,
    program_counter: u16,
    stack_pointer: u8,
    stack: [u16; 16],
    delay_timer: u8,
    sound_timer: u8,
    rpl_flags: [u8; 8],
    random_state: u32,
}

impl Cpu {
    pub fn new() -> Self {
        Self {
            registers: [0; 16],
            memory: Memory::new(),
            index: 0,
            program_counter: PROGRAM_START,
            stack_pointer: 0,
            stack: [0; 16],
            delay_timer: 0,
            sound_timer: 0,
            rpl_flags: [0; 8],
            random_state: 0x1234_5678,
        }
    }

    pub fn load_rom(&mut self, rom: &[u8]) {
        self.memory.load(PROGRAM_START, rom);
    }

    pub fn tick_timers(&mut self) {
        self.delay_timer = self.delay_timer.saturating_sub(1);
        self.sound_timer = self.sound_timer.saturating_sub(1);
    }

    pub fn step(&mut self, display: &mut Display, pressed_keys: u16) -> StepResult {
        let opcode = self.fetch();
        let nnn = opcode & 0x0fff;
        let n = (opcode & 0x000f) as u32;
        let x = ((opcode >> 8) & 0x000f) as usize;
        let y = ((opcode >> 4) & 0x000f) as usize;
        let kk = (opcode & 0x00ff) as u8;

        match opcode & 0xf000 {
            0x0000 => return self.execute_0x(opcode, n, display),
            0x1000 => self.program_counter = nnn,
            0x2000 => self.call(nnn),
            0x3000 => self.skip_if(self.registers[x] == kk),
            0x4000 => self.skip_if(self.registers[x] != kk),
            0x5000 if (opcode & 0x000f) == 0 => {
                self.skip_if(self.registers[x] == self.registers[y]);
            }
            0x6000 => self.registers[x] = kk,
            0x7000 => self.registers[x] = self.registers[x].wrapping_add(kk),
            0x8000 => self.execute_8xy(opcode, x, y),
            0x9000 if (opcode & 0x000f) == 0 => {
                self.skip_if(self.registers[x] != self.registers[y]);
            }
            0xa000 => self.index = nnn,
            0xb000 => {
                self.program_counter = nnn.wrapping_add(self.registers[0] as u16);
            }
            0xc000 => self.registers[x] = self.random_byte() & kk,
            0xd000 => {
                self.draw(display, x, y, n);
                return StepResult::DisplayChanged;
            }
            0xe000 => match opcode & 0x00ff {
                0x9e => self.skip_if(self.key_is_pressed(pressed_keys, x)),
                0xa1 => self.skip_if(!self.key_is_pressed(pressed_keys, x)),
                _ => {}
            },
            0xf000 => self.execute_fx(opcode, x, pressed_keys),
            _ => {}
        }

        StepResult::Continue
    }

    fn execute_0x(&mut self, opcode: u16, rows: u32, display: &mut Display) -> StepResult {
        match opcode {
            0x00e0 => {
                display.clear();
                StepResult::DisplayChanged
            }
            0x00ee => {
                self.ret();
                StepResult::Continue
            }
            0x00fb => {
                display.scroll_right(4);
                StepResult::DisplayChanged
            }
            0x00fc => {
                display.scroll_left(4);
                StepResult::DisplayChanged
            }
            0x00fd => StepResult::Exit,
            0x00fe => {
                display.set_resolution(LOW_RESOLUTION.0, LOW_RESOLUTION.1);
                StepResult::DisplayChanged
            }
            0x00ff => {
                display.set_resolution(HIGH_RESOLUTION.0, HIGH_RESOLUTION.1);
                StepResult::DisplayChanged
            }
            _ if opcode & 0xfff0 == 0x00c0 => {
                display.scroll_down(rows);
                StepResult::DisplayChanged
            }
            _ => StepResult::Continue,
        }
    }

    fn fetch(&mut self) -> u16 {
        let high = self.memory.read(self.program_counter) as u16;
        let low = self.memory.read(self.program_counter.wrapping_add(1)) as u16;
        self.program_counter = self.program_counter.wrapping_add(2);
        (high << 8) | low
    }

    fn skip_if(&mut self, condition: bool) {
        if condition {
            self.program_counter = self.program_counter.wrapping_add(2);
        }
    }

    fn ret(&mut self) {
        if self.stack_pointer == 0 {
            return;
        }

        self.stack_pointer -= 1;
        self.program_counter = self.stack[self.stack_pointer as usize];
    }

    fn call(&mut self, address: u16) {
        if self.stack_pointer as usize >= self.stack.len() {
            return;
        }

        self.stack[self.stack_pointer as usize] = self.program_counter;
        self.stack_pointer += 1;
        self.program_counter = address;
    }

    fn execute_8xy(&mut self, opcode: u16, x: usize, y: usize) {
        match opcode & 0x000f {
            0x0 => self.registers[x] = self.registers[y],
            0x1 => self.registers[x] |= self.registers[y],
            0x2 => self.registers[x] &= self.registers[y],
            0x3 => self.registers[x] ^= self.registers[y],
            0x4 => {
                let (value, carry) = self.registers[x].overflowing_add(self.registers[y]);
                self.registers[0xf] = carry as u8;
                self.registers[x] = value;
            }
            0x5 => {
                self.registers[0xf] = (self.registers[x] >= self.registers[y]) as u8;
                self.registers[x] = self.registers[x].wrapping_sub(self.registers[y]);
            }
            0x6 => {
                self.registers[0xf] = self.registers[x] & 1;
                self.registers[x] >>= 1;
            }
            0x7 => {
                self.registers[0xf] = (self.registers[y] >= self.registers[x]) as u8;
                self.registers[x] = self.registers[y].wrapping_sub(self.registers[x]);
            }
            0xe => {
                self.registers[0xf] = self.registers[x] >> 7;
                self.registers[x] <<= 1;
            }
            _ => {}
        }
    }

    fn draw(&mut self, display: &mut Display, x: usize, y: usize, rows: u32) {
        self.registers[0xf] = 0;

        if rows == 0 {
            self.draw_wide_sprite(display, x, y);
            return;
        }

        for row in 0..rows {
            let sprite = self.memory.read(self.index.wrapping_add(row as u16));
            self.draw_sprite_row(display, x, y, row, sprite as u16, 8);
        }
    }

    fn draw_wide_sprite(&mut self, display: &mut Display, x: usize, y: usize) {
        for row in 0..16 {
            let address = self.index.wrapping_add(row * 2);
            let sprite = ((self.memory.read(address) as u16) << 8)
                | self.memory.read(address.wrapping_add(1)) as u16;
            self.draw_sprite_row(display, x, y, row as u32, sprite, 16);
        }
    }

    fn draw_sprite_row(
        &mut self,
        display: &mut Display,
        x: usize,
        y: usize,
        row: u32,
        sprite: u16,
        width: u32,
    ) {
        let pixel_y = (self.registers[y] as u32 + row) % display.height();

        for bit in 0..width {
            let mask = 1 << (width - 1 - bit);
            if sprite & mask == 0 {
                continue;
            }

            let pixel_x = (self.registers[x] as u32 + bit) % display.width();
            let old_pixel = display.get_pix(pixel_x, pixel_y);
            display.set_pix(pixel_x, pixel_y, !old_pixel);

            if old_pixel {
                self.registers[0xf] = 1;
            }
        }
    }

    fn execute_fx(&mut self, opcode: u16, x: usize, pressed_keys: u16) {
        match opcode & 0x00ff {
            0x07 => self.registers[x] = self.delay_timer,
            0x0a => {
                if let Some(key) = (0..16).find(|key| pressed_keys & (1 << key) != 0) {
                    self.registers[x] = key as u8;
                } else {
                    self.program_counter = self.program_counter.wrapping_sub(2);
                }
            }
            0x15 => self.delay_timer = self.registers[x],
            0x18 => self.sound_timer = self.registers[x],
            0x1e => self.index = self.index.wrapping_add(self.registers[x] as u16),
            0x29 => self.index = (self.registers[x] & 0x0f) as u16 * 5,
            0x30 => self.index = large_font_address(self.registers[x] & 0x0f),
            0x33 => {
                let value = self.registers[x];
                self.memory.write(self.index, value / 100);
                self.memory
                    .write(self.index.wrapping_add(1), (value / 10) % 10);
                self.memory.write(self.index.wrapping_add(2), value % 10);
            }
            0x55 => {
                for register in 0..=x {
                    self.memory.write(
                        self.index.wrapping_add(register as u16),
                        self.registers[register],
                    );
                }
            }
            0x65 => {
                for register in 0..=x {
                    self.registers[register] =
                        self.memory.read(self.index.wrapping_add(register as u16));
                }
            }
            0x75 if x < self.rpl_flags.len() => {
                self.rpl_flags[..=x].copy_from_slice(&self.registers[..=x]);
            }
            0x85 if x < self.rpl_flags.len() => {
                self.registers[..=x].copy_from_slice(&self.rpl_flags[..=x]);
            }
            _ => {}
        }
    }

    fn key_is_pressed(&self, pressed_keys: u16, register: usize) -> bool {
        pressed_keys & (1 << self.registers[register]) != 0
    }

    fn random_byte(&mut self) -> u8 {
        self.random_state ^= self.random_state << 13;
        self.random_state ^= self.random_state >> 17;
        self.random_state ^= self.random_state << 5;
        self.random_state as u8
    }
}
