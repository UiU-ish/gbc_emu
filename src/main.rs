mod bus;
mod cartridge;
mod cpu;

use bus::Bus;
use cartridge::Cartridge;
use cpu::CPU;
use std::env;
use std::process::exit;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage - {} <game_path>.", args[0]);
        exit(1);
    }

    let cart = Cartridge::load(&args[1]).unwrap_or_else(|e| {
        eprintln!("[Error] - {e}");
        exit(1);
    });

    println!("Title: {}", cart.header.title);
    println!("Mode: {}", cart.header.mode_str());
    println!("Cartridge Type: {}", cart.header.cartridge_type_str());
    println!("Rom size: {} KiB", cart.header.rom_size_kib());
    println!("Ram in-cartridge: {}", cart.header.ram_size_str());
    println!("Country code: {}", cart.header.country_str());

    let mut bus = Bus::new(cart);

    // Read-write tests
    println!("0x0134 -> {:#04X}", bus.read(0x0134));
    bus.write(0xC000, 0x42);
    bus.write(0xFF80, 0x99);
    println!("{:#04X}", bus.read(0xC000)); // 0x42
    println!("{:#04X}", bus.read(0xFF80)); // 0x99
    println!("{:#04X}", bus.read(0xD000)); // 0x00

    let mut cpu = CPU::new();
    println!("PC inicial: {:#06X}", cpu.pc);
    for _ in 0..5 {
        cpu.step(&bus);
    }
    println!("PC final: {:#06X}", cpu.pc);
}
