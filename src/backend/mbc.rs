use std::{
    fs,
    io::{self, BufReader},
    path::{self, PathBuf},
};

use super::mmu::Offset;

pub const ROM_BANK_SIZE: usize = 16 * 1024;
pub const RAM_BANK_SIZE: usize = 4 * 1024;

pub(super) type RomBankOffset = Offset<16384>;
pub(super) type RamBankOffset = Offset<8192>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CartridgeZone {
    FixedRom(RomBankOffset),
    SwitchableRom(RomBankOffset),
    Ram(RamBankOffset),
}

#[derive(Debug, thiserror::Error)]
pub enum LoadCartridgeError {
    #[error(transparent)]
    Io(#[from] io::Error),

    #[error("header truncated")]
    TruncatedHeader,

    #[error("rom size mismatch: expected {expected}, got {actual}")]
    RomSizeMismatch { expected: usize, actual: usize },

    #[error("invalid cartridge type: {id:#04x}")]
    InvalidCartridgeType { id: u8 },

    #[error("invalid rom size: {id:#04x}")]
    InvalidRomSize { id: u8 },

    #[error("invalid ram size: {id:#04x}")]
    InvalidRamSize { id: u8 },
}

pub trait CartridgeMapper: Send {
    fn read(&self, zone: CartridgeZone) -> u8;

    fn write(&mut self, zone: CartridgeZone, value: u8);

    fn tick(&mut self);
}

pub struct PlainCartridgeMapper {
    rom: Box<[u8]>,
    ram: Box<[u8]>,
    // pub has_battery: bool,
}

impl PlainCartridgeMapper {
    pub fn new(rom: Box<[u8]>, ram: Box<[u8]>) -> Self {
        Self { rom, ram }
    }
}

impl CartridgeMapper for PlainCartridgeMapper {
    fn read(&self, zone: CartridgeZone) -> u8 {
        match zone {
            CartridgeZone::FixedRom(Offset(offset)) => {
                self.rom.get(usize::from(offset)).copied().unwrap_or(0xff)
            }
            CartridgeZone::SwitchableRom(Offset(offset)) => self
                .rom
                .get(usize::from(offset + RomBankOffset::MAX))
                .copied()
                .unwrap_or(0xff),
            CartridgeZone::Ram(Offset(offset)) => {
                self.ram.get(usize::from(offset)).copied().unwrap_or(0xff)
            }
        }
    }

    fn write(&mut self, zone: CartridgeZone, value: u8) {
        match zone {
            // writing to rom zone does nothing on a "dumb" cartrige mapper since there's no register
            CartridgeZone::FixedRom(Offset(_)) => (),
            // ditto
            CartridgeZone::SwitchableRom(Offset(_)) => (),
            CartridgeZone::Ram(Offset(offset)) => {
                if let Some(b) = self.ram.get_mut(usize::from(offset)) {
                    *b = value;
                }
            }
        }
    }

    fn tick(&mut self) {}
}

pub fn load_cartridge<R>(mut r: R) -> Result<Box<dyn CartridgeMapper>, LoadCartridgeError>
where
    R: io::Read,
{
    const HEADER_SIZE: usize = 336;

    let mut rom = vec![0x00; HEADER_SIZE];

    if let Err(err) = r.read_exact(&mut rom) {
        return if err.kind() == io::ErrorKind::UnexpectedEof {
            Err(LoadCartridgeError::TruncatedHeader)
        } else {
            Err(err.into())
        };
    };

    let rom_banks = match rom[0x148] {
        0x00 => 2,
        0x01 => 4,
        0x02 => 8,
        0x03 => 16,
        0x04 => 32,
        0x05 => 64,
        0x06 => 128,
        0x07 => 256,
        0x08 => 512,
        id => return Err(LoadCartridgeError::InvalidRomSize { id }),
    };

    let ram_banks = match rom[0x149] {
        0x00 => 0,
        0x02 => 1,
        0x03 => 4,
        0x04 => 16,
        0x05 => 8,
        id => return Err(LoadCartridgeError::InvalidRamSize { id }),
    };

    let rom_size = ROM_BANK_SIZE * rom_banks;
    let ram_size = RAM_BANK_SIZE * ram_banks;

    rom.resize(rom_size, 0x00);

    if let Err(err) = r.read_exact(&mut rom[HEADER_SIZE..]) {
        return if err.kind() == io::ErrorKind::UnexpectedEof {
            Err(LoadCartridgeError::RomSizeMismatch {
                expected: rom_size,
                actual: rom.len(),
            })
        } else {
            Err(err.into())
        };
    }

    let rom = rom.into_boxed_slice();
    let ram = vec![0x00; ram_size].into_boxed_slice();

    let mapper: Box<dyn CartridgeMapper> = match rom[0x147] {
        0x00 | 0x08 | 0x09 => Box::new(PlainCartridgeMapper::new(rom, ram)),
        0x01..=0x03 => todo!("cartridge: mbc1"),
        0x05 | 0x06 => todo!("cartridge: mbc2"),
        0x0f..=0x13 => todo!("cartridge: mbc3 (bonus)"),
        0x19..=0x1e => todo!("cartridge: mbc5"),
        id => return Err(LoadCartridgeError::InvalidCartridgeType { id }),
    };

    Ok(mapper)
}

#[derive(Debug, thiserror::Error)]
#[error("{path}: {err}", path = path.display())]
pub struct LoadCartridgePathError {
    path: PathBuf,
    err: LoadCartridgeError,
}

pub fn load_cartridge_path<P>(path: P) -> Result<Box<dyn CartridgeMapper>, LoadCartridgePathError>
where
    P: AsRef<path::Path>,
{
    let path = path.as_ref();

    fs::File::open(path)
        .map_err(LoadCartridgeError::from)
        .and_then(|f| self::load_cartridge(BufReader::new(f)))
        .map_err(|err| LoadCartridgePathError {
            path: path.to_path_buf(),
            err,
        })
}
