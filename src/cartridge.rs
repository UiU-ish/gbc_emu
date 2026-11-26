use std::fs;
use std::path::Path;
use std::str;

pub struct RomHeader {
    pub title: String,
    pub gbc_flag: u8,
    pub cartridge_type: u8,
    pub rom_size: u8,
    pub ram_size: u8,
    pub country_code: u8,
}

impl RomHeader {
    pub fn mode_str(&self) -> &'static str {
        match self.gbc_flag {
            0x80 => "GBC enhanced",
            0xC0 => "GBC only",
            _ => "Non-GBC or standard GB game",
        }
    }

    pub fn cartridge_type_str(&self) -> &'static str {
        match self.cartridge_type {
            0x00 => "Rom only",
            0x01 => "MBC1",
            0x02 => "MBC1+RAM",
            0x03 => "MBC1+RAM+BATTERY",
            0x05 => "MBC2",
            0x06 => "MBC2+BATTERY",
            0x08 => "ROM+RAM",
            0x09 => "ROM+RAM+BATTERY",
            0x0B => "MMM01",
            0x0C => "MMM01+RAM",
            0x0D => "MMM01+RAM+BATTERY",
            0x0F => "MBC3+TIMER+BATTERY",
            0x10 => "MBC3+TIMER+RAM+BATTERY",
            0x11 => "MBC3",
            0x12 => "MBC3+RAM",
            0x13 => "MBC3+RAM+BATTERY",
            0x19 => "MBC5",
            0x1A => "MBC5+RAM",
            0x1B => "MBC5+RAM+BATTERY",
            0x1C => "MBC5+RUMBLE",
            0x1D => "MBC5+RUMBLE+RAM",
            0x1E => "MBC5+RUMBLE+RAM+BATTERY",
            0x20 => "MBC6",
            0x22 => "MBC7+SENSOR+RUMBLE+RAM+BATTERY",
            0xFC => "POCKET CAMERA",
            0xFD => "BANDAI TAMA5",
            0xFE => "HuC3",
            0xFF => "HuC1+RAM+BATTERY",
            _ => "Unknown cartridge type",
        }
    }
    pub fn rom_size_kib(&self) -> usize {
        32 * (1 << self.rom_size)
    }

    pub fn ram_size_str(&self) -> &'static str {
        match self.ram_size {
            0x00 => "0 (No RAM)",
            0x01 => "- (Unused)",
            0x02 => "8 KiB (1 bank)",
            0x03 => "32 KiB (4 banks of 8 KiB each)",
            0x04 => "128 KiB (16 banks of 8 KiB each)",
            0x05 => "64 KiB (8 banks of 8 KiB each)",
            _ => "Unknown ram size",
        }
    }

    pub fn country_str(&self) -> &'static str {
        match self.country_code {
            0x00 => "Japan-only",
            0x01 => "Overseas-only",
            _ => "Unknown code",
        }
    }
}

pub struct Cartridge {
    pub rom: Vec<u8>,
    pub header: RomHeader,
}

impl Cartridge {
    pub fn load<P: AsRef<Path>>(path: P) -> Result<Self, String> {
        let rom = fs::read(path).map_err(|e| format!("Cannot open game ROM: {e}"))?;

        if rom.len() < 0x150 {
            return Err("ROM too small to contain header".to_string());
        }

        let is_cgb = rom[0x143] == 0x80 || rom[0x143] == 0xC0;
        let title_end = if is_cgb { 0x13F } else { 0x144 };

        let title = str::from_utf8(&rom[0x134..title_end])
            .unwrap_or("INVALID")
            .trim_end_matches('\0')
            .to_string();

        let header = RomHeader {
            title,
            gbc_flag: rom[0x143],
            cartridge_type: rom[0x147],
            rom_size: rom[0x148],
            ram_size: rom[0x149],
            country_code: rom[0x14A],
        };

        Ok(Self { rom, header })
    }
}
