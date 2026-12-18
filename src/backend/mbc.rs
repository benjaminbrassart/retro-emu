use std::{
    error, fmt, fs,
    io::{self, BufReader},
    path,
};

use crate::error::{WithContext, WithContextExt};

use super::mmu::Offset;

pub const ROM_BANK_SIZE: usize = 16 * 1024;
pub const RAM_BANK_SIZE: usize = 4 * 1024;

pub(super) type RomBankOffset = Offset<16384>;
pub(super) type RamBankOffset = Offset<4096>;

#[derive(Debug)]
pub enum CartridgeZone {
    FixedRomBank(RomBankOffset),
    SwitchableRomBank(RomBankOffset),
    RamBank(RamBankOffset),
}

#[derive(Debug)]
pub enum LoadCartridgeError {
    Io { err: io::Error },

    TruncatedHeader,

    RomSizeMismatch { expected: usize, actual: usize },

    InvalidCartridgeType { id: u8 },

    InvalidRomSize { id: u8 },

    InvalidRamSize { id: u8 },
}

impl fmt::Display for LoadCartridgeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> Result<(), fmt::Error> {
        match self {
            Self::Io { err } => write!(f, "{err}"),
            Self::TruncatedHeader => write!(f, "header truncated"),
            Self::RomSizeMismatch { expected, actual } => write!(
                f,
                "rom size mismatch: expected {expected}, got {actual} bytes"
            ),
            Self::InvalidCartridgeType { id } => write!(f, "invalid cartridge type: {id:02x}"),
            Self::InvalidRomSize { id } => write!(f, "invalid rom size: {id:02x}"),
            Self::InvalidRamSize { id } => write!(f, "invalid ram size: {id:02x}"),
        }
    }
}

impl error::Error for LoadCartridgeError {
    fn source(&self) -> Option<&(dyn error::Error + 'static)> {
        match self {
            Self::Io { err } => Some(err),
            Self::TruncatedHeader => None,
            Self::RomSizeMismatch { .. } => None,
            Self::InvalidCartridgeType { .. } => None,
            Self::InvalidRomSize { .. } => None,
            Self::InvalidRamSize { .. } => None,
        }
    }
}

impl From<io::Error> for LoadCartridgeError {
    fn from(err: io::Error) -> Self {
        Self::Io { err }
    }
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
            CartridgeZone::FixedRomBank(_) => todo!(),
            CartridgeZone::SwitchableRomBank(_) => todo!(),
            CartridgeZone::RamBank(_) => todo!(),
        }
    }

    fn write(&mut self, zone: CartridgeZone, value: u8) {
        match zone {
            CartridgeZone::FixedRomBank(_) => todo!(),
            CartridgeZone::SwitchableRomBank(_) => todo!(),
            CartridgeZone::RamBank(_) => todo!(),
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

pub fn load_cartridge_path<P>(
    path: P,
) -> Result<Box<dyn CartridgeMapper>, WithContext<LoadCartridgeError, String>>
where
    P: AsRef<path::Path>,
{
    let path = path.as_ref();

    fs::File::open(path)
        .map_err(LoadCartridgeError::from)
        .and_then(|f| self::load_cartridge(BufReader::new(f)))
        .with_context(|| format!("{path}", path = path.display()))
}
