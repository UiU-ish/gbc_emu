mod bus;
mod cartridge;

use cartridge::Cartridge;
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
}
