use std::{ffi::OsStr, io::{Result}, os::windows::ffi::OsStrExt, ptr};
use windows_sys::Win32::{Foundation::{CloseHandle, GetLastError, GENERIC_READ, HANDLE, INVALID_HANDLE_VALUE, WIN32_ERROR}, Storage::FileSystem::{CreateFileW, ReadFile, SetFilePointerEx, FILE_BEGIN, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING}};

use crate::{file_identifier::{FileIdentifier, JpgIdentifier, RecoverWithTrail}, utils::{print_first_16_bytes, print_hex_dump, propagate_error}};


pub fn read_sector(path: &str, sector_number: u64) -> Result<Vec<u8>> {
    reader_factory(512)(path, sector_number)
}

pub fn reader_factory(byte_length: usize) -> impl Fn(&str, u64) -> Result<Vec<u8>> {
    move |path, sector_number| {
        let bpb_bytpersec = 512;
        let wide_path: Vec<u16> = OsStr::new(path)
                                .encode_wide()
                                .chain(std::iter::once(0))
                                .collect();

        let handle: HANDLE;
        let mut buffer = vec![0u8; byte_length];

        unsafe {
            handle = CreateFileW(
                wide_path.as_ptr(),
                GENERIC_READ, 
                FILE_SHARE_READ | FILE_SHARE_WRITE, 
                ptr::null_mut(), 
                OPEN_EXISTING, 
                0, 
                ptr::null_mut());
            
            if handle == INVALID_HANDLE_VALUE  {
                let error_code: WIN32_ERROR = GetLastError();
                return Err(
                    
                    std::io::Error::new(
                        std::io::ErrorKind::Other, 
                        format!("CreateFileW error with code: {}", error_code))
                );
            }

            
            let offset_in_bytes = sector_number * bpb_bytpersec as u64;

            let offset_res = SetFilePointerEx(
                handle, 
                offset_in_bytes as i64, 
                ptr::null_mut(), 
                FILE_BEGIN
            );

            if offset_res == 0 {
                return propagate_error("SetFilePointerX", handle);
            }
            
            
            let mut bytes_read  = 0;

            let result = ReadFile(handle, 
                buffer.as_mut_ptr(),
                buffer.len() as u32, 
                &mut bytes_read, 
                ptr::null_mut()
            );

            if result == 0 {
                return propagate_error("ReadFile", handle);
            }

            CloseHandle(handle);

        }

        Ok(buffer)
    }
}

pub fn print_boot_info(boot: &Vec<u8>) {
    let bpb_bytpersec = parse_little_endian(boot, 11, 2);
    println!("BPB_BytsPerSec: {}", bpb_bytpersec);

    let bpb_secperclus = parse_little_endian(boot, 13, 1);
    println!("BPB_SecPerClus: {}", bpb_secperclus);

    let bpb_totsec32 = parse_little_endian(boot, 32, 4);
    println!("BPB_TotSec32: {}", bpb_totsec32);

    let max_size_in_byte = bpb_bytpersec as u64 * bpb_totsec32 as u64;
    
    let vol_size_in_gb = max_size_in_byte as f64 / 1024.0 / 1024.0 / 1024.0;
    println!("Volume size in gb: {:.2}", vol_size_in_gb);

    let data_start_sector = calculate_data_start_sector(boot);
    println!("Data start sector: {}", data_start_sector);
}

pub fn get_bpb_totsec32(boot: &Vec<u8>) -> usize {
    let bpb_totsec32 = parse_little_endian(boot, 32, 4);
    bpb_totsec32 as usize
}

pub fn calculate_data_start_sector(boot: &Vec<u8>) -> usize {
    let fat_start_sector = parse_little_endian(boot, 14, 2);

    // helpers for fat_sectors
    let bpb_fatsz32 = parse_little_endian(boot, 36 , 4);
    let bpb_numfats = parse_little_endian(boot, 16, 1);

    let fat_sectors = bpb_fatsz32 * bpb_numfats;

    let root_dir_start_sector = fat_start_sector + fat_sectors;

    // helpers for root dir sectors
    let bpb_rootentcnt = parse_little_endian(boot, 17, 2);
    let bpb_bytspersec = parse_little_endian(boot, 11, 2);


    let root_dir_sectors = (32 * bpb_rootentcnt + bpb_bytspersec - 1) / bpb_bytspersec;

    (root_dir_start_sector + root_dir_sectors) as usize

}

fn parse_little_endian(arr: &Vec<u8>, starting_byte: usize, byte_length: usize) -> u32 {
    let mut add = byte_length - 1;
    let mut captured = arr[starting_byte + add] as u32;

    while add > 0 {
        add -= 1;
        captured =  captured << 8 | arr[starting_byte + add] as u32;
    }

    captured
}

pub struct Fat32Disk {
    dir: char,
    pub data_start_sector: u64,
    bpb_totsec32: u64,
}

impl Fat32Disk {
    pub fn new(dir: char) -> Result<Self> {
        let path = format!("\\\\.\\{}:", dir);

        let boot_sector = read_sector(&path, 0)?;

        let data_start_sector = calculate_data_start_sector(&boot_sector) as u64;
        let bpb_totsec32 = get_bpb_totsec32(&boot_sector) as u64;

        Ok(
            Fat32Disk { dir, data_start_sector, bpb_totsec32 }
        )
    }

    pub fn print_hex(&self, sector_number: u64) -> Result<()> {
        let path = format!("\\\\.\\{}:", self.dir);
        let boot_sector = read_sector(&path, sector_number)?;

        print_hex_dump(&boot_sector, 0);


        
        Ok(())
    }

    fn create_path(&self) -> String {
        format!("\\\\.\\{}:", self.dir)
    }

    pub fn seek(&self) -> Result<()> {
        let mut sec_num = self.data_start_sector;

        while sec_num < (self.bpb_totsec32 / 32) {
            let sector = read_sector(&self.create_path(), sec_num)?;
            let jpg_identifier = JpgIdentifier::new();

            if jpg_identifier.identify(&sector) {
                print!("Sector num: {} ", sec_num);
                print_first_16_bytes(&sector, 0);
                let path = format!("D:\\recover\\recovered_{}.{}", sec_num, jpg_identifier.get_extension());
                let last_sector = jpg_identifier.recover(self.create_path(), sec_num, self.bpb_totsec32, &path)?;
                println!("Recovered file saved to: {}", path);
                sec_num = last_sector + 32;
                continue;
            }

            sec_num += 32;
        }
        
        Ok(())
    }
}