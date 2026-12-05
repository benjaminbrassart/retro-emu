pub fn rl(src: u8, carry: bool) -> (u8, bool) {
    let carry_in = if carry { 0b0000_0001 } else { 0b0000_0000 };
    let res = src << 1 | carry_in;
    let carry_out = (src & 0b1000_0000) == 0b1000_0000;

    (res, carry_out)
}

pub fn rr(src: u8, carry: bool) -> (u8, bool) {
    let carry_out = if carry { 0b1000_0000 } else { 0b0000_0000 };

    (carry_out | src >> 1, src & 0b0000_0001 == 0b0000_0001)
}

pub fn rlc(src: u8) -> (u8, bool) {
    (src.rotate_left(1), src & 0b1000_0000 == 0b1000_0000)
}

pub fn rrc(src: u8) -> (u8, bool) {
    (src.rotate_right(1), src & 0b0000_0001 == 0b0000_0001)
}

pub fn sla(src: u8) -> (u8, bool) {
    let carry_out = src & 0b1000_0000 == 0b1000_0000;

    (src << 1, carry_out)
}

pub fn sra(src: u8) -> (u8, bool) {
    let carry_out = src & 0b0000_0001 == 0b0000_0001;

    (src >> 1 | src & 0b1000_0000, carry_out)
}

pub fn srl(src: u8) -> (u8, bool) {
    let carry_out = src & 0b0000_0001 == 0b0000_0001;

    (src >> 1, carry_out)
}

pub fn add(lhs: u8, rhs: u8) -> (u8, bool, bool) {
    let (res, carry) = lhs.overflowing_add(rhs);
    let half_carry = (lhs & 0x0f) + (rhs & 0x0f) > 0x0f;

    (res, half_carry, carry)
}

pub fn adc(lhs: u8, rhs: u8, carry: bool) -> (u8, bool, bool) {
    let (res, carry) = lhs.carrying_add(rhs, carry);
    let (res_half, _) = (lhs & 0x0f).carrying_add(rhs & 0x0f, carry);
    let half_carry = res_half > 0x0f;

    (res, half_carry, carry)
}

pub fn sub(lhs: u8, rhs: u8) -> (u8, bool, bool) {
    let (res, carry) = lhs.overflowing_sub(rhs);
    let half_carry = (lhs & 0x0f) < (rhs & 0x0f);

    (res, half_carry, carry)
}

pub fn sbc(lhs: u8, rhs: u8, carry: bool) -> (u8, bool, bool) {
    let carry = u8::from(carry);
    let res = lhs.wrapping_sub(rhs).wrapping_sub(carry);
    let half_carry = (lhs & 0x0f) < ((rhs & 0x0f) + carry);
    let carry_out = (lhs as u16) < (rhs as u16 + carry as u16);

    (res, half_carry, carry_out)
}

pub fn add16(lhs: u16, rhs: u16) -> (u16, bool, bool) {
    let (res, carry) = lhs.overflowing_add(rhs);
    let half_carry = (lhs & 0x0fff) + (rhs & 0x0fff) > 0x0fff;

    (res, half_carry, carry)
}

pub fn add16_signed(lhs: u16, rhs: i8) -> (u16, bool, bool) {
    let res = lhs.wrapping_add_signed(rhs as i16);
    let half_carry = (lhs & 0x000f) + u16::from((rhs as u8) & 0x0f) > 0x000f;
    let carry = (lhs & 0x00ff) + u16::from(rhs as u8) > 0x00ff;

    (res, half_carry, carry)
}

// TL;DR: DAA fixes BCD in register A after binary add/sub using
// flags C, H and N
//
// Boring explanation:
//
// DAA = Decimal Adjust Accumulator
//
// The DAA instruction performs decimal adjustment on a
// binary coded decimal (BCD) number.
//
// A BCD is a decimal number (base 10) represented in binary
// (base 2). Each decimal digit is represented on 4 bits.
// For example:
//   0b0000_0100 = 0x04 =  4
//
//   0b0100_0000 = 0x40 = 40
//
//   0b1001_0010 = 0x42 = 42
//
//   0b0000_1010 - 0x0a = invalid
//
//   0b0000_1111 - 0x0f = invalid
//
// Decimal adjustment mostly makes sense after adding or
// subtracting to a BCD number. This is because operations
// are still performed on binary numbers.
// For example:
//   0b0000_0110 + 0b0000_0100 = 0b0000_1010
//          0x06 +        0x04 =        0x0a
//             6 +           4 =          10 -> does not match
//
// DAA needs some context, specifically which operation we
// are trying to adjust, and what the resulting flags were.
// Flags usage:
//   zero:  unused
//   sub:   last operation was a subtraction
//   half:  overflow on lower digit (0x0N)
//   carry: overflow on higher digit (0xN0)
//
// BCDs are less space-efficient than regular binary numbers
// (100 vs 256 unique values), but they make converting decimal
// numbers to text simpler by doing bit masking and shifting
// instead of a modulus operation that is not supported by the
// Game Boy CPU and would require a much heavier software
// implementation.
//
// https://blog.ollien.com/posts/gb-daa/
pub fn daa(src: u8, carry: bool, half: bool, sub: bool) -> (u8, bool) {
    let mut res = src;
    let mut carry_out = carry;

    if sub {
        if carry {
            res = res.wrapping_sub(0x60);
        }

        if half {
            res = res.wrapping_sub(0x06);
        }
    } else {
        if carry || res > 0x99 {
            res = res.wrapping_add(0x60);
            carry_out = true;
        }

        if half || (res & 0x0f) > 0x09 {
            res = res.wrapping_add(0x06);
        }
    }

    (res, carry_out)
}

#[cfg(test)]
mod tests {
    struct DaaInput {
        value: u8,
        carry: bool,
        half: bool,
        sub: bool,
    }

    #[track_caller]
    fn assert_daa(input: DaaInput, want_value: u8, want_carry: bool) {
        let (value, carry) = super::daa(input.value, input.carry, input.half, input.sub);

        assert_eq!(value, want_value, "value");
        assert_eq!(carry, want_carry, "carry flag");
    }

    #[test]
    fn daa() {
        // zero
        assert_daa(
            DaaInput {
                value: 0x00,
                carry: false,
                half: false,
                sub: false,
            },
            0x00,
            false,
        );

        // 5 + 5 = 10
        assert_daa(
            DaaInput {
                value: 0x0a,
                carry: false,
                half: false,
                sub: false,
            },
            0x10,
            false,
        );

        // 9 + 9 = 18
        assert_daa(
            DaaInput {
                value: 0x12,
                carry: false,
                half: true,
                sub: false,
            },
            0x18,
            false,
        );

        // 0 - 1 = 99 (wrap-around)
        assert_daa(
            DaaInput {
                value: 0xff,
                carry: true,
                half: true,
                sub: true,
            },
            0x99,
            true,
        );
    }
}
