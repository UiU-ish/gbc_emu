use crate::bus::Bus;

const FLAG_Z: u8 = 1 << 7;
const FLAG_N: u8 = 1 << 6;
const FLAG_H: u8 = 1 << 5;
const FLAG_C: u8 = 1 << 4;

#[derive(Default)]
struct Registers {
    a: u8,
    b: u8,
    c: u8,
    d: u8,
    e: u8,
    f: u8,
    h: u8,
    l: u8,
}

impl Registers {
    // Getters
    fn get_af(&self) -> u16 {
        ((self.a as u16) << 8) | (self.f as u16)
    }
    fn get_bc(&self) -> u16 {
        ((self.b as u16) << 8) | (self.c as u16)
    }
    fn get_de(&self) -> u16 {
        ((self.d as u16) << 8) | (self.e as u16)
    }
    pub fn get_hl(&self) -> u16 {
        ((self.h as u16) << 8) | (self.l as u16)
    }

    //Setters
    fn set_af(&mut self, reg_pair: u16) {
        self.a = (reg_pair >> 8) as u8;
        self.f = (reg_pair & 0xF0) as u8;
    }
    fn set_bc(&mut self, reg_pair: u16) {
        self.b = (reg_pair >> 8) as u8;
        self.c = (reg_pair & 0xFF) as u8;
    }
    fn set_de(&mut self, reg_pair: u16) {
        self.d = (reg_pair >> 8) as u8;
        self.e = (reg_pair & 0xFF) as u8;
    }
    fn set_hl(&mut self, reg_pair: u16) {
        self.h = (reg_pair >> 8) as u8;
        self.l = (reg_pair & 0xFF) as u8;
    }

    fn get_flag(&self, flag: u8) -> bool {
        self.f & flag != 0
    }
    fn set_flag(&mut self, flag: u8, value: bool) {
        if value {
            self.f |= flag;
        } else {
            self.f &= !flag;
        }
    }
}

pub struct CPU {
    registers: Registers,
    bus: Bus,
    pub pc: u16,
    sp: u16,
}

// ========= Core: new(), fetch(), push16(), pop() ==========
impl CPU {
    pub fn new(bus: Bus) -> CPU {
        CPU {
            registers: Registers::default(),
            bus: bus,
            pc: 0x0000,
            sp: 0xFFFE,
        }
    }
    fn fetch8(&mut self) -> u8 {
        let byte = self.bus.read(self.pc);
        self.pc = self.pc.wrapping_add(1);
        byte
    }
    fn fetch16(&mut self) -> u16 {
        let lo = self.fetch8() as u16;
        let hi = self.fetch8() as u16;
        (hi << 8) | lo
    }
    fn push16(&mut self, value: u16) {
        self.sp = self.sp.wrapping_sub(1);
        self.bus.write(self.sp, (value >> 8) as u8);
        self.sp = self.sp.wrapping_sub(1);
        self.bus.write(self.sp, value as u8);
    }
}

// ========== Misc / control instructions ==========

impl CPU {}

// ========== Jumps / Calls instructions ==========

impl CPU {
    fn call_a16(&mut self) {
        let addr = self.fetch16();
        self.push16(self.pc);
        self.pc = addr;
    }
}

// ========== 8-bit load instructions ==========

impl CPU {
    fn ld_hli_a(&mut self) {
        let addr = self.registers.get_hl();
        self.bus.write(addr, self.registers.a);
        self.registers.set_hl(addr.wrapping_add(1));
    }
}

// ========== 16-bit load instructions ==========

impl CPU {
    fn ld_hl_n16(&mut self) {
        let reg_pair = self.fetch16();
        self.registers.set_hl(reg_pair);
    }
    fn ld_sp_n16(&mut self) {
        self.sp = self.fetch16();
    }
}

// ========== 8-bit Arithmetic / logical instructions ==========

impl CPU {
    fn xor_a_a(&mut self) {
        self.registers.a = 0;
        self.registers.set_flag(FLAG_Z, true);
        self.registers.set_flag(FLAG_N, false);
        self.registers.set_flag(FLAG_H, false);
        self.registers.set_flag(FLAG_C, false);
    }
}

// ========== 16-bit Arithmetic / logical instructions ==========

impl CPU {}

// ========== CB-prefix: bit shift, rotate and bit instructions ==========

impl CPU {}

// ========= step(): Opcode table ==========

impl CPU {
    pub fn step(&mut self) {
        let opcode: u8 = self.fetch8();
        match opcode {
            0x00 => {}
            0x21 => self.ld_hl_n16(),
            0x22 => self.ld_hli_a(),
            0x31 => self.ld_sp_n16(),
            0xAF => self.xor_a_a(),
            0xCB => {
                let cb_opcode: u8 = self.fetch8();
                match cb_opcode {
                    0x6C => {
                        let is_bit_set = ((self.registers.h >> 5) & 1) == 1;
                        self.registers.set_flag(FLAG_Z, !is_bit_set);
                        self.registers.set_flag(FLAG_N, false);
                        self.registers.set_flag(FLAG_H, true);
                    }
                    _ => panic!("Opcode no implementado (cb family): {:#04X}", cb_opcode),
                }
            }
            0xCD => self.call_a16(),
            _ => panic!("Opcode no implementado: {:#04X}", opcode),
        }
        println!("Executed opcode: {:#02X} at PC={:#06X}", opcode, self.pc);
    }
}
