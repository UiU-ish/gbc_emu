use crate::cartridge::Cartridge;

pub struct Bus {
    wram: [[u8; 0x1000]; 8],
    wram_bank: usize,
    hram: [u8; 0x7F],
    cart: Cartridge,
}

impl Bus {
    pub fn new(cart: Cartridge) -> Bus {
        Bus {
            cart,
            wram: [[0; 0x1000]; 8],
            wram_bank: 1,
            hram: [0; 0x7F],
        }
    }

    // addr can be as big as 0xFFFF and we have i.e arrays like
    // hram of only 0x7F positions, so we must add a offset (addr - offset)

    pub fn read(&self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.cart.rom[addr as usize],
            0xC000..=0xCFFF => self.wram[0][(addr - 0xC000) as usize],
            0xD000..=0xDFFF => self.wram[self.wram_bank][(addr - 0xD000) as usize],
            0xFF80..=0xFFFE => self.hram[(addr - 0xFF80) as usize],
            _ => 0xFF,
        }
    }

    // ROM can't be written to, so 0x0000 to 0x7FFF is read-only

    pub fn write(&mut self, addr: u16, value: u8) {
        match addr {
            0xC000..=0xCFFF => self.wram[0][(addr - 0xC000) as usize] = value,
            0xD000..=0xDFFF => self.wram[self.wram_bank][(addr - 0xD000) as usize] = value,
            0xFF80..=0xFFFE => self.hram[(addr - 0xFF80) as usize] = value,
            _ => (),
        }
    }
}
