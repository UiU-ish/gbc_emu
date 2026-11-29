use crate::cartridge::Cartridge;

pub struct Bus {
    wram: [[u8; 0x1000]; 8],
    vram: [[u8; 0x2000]; 2],
    vram_bank: usize,
    wram_bank: usize,
    hram: [u8; 0x7F],
    cart: Cartridge,
    boot_rom: Vec<u8>,
    boot_enabled: bool,
}

impl Bus {
    pub fn new(cart: Cartridge) -> Bus {
        let boot_rom = std::fs::read("roms/cgb_boot.bin").expect("No se puedo leer la boot ROM");
        Bus {
            cart,
            wram: [[0; 0x1000]; 8],
            vram: [[0; 0x2000]; 2],
            wram_bank: 1,
            vram_bank: 0,
            hram: [0; 0x7F],
            boot_rom,
            boot_enabled: true,
        }
    }

    pub fn read(&self, addr: u16) -> u8 {
        //if boot is enable we check first if the emulator is trying to read the boot
        //reserved addreses in the boot process
        if self.boot_enabled {
            match addr {
                0x0000..=0x00FF => return self.boot_rom[addr as usize],
                0x0200..=0x08FF => return self.boot_rom[(addr) as usize],
                _ => {}
            }
        }

        // addr can be as big as 0xFFFF and we have i.e arrays like
        // hram of only 0x7F positions, so we must add a offset (addr - offset)

        match addr {
            0x0000..=0x7FFF => self.cart.rom[addr as usize],
            0x8000..=0x9FFF => self.vram[self.vram_bank][(addr - 0x8000) as usize],
            0xC000..=0xCFFF => self.wram[0][(addr - 0xC000) as usize],
            0xD000..=0xDFFF => self.wram[self.wram_bank][(addr - 0xD000) as usize],

            // echo_ram behavior, nintendo says
            // that using 0xE000-0xFDFF is
            // prohibited so this must be a
            // mirror of C0000-DDFF
            0xE000..=0xFDFF => self.read(addr - 0x2000),
            0xFF80..=0xFFFE => self.hram[(addr - 0xFF80) as usize],
            _ => 0xFF,
        }
    }

    // ROM can't be written to, so 0x0000 to 0x7FFF is read-only

    pub fn write(&mut self, addr: u16, value: u8) {
        if addr == 0xFF50 && value != 0 {
            self.boot_enabled = false;
        }
        match addr {
            0x8000..=0x9FFF => self.vram[self.vram_bank][(addr - 0x8000) as usize] = value,
            0xC000..=0xCFFF => self.wram[0][(addr - 0xC000) as usize] = value,
            0xD000..=0xDFFF => self.wram[self.wram_bank][(addr - 0xD000) as usize] = value,
            // echo_ram behavior
            0xE000..=0xFDFF => self.write(addr - 0x2000, value),
            0xFF80..=0xFFFE => self.hram[(addr - 0xFF80) as usize] = value,
            _ => (),
        }
    }
}
