use std::{io::{ErrorKind, Result}};
use windows_sys::Win32::{Foundation::{CloseHandle, GetLastError, HANDLE}};

pub fn print_hex_dump(data: &[u8], offset: usize) {
    for (i, byte) in data.iter().enumerate() {
        if i % 16 == 0 {
            if i != 0 {
                print!("  ");
                for j in (i-16)..i {
                    let c = data[j] as char;
                    if c.is_ascii_graphic() || c == ' ' {
                        print!("{}", c);
                    } else {
                        print!(".");
                    }
                }
            }

            println!();
            print!("{:08X} ", offset + i);
        }
        print!("{:02X} ", byte);
    }

    let remaining = data.len() % 16;
    if remaining != 0 {
        for _ in 0..(16 - remaining) {
            print!("   ");
        }
    }

    print!("  ");

    for j in (data.len() - remaining)..data.len() {
        let c = data[j] as char;
        if c.is_ascii_graphic() || c == ' ' {
            print!("{}", c);
        } else {
            print!(".");
        }
    }
    println!();
}

pub fn print_first_16_bytes(data: &[u8], offset: usize) {
    let num_bytes_to_print = data.len().min(16);

    // Print the offset
    print!("{:08X}: ", offset);

    // Print the hexadecimal bytes
    for byte in data.iter().take(num_bytes_to_print) {
        print!("{:02X} ", byte);
    }

    // Add padding if the data is less than 16 bytes
    let padding_needed = 16 - num_bytes_to_print;
    for _ in 0..padding_needed {
        print!("   ");
    }

    // Print the ASCII representation
    print!("  ");
    for &byte in data.iter().take(num_bytes_to_print) {
        let c = byte as char;
        if c.is_ascii_graphic() || c == ' ' {
            print!("{}", c);
        } else {
            print!(".");
        }
    }

    println!();
}

pub fn propagate_error<T>(failed_fun: &str, handle: HANDLE) -> Result<T> {
    let error_code;
    unsafe {
        error_code = GetLastError();

        CloseHandle(handle);
    }

    Err(
        std::io::Error::new(
        ErrorKind::Other,
        format!("{} failed with code:{}", failed_fun, error_code)
    )
)
}
