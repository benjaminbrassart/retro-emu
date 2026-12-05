#[derive(Debug, PartialEq, Copy, Clone)]
pub struct CpuFlags {
    pub zero: bool,
    pub sub: bool,
    pub half: bool,
    pub carry: bool,
}

impl CpuFlags {
    pub(crate) const Z: u8 = 0b1000_0000;
    pub(crate) const N: u8 = 0b0100_0000;
    pub(crate) const H: u8 = 0b0010_0000;
    pub(crate) const C: u8 = 0b0001_0000;
}

impl From<u8> for CpuFlags {
    fn from(b: u8) -> Self {
        Self {
            zero: b & Self::Z == Self::Z,
            sub: b & Self::N == Self::N,
            half: b & Self::H == Self::H,
            carry: b & Self::C == Self::C,
        }
    }
}

impl From<CpuFlags> for u8 {
    fn from(flags: CpuFlags) -> u8 {
        let zero = if flags.zero { CpuFlags::Z } else { 0 };
        let sub = if flags.sub { CpuFlags::N } else { 0 };
        let half = if flags.half { CpuFlags::H } else { 0 };
        let carry = if flags.carry { CpuFlags::C } else { 0 };

        zero | sub | half | carry
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[track_caller]
    fn assert_equal_flags_bits(bits: u8, flags: CpuFlags) {
        // check that flags-to-bits conversion works
        assert_eq!(bits, Into::<u8>::into(flags));
        // check that bits-to-flags conversion works
        assert_eq!(flags, bits.into());
        // check that invalid bits are ignored
        assert_eq!(flags, (bits | 0b0000_1111).into());
    }

    #[test]
    fn encode_decode_flags() {
        assert_equal_flags_bits(
            0b0000_0000,
            CpuFlags {
                zero: false,
                sub: false,
                half: false,
                carry: false,
            },
        );

        assert_equal_flags_bits(
            0b0001_0000,
            CpuFlags {
                zero: false,
                sub: false,
                half: false,
                carry: true,
            },
        );

        assert_equal_flags_bits(
            0b0010_0000,
            CpuFlags {
                zero: false,
                sub: false,
                half: true,
                carry: false,
            },
        );

        assert_equal_flags_bits(
            0b0011_0000,
            CpuFlags {
                zero: false,
                sub: false,
                half: true,
                carry: true,
            },
        );

        assert_equal_flags_bits(
            0b0100_0000,
            CpuFlags {
                zero: false,
                sub: true,
                half: false,
                carry: false,
            },
        );

        assert_equal_flags_bits(
            0b0101_0000,
            CpuFlags {
                zero: false,
                sub: true,
                half: false,
                carry: true,
            },
        );

        assert_equal_flags_bits(
            0b0111_0000,
            CpuFlags {
                zero: false,
                sub: true,
                half: true,
                carry: true,
            },
        );

        assert_equal_flags_bits(
            0b1000_0000,
            CpuFlags {
                zero: true,
                sub: false,
                half: false,
                carry: false,
            },
        );

        assert_equal_flags_bits(
            0b1001_0000,
            CpuFlags {
                zero: true,
                sub: false,
                half: false,
                carry: true,
            },
        );

        assert_equal_flags_bits(
            0b1010_0000,
            CpuFlags {
                zero: true,
                sub: false,
                half: true,
                carry: false,
            },
        );

        assert_equal_flags_bits(
            0b1011_0000,
            CpuFlags {
                zero: true,
                sub: false,
                half: true,
                carry: true,
            },
        );

        assert_equal_flags_bits(
            0b1100_0000,
            CpuFlags {
                zero: true,
                sub: true,
                half: false,
                carry: false,
            },
        );

        assert_equal_flags_bits(
            0b1101_0000,
            CpuFlags {
                zero: true,
                sub: true,
                half: false,
                carry: true,
            },
        );

        assert_equal_flags_bits(
            0b1110_0000,
            CpuFlags {
                zero: true,
                sub: true,
                half: true,
                carry: false,
            },
        );

        assert_equal_flags_bits(
            0b1111_0000,
            CpuFlags {
                zero: true,
                sub: true,
                half: true,
                carry: true,
            },
        );
    }
}
