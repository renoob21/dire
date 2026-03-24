use std::{env, io::Result};

use crate::reader::Fat32Disk;

mod file_identifier;
mod reader;
mod utils;

fn main() -> Result<()> {
    // let disk_path = "\\\\.\\E:";

    // let boot_sector = read_sector(disk_path, 0)?;

    // print_boot_info(&boot_sector);
    // print_hex_dump(&boot_sector, 0);
    let args: Vec<String> = env::args().collect();

    let letter = args.get(1).expect("Error! Usage: dire <disk_name>");

    let disk = Fat32Disk::new(letter.chars().next().expect("Invalid disk name!"))?;

    // let jump = 32 * 11;

    println!("Data start: {}", disk.data_start_sector);

    // disk.print_hex(32 * 242)?;
    disk.seek()?;

    Ok(())
}
