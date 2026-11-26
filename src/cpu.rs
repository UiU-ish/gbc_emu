use crate::bus::Bus;

const FLAG_Z: u8 = 1 << 7;
const FLAG_N: u8 = 1 << 6;
const FLAG_H: u8 = 1 << 5;
const FLAG_C: u8 = 1 << 4;

#[derive(Default)]
pub struct Registers {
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
    pub fn get_af(&self) -> u16 {
        ((self.a as u16) << 8) | (self.f as u16)
    }
    pub fn get_bc(&self) -> u16 {
        ((self.b as u16) << 8) | (self.c as u16)
    }
    pub fn get_de(&self) -> u16 {
        ((self.d as u16) << 8) | (self.e as u16)
    }
    pub fn get_hl(&self) -> u16 {
        ((self.h as u16) << 8) | (self.l as u16)
    }

    //Setters
    pub fn set_af(&mut self, reg_pair: u16) {
        self.a = (reg_pair >> 8) as u8;
        self.f = (reg_pair & 0xF0) as u8;
    }
    pub fn set_bc(&mut self, reg_pair: u16) {
        self.b = (reg_pair >> 8) as u8;
        self.c = (reg_pair & 0xFF) as u8;
    }
    pub fn set_de(&mut self, reg_pair: u16) {
        self.d = (reg_pair >> 8) as u8;
        self.e = (reg_pair & 0xFF) as u8;
    }
    pub fn set_hl(&mut self, reg_pair: u16) {
        self.h = (reg_pair >> 8) as u8;
        self.l = (reg_pair & 0xFF) as u8;
    }

    pub fn get_flag(&self, flag: u8) -> bool {
        self.f & flag != 0
    }
    pub fn set_flag(&mut self, flag: u8, value: bool) {
        if value {
            self.f |= flag;
        } else {
            self.f &= !flag;
        }
    }
}

pub struct CPU {
    registers: Registers,
    pub pc: u16,
    sp: u16,
}

impl CPU {
    pub fn new() -> CPU {
        CPU {
            registers: Registers::default(),
            pc: 0x0000,
            sp: 0xFFFE,
        }
    }
    pub fn fetch8(&mut self, bus: &Bus) -> u8 {
        let byte = bus.read(self.pc);
        self.pc = self.pc.wrapping_add(1);
        byte
    }

    // CPU ISA implementation
    pub fn step(&mut self, bus: &Bus) {
        let opcode: u8 = self.fetch8(bus);
        match opcode {
            0x00 => {}
            _ => panic!("Opcode no implementado: {:#04X}", opcode),
        }
    }
}
