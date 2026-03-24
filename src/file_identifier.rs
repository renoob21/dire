use std::{fs::File, io::{self, Result, Write}};


use crate::{reader::{ reader_factory}};

pub trait FileIdentifier {
    fn get_signatures(&self) -> &Vec<Vec<u8>>;
    fn identify(&self, sector: &Vec<u8>) -> bool {
        for sign in self.get_signatures() {
            if sector.starts_with(&sign) {
                return true;
            }
        }

        false
    }
}

pub trait RecoverWithTrail {
    fn get_extension(&self) -> &str;
    fn get_trails(&self) -> &Vec<u8>;
    fn recover(&self, disk_path: String, start_sector: u64, bpb_totsec32: u64, save_path: &str) -> Result<u64> {
        let start_trail = self.get_trails()[0];
        let trail_len = self.get_trails().len();
        let mut  end_sector = 0;

        let mut cluster = Vec::new();

        let mut sec = start_sector;
        let last_cluster = bpb_totsec32 - 31;
        while sec < last_cluster {
            if end_sector != 0 {
                break;
            }
            
            let mut sector_append = read_cluster(&disk_path, sec)?;

            cluster.append(&mut sector_append);

            

            for i in 0..cluster.len() {
                let by = cluster[i];
                if by == start_trail {
                    if i + trail_len > cluster.len() {
                        cluster = Vec::from(&cluster[i..cluster.len()]);
                        break;
                    }

                    let chunk = &cluster[i..(i + trail_len)];

                    if chunk == self.get_trails() {
                        end_sector = sec;
                        break;
                    }
                }
            }

            sec += 32;
            
        }

        if end_sector == 0 {
            return Err(
                io::Error::new(io::ErrorKind::Other, "End of file not found")
            );
        }

        let bytes_to_read = (end_sector - start_sector + 1) * 32 * 512;

        let mut file_bytes = reader_factory(bytes_to_read as usize)(&disk_path, start_sector)?;

        // let mut sec_no = start_sector;

        // while sec_no <= end_sector {
        //     let mut sector_capture = read_cluster(&disk_path, sec_no)?;
        //     file_bytes.append(&mut sector_capture);
        //     sec_no += 32;
        // }
        
        let mut file = File::create(save_path)?;

        file.write_all(&file_bytes)?;
        
        Ok(end_sector)
    }
}

pub struct JpgIdentifier {
    extension: String,
    signatures: Vec<Vec<u8>>,
    trails: Vec<u8>,
}

impl FileIdentifier for JpgIdentifier {

    fn get_signatures(&self) -> &Vec<Vec<u8>> {
        &self.signatures
    }
}

impl JpgIdentifier {
    pub fn new() -> Self {
        let signatures = vec![
            vec![0xFF, 0xD8, 0xFF, 0xDB],
            vec![0xFF, 0xD8, 0xFF, 0xE0],
            vec![0xFF, 0xD8, 0xFF, 0xEE],
            vec![0xFF, 0xD8, 0xFF, 0xE1],
        ];

        let trails = vec![0xFF, 0xD9];

        Self { extension: "jpg".to_string(), signatures, trails }
    }


}

impl RecoverWithTrail for JpgIdentifier {
    fn get_extension(&self) -> &str {
        &self.extension
    }

    fn get_trails(&self) -> &Vec<u8> {
        &self.trails
    }
}


// helper functions

fn read_cluster(path: &str, starting_sector: u64) -> Result<Vec<u8>> {
    reader_factory(512 * 32)(path, starting_sector)
}
