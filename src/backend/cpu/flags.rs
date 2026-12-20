#[enumflags2::bitflags]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum CpuFlag {
    Zero = 1 << 7,
    Sub = 1 << 6,
    Half = 1 << 5,
    Carry = 1 << 4,
}

pub type CpuFlags = enumflags2::BitFlags<CpuFlag>;
