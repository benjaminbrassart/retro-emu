mod registers;

use super::{
    cpu::bus::Bus,
    mbc::{self, CartridgeMapper},
};

use registers::IoRegister;

#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Offset<const MAX: u16>(pub u16);

impl<const MAX: u16> Offset<MAX> {
    pub const MAX: u16 = MAX;

    pub const fn new(value: u16) -> Self {
        assert!(value < MAX);
        Self(value)
    }
}

type WorkRamOffset = Offset<4096>;
type VideoRamOffset = Offset<8192>;
type HighRamOffset = Offset<127>;
type EchoRamOffset = Offset<7680>;
type OamOffset = Offset<160>;
type UnusableOffset = Offset<96>;
type IoOffset = Offset<128>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WorkRamZone {
    Fixed(WorkRamOffset),
    Switchable(WorkRamOffset),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MemoryZone {
    Cartridge(mbc::CartridgeZone),
    VideoRam(VideoRamOffset),
    WorkRam(WorkRamZone),
    EchoRam(EchoRamOffset),
    Oam(OamOffset),
    Unusable(UnusableOffset),
    Io(IoOffset),
    HighRam(HighRamOffset),
    InterruptEnable,
}

impl From<u16> for MemoryZone {
    fn from(value: u16) -> Self {
        match value {
            0x0000..=0x3fff => Self::Cartridge(mbc::CartridgeZone::FixedRom(Offset::new(value))),
            0x4000..=0x7fff => Self::Cartridge(mbc::CartridgeZone::SwitchableRom(Offset::new(
                value - 0x4000,
            ))),
            0x8000..=0x9fff => Self::VideoRam(Offset::new(value - 0x8000)),
            0xa000..=0xbfff => {
                Self::Cartridge(mbc::CartridgeZone::Ram(Offset::new(value - 0xa000)))
            }
            0xc000..=0xcfff => Self::WorkRam(WorkRamZone::Fixed(Offset::new(value - 0xc000))),
            0xd000..=0xdfff => Self::WorkRam(WorkRamZone::Switchable(Offset::new(value - 0xd000))),
            0xe000..=0xfdff => Self::EchoRam(Offset::new(value - 0xe000)),
            0xfe00..=0xfe9f => Self::Oam(Offset::new(value - 0xfe00)),
            0xfea0..=0xfeff => Self::Unusable(Offset::new(value - 0xfea0)),
            0xff00..=0xff7f => Self::Io(Offset::new(value - 0xff00)),
            0xff80..=0xfffe => Self::HighRam(Offset::new(value - 0xff80)),
            0xffff => Self::InterruptEnable,
        }
    }
}

pub struct Mmu {
    cartridge: Box<dyn CartridgeMapper>,
    interrupt_enable: u8, // IE
    interrupt_flag: u8,   // IF
}

impl Mmu {
    pub fn new(cartridge: Box<dyn CartridgeMapper>) -> Self {
        Self {
            cartridge,
            interrupt_enable: 0,
            interrupt_flag: 0,
        }
    }

    fn tick_tcycle(&mut self) {
        self.cartridge.tick();
    }

    fn read_io(&self, address: u8) -> u8 {
        match IoRegister::from(address) {
            IoRegister::Unknown(offset) => panic!("unknown I/O register: {offset:#04x}"),
            IoRegister::If => self.interrupt_flag,
            reg => todo!("unhandled I/O register: {reg}"),
        }
    }

    fn write_io(&mut self, address: u8, value: u8) {
        match IoRegister::from(address) {
            IoRegister::Unknown(offset) => panic!("unknown I/O register: {offset:#04x}"),
            IoRegister::If => self.interrupt_flag = value,
            reg => todo!("unhandled I/O register: {reg}"),
        }
    }

    fn read_zone(&self, zone: MemoryZone) -> u8 {
        match zone {
            MemoryZone::Cartridge(zone) => self.cartridge.read(zone),
            MemoryZone::VideoRam(Offset(offset)) => todo!("read from vram at {offset:#06x}"),
            MemoryZone::WorkRam(zone) => todo!("read from wram at {zone:?}"),
            MemoryZone::EchoRam(Offset(offset)) => {
                todo!("read from echo ram at {offset:#06x}")
            }
            MemoryZone::Oam(Offset(offset)) => todo!("read from oam at {offset:#06x}"),
            MemoryZone::Unusable(Offset(offset)) => {
                todo!("read from unusable memort at {offset:#06x}")
            }
            MemoryZone::Io(Offset(offset)) => self.read_io(offset as _),
            MemoryZone::HighRam(Offset(offset)) => todo!("read from hram at {offset:#06x}"),
            MemoryZone::InterruptEnable => self.interrupt_enable,
        }
    }

    fn write_zone(&mut self, zone: MemoryZone, value: u8) {
        match zone {
            MemoryZone::Cartridge(zone) => self.cartridge.write(zone, value),
            MemoryZone::VideoRam(Offset(offset)) => todo!("write to vram at {offset:#06x}"),
            MemoryZone::WorkRam(zone) => todo!("write to wram at {zone:?}"),
            MemoryZone::EchoRam(Offset(offset)) => todo!("write to echo ram at {offset:#06x}"),
            MemoryZone::Oam(Offset(offset)) => todo!("write to oam at {offset:#06x}"),
            MemoryZone::Unusable(Offset(offset)) => {
                todo!("write to unusable memory at {offset:#06x}")
            }
            MemoryZone::Io(Offset(offset)) => self.write_io(offset as _, value),
            MemoryZone::HighRam(Offset(offset)) => todo!("write to hram at {offset:#06x}"),
            MemoryZone::InterruptEnable => self.interrupt_enable = value,
        }
    }
}

impl Bus for Mmu {
    fn read_byte(&self, address: u16) -> u8 {
        let zone = MemoryZone::from(address);

        self.read_zone(zone)
    }

    fn write_byte(&mut self, address: u16, value: u8) {
        let zone = MemoryZone::from(address);

        self.write_zone(zone, value)
    }

    fn tick_mcycle(&mut self) {
        for _ in 0..4 {
            self.tick_tcycle();
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::backend::{
        mbc::CartridgeZone,
        mmu::{MemoryZone, Offset},
    };

    #[test]
    fn all_addressable() {
        for address in 0..=u16::MAX {
            let _zone = MemoryZone::from(address);
        }
    }

    #[test]
    fn address_zone() {
        assert_eq!(
            MemoryZone::from(0x0000),
            MemoryZone::Cartridge(CartridgeZone::FixedRom(Offset::new(0x0000))),
        );

        assert_eq!(
            MemoryZone::from(0x3fff),
            MemoryZone::Cartridge(CartridgeZone::FixedRom(Offset::new(0x3fff))),
        );

        assert_eq!(
            MemoryZone::from(0x4000),
            MemoryZone::Cartridge(CartridgeZone::SwitchableRom(Offset::new(0x0000))),
        );

        assert_eq!(
            MemoryZone::from(0x7fff),
            MemoryZone::Cartridge(CartridgeZone::SwitchableRom(Offset::new(0x3fff))),
        );
    }
}
