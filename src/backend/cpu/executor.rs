use super::bus::Bus;
use super::*;

impl Cpu {
    pub fn get_flags(&self) -> CpuFlags {
        CpuFlags::from_bits_truncate(self.f)
    }

    pub fn set_flags(&mut self, flags: CpuFlags) {
        self.f = flags.bits()
    }

    pub fn update_flags<F>(&mut self, f: F)
    where
        F: FnOnce(&mut CpuFlags),
    {
        let mut flags = self.get_flags();

        f(&mut flags);

        self.set_flags(flags);
    }

    pub fn check_jump_condition(&self, condition: Option<JumpCondition>) -> bool {
        let flags = self.get_flags();

        match condition {
            None => true,
            Some(JumpCondition::NZ) => !flags.contains(CpuFlag::Zero),
            Some(JumpCondition::Z) => flags.contains(CpuFlag::Zero),
            Some(JumpCondition::NC) => !flags.contains(CpuFlag::Carry),
            Some(JumpCondition::C) => flags.contains(CpuFlag::Carry),
        }
    }

    pub fn jump_relative(&mut self, offset: i8) {
        self.pc = self.pc.wrapping_add_signed(offset.into());
    }

    pub fn jump_absolute(&mut self, address: u16) {
        self.pc = address;
    }

    pub fn push<B>(&mut self, bus: &mut B, value: u16)
    where
        B: Bus,
    {
        let buf = value.to_le_bytes();
        let sp = self.sp.wrapping_sub(1);

        bus.write_byte(sp, buf[0]);

        let sp = sp.wrapping_sub(1);

        bus.write_byte(sp, buf[1]);

        self.sp = sp;
    }

    pub fn pop<B>(&mut self, bus: &B) -> u16
    where
        B: Bus,
    {
        let sp = self.sp;
        let lo = bus.read_byte(sp);

        let sp = sp.wrapping_sub(1);
        let hi = bus.read_byte(sp);

        self.sp = sp.wrapping_sub(1);

        u16::from_le_bytes([lo, hi])
    }

    pub fn call<B>(&mut self, bus: &mut B, address: u16)
    where
        B: Bus,
    {
        self.push(bus, address);
        self.jump_absolute(address);
    }

    pub fn ret<B>(&mut self, bus: &B)
    where
        B: Bus,
    {
        let address = self.pop(bus);

        self.jump_absolute(address);
    }

    pub fn get_reg8(&self, reg: Reg8) -> u8 {
        match reg {
            Reg8::A => self.a,
            Reg8::B => self.b,
            Reg8::C => self.c,
            Reg8::D => self.d,
            Reg8::E => self.e,
            Reg8::H => self.h,
            Reg8::L => self.l,
        }
    }

    pub fn set_reg8(&mut self, reg: Reg8, value: u8) {
        match reg {
            Reg8::A => self.a = value,
            Reg8::B => self.b = value,
            Reg8::C => self.c = value,
            Reg8::D => self.d = value,
            Reg8::E => self.e = value,
            Reg8::H => self.h = value,
            Reg8::L => self.l = value,
        }
    }

    pub fn get_reg16(&self, reg: Reg16) -> u16 {
        match reg {
            Reg16::AF => self.get_af(),
            Reg16::BC => self.get_bc(),
            Reg16::DE => self.get_de(),
            Reg16::HL => self.get_hl(),
            Reg16::SP => self.sp,
        }
    }

    pub fn set_reg16(&mut self, reg: Reg16, value: u16) {
        match reg {
            Reg16::AF => self.set_af(value),
            Reg16::BC => self.set_bc(value),
            Reg16::DE => self.set_de(value),
            Reg16::HL => self.set_hl(value),
            Reg16::SP => self.sp = value,
        }
    }
    fn handle_instruction_inner<B>(&mut self, bus: &mut B, instruction: Instruction)
    where
        B: Bus,
    {
        match instruction {
            Instruction::Nop => (),
            Instruction::Illegal { opcode } => panic!("illegal instruction: {opcode:#04x}"),
            Instruction::EnableInterrupts => {
                self.ime_pending = true;
            }
            Instruction::DisableInterrupts => {
                self.ime = false;
            }
            Instruction::Push { src } => {
                let value = self.fetch_word(bus, src.into());

                self.push(bus, value);
            }
            Instruction::Pop { dst } => {
                let value = self.pop(bus);

                self.store_word(bus, dst.into(), value);
            }
            Instruction::Call { address, condition } => {
                if self.check_jump_condition(condition) {
                    self.call(bus, address);
                }
            }
            Instruction::Ret { condition } => {
                if self.check_jump_condition(condition) {
                    self.ret(bus);
                }
            }
            Instruction::Reti => {
                self.ret(bus);
                self.ime_pending = true;
            }
            Instruction::JumpHL => {
                let address = self.get_hl();

                self.jump_absolute(address);
            }
            Instruction::JumpAbsolute { address, condition } => {
                if self.check_jump_condition(condition) {
                    self.idle(bus);
                    self.jump_absolute(address);
                }
            }
            Instruction::JumpRelative { offset, condition } => {
                if self.check_jump_condition(condition) {
                    self.idle(bus);
                    self.jump_relative(offset);
                }
            }
            Instruction::Inc16 { reg } => {
                let value = self.get_reg16(reg);

                self.set_reg16(reg, value.wrapping_add(1));
            }
            Instruction::Dec16 { reg } => {
                let value = self.get_reg16(reg);

                self.set_reg16(reg, value.wrapping_sub(1));
            }
            Instruction::Add16 { src } => {
                let lhs = self.get_hl();
                let rhs = self.get_reg16(src);
                let (res, half, carry) = arithmetic::add16(lhs, rhs);

                self.store_word(bus, src.into(), res);
                self.update_flags(|flags| {
                    flags.remove(CpuFlag::Sub);
                    flags.set(CpuFlag::Half, half);
                    flags.set(CpuFlag::Carry, carry);
                });
            }
            Instruction::AddSP { offset } => {
                let (res, half, carry) = arithmetic::add16_signed(self.sp, offset);

                self.sp = res;
                self.update_flags(|flags| {
                    flags.remove(CpuFlag::Zero);
                    flags.remove(CpuFlag::Sub);
                    flags.set(CpuFlag::Half, half);
                    flags.set(CpuFlag::Carry, carry);
                });
            }
            Instruction::LoadSPOffset { offset } => {
                let (res, half, carry) = arithmetic::add16_signed(self.sp, offset);

                self.set_hl(res);
                self.update_flags(|flags| {
                    flags.remove(CpuFlag::Zero);
                    flags.remove(CpuFlag::Sub);
                    flags.set(CpuFlag::Half, half);
                    flags.set(CpuFlag::Carry, carry);
                });
            }
            Instruction::Add { src } => {
                let lhs = self.a;
                let rhs = self.fetch_byte(bus, src);
                let (res, half, carry) = arithmetic::add(lhs, rhs);

                self.a = res;
                self.update_flags(|flags| {
                    flags.set(CpuFlag::Zero, res == 0);
                    flags.remove(CpuFlag::Sub);
                    flags.set(CpuFlag::Half, half);
                    flags.set(CpuFlag::Carry, carry);
                });
            }
            Instruction::Adc { src } => {
                let lhs = self.a;
                let rhs = self.fetch_byte(bus, src);
                let carry = self.get_flags().carry;
                let (res, half, carry) = arithmetic::adc(lhs, rhs, carry);

                self.a = res;
                self.update_flags(|flags| {
                    flags.zero = res == 0;
                    flags.sub = false;
                    flags.half = half;
                    flags.carry = carry;
                });
            }
            Instruction::Sub { src } => {
                let lhs = self.a;
                let rhs = self.fetch_byte(bus, src);
                let (res, half, carry) = arithmetic::sub(lhs, rhs);

                self.a = res;
                self.update_flags(|flags| {
                    flags.zero = res == 0;
                    flags.sub = true;
                    flags.half = half;
                    flags.carry = carry;
                });
            }
            Instruction::Sbc { src } => {
                let lhs = self.a;
                let rhs = self.fetch_byte(bus, src);
                let carry = self.get_flags().carry;
                let (res, half, carry) = arithmetic::sbc(lhs, rhs, carry);

                self.a = res;
                self.update_flags(|flags| {
                    flags.zero = res == 0;
                    flags.sub = true;
                    flags.half = half;
                    flags.carry = carry;
                });
            }
            Instruction::And { src } => {
                let lhs = self.a;
                let rhs = self.fetch_byte(bus, src);
                let res = lhs & rhs;

                self.a = res;
                self.update_flags(|flags| {
                    flags.zero = res == 0;
                    flags.sub = false;
                    flags.half = true;
                    flags.carry = false;
                });
            }
            Instruction::Xor { src } => {
                let lhs = self.a;
                let rhs = self.fetch_byte(bus, src);
                let res = lhs ^ rhs;

                self.a = res;
                self.update_flags(|flags| {
                    flags.zero = res == 0;
                    flags.sub = false;
                    flags.half = false;
                    flags.carry = false;
                });
            }
            Instruction::Or { src } => {
                let lhs = self.a;
                let rhs = self.fetch_byte(bus, src);
                let res = lhs | rhs;

                self.a = res;
                self.update_flags(|flags| {
                    flags.zero = res == 0;
                    flags.sub = false;
                    flags.half = false;
                    flags.carry = false;
                });
            }
            Instruction::Cp { src } => {
                let lhs = self.a;
                let rhs = self.fetch_byte(bus, src);
                let (res, half, carry) = arithmetic::sub(lhs, rhs);

                self.update_flags(|flags| {
                    flags.zero = res == 0;
                    flags.sub = true;
                    flags.half = half;
                    flags.carry = carry;
                });
            }
            Instruction::Inc8 { reg } => {
                let value = self.fetch_byte(bus, reg);
                let (res, half, _) = arithmetic::add(value, 1);

                self.store_byte(bus, reg, res);
                self.update_flags(|flags| {
                    flags.zero = res == 0;
                    flags.sub = false;
                    flags.half = half;
                });
            }
            Instruction::Dec8 { reg } => {
                let value = self.fetch_byte(bus, reg);
                let (res, half, _) = arithmetic::sub(value, 1);

                self.store_byte(bus, reg, res);
                self.update_flags(|flags| {
                    flags.zero = res == 0;
                    flags.sub = true;
                    flags.half = half;
                });
            }
            Instruction::Load8 { dst, src } => {
                let value = self.fetch_byte(bus, src);

                self.store_byte(bus, dst, value);
            }
            Instruction::Load16 { dst, src } => {
                let value = self.fetch_word(bus, src);

                self.store_word(bus, dst, value);
            }
            Instruction::Rst { vector } => {
                self.call(bus, Self::high_address(vector));
            }
            Instruction::Cpl => {
                self.a = !self.a;
                self.update_flags(|flags| {
                    flags.sub = true;
                    flags.half = true;
                });
            }
            Instruction::Scf => {
                self.update_flags(|flags| {
                    flags.sub = false;
                    flags.half = false;
                    flags.carry = true;
                });
            }
            Instruction::Ccf => {
                self.update_flags(|flags| {
                    flags.sub = false;
                    flags.half = false;
                    flags.carry = !flags.carry;
                });
            }
            Instruction::Rlca => {
                let (value, carry) = arithmetic::rlc(self.a);

                self.a = value;
                self.update_flags(|flags| {
                    flags.zero = false;
                    flags.sub = false;
                    flags.half = false;
                    flags.carry = carry;
                });
            }
            Instruction::Rlc { src } => {
                let input = self.fetch_byte(bus, src);
                let (value, carry) = arithmetic::rlc(input);

                self.store_byte(bus, src, value);
                self.update_flags(|flags| {
                    flags.zero = value == 0;
                    flags.sub = false;
                    flags.half = false;
                    flags.carry = carry;
                });
            }
            Instruction::Rla => {
                let (value, carry) = arithmetic::rl(self.a, self.get_flags().carry);

                self.a = value;
                self.update_flags(|flags| {
                    flags.zero = false;
                    flags.sub = false;
                    flags.half = false;
                    flags.carry = carry;
                });
            }
            Instruction::Rl { src } => {
                let input = self.fetch_byte(bus, src);
                let (value, carry) = arithmetic::rl(input, self.get_flags().carry);

                self.store_byte(bus, src, value);
                self.update_flags(|flags| {
                    flags.zero = false;
                    flags.sub = false;
                    flags.half = false;
                    flags.carry = carry;
                });
            }
            Instruction::Rrca => {
                let (value, carry) = arithmetic::rrc(self.a);

                self.a = value;
                self.update_flags(|flags| {
                    flags.zero = false;
                    flags.sub = false;
                    flags.half = false;
                    flags.carry = carry;
                });
            }
            Instruction::Rrc { src } => {
                let input = self.fetch_byte(bus, src);
                let (value, carry) = arithmetic::rrc(input);

                self.store_byte(bus, src, value);
                self.update_flags(|flags| {
                    flags.zero = value == 0;
                    flags.sub = false;
                    flags.half = false;
                    flags.carry = carry;
                });
            }
            Instruction::Rra => {
                let (value, carry) = arithmetic::rr(self.a, self.get_flags().carry);

                self.a = value;
                self.update_flags(|flags| {
                    flags.zero = false;
                    flags.sub = false;
                    flags.half = false;
                    flags.carry = carry;
                });
            }
            Instruction::Rr { src } => {
                let input = self.fetch_byte(bus, src);
                let (value, carry) = arithmetic::rr(input, self.get_flags().carry);

                self.store_byte(bus, src, value);
                self.update_flags(|flags| {
                    flags.zero = value == 0;
                    flags.sub = false;
                    flags.half = false;
                    flags.carry = carry;
                });
            }
            Instruction::Sla { src } => {
                let input = self.fetch_byte(bus, src);
                let (value, carry) = arithmetic::sla(input);

                self.store_byte(bus, src, value);
                self.update_flags(|flags| {
                    flags.zero = value == 0;
                    flags.sub = false;
                    flags.half = false;
                    flags.carry = carry;
                });
            }
            Instruction::Sra { src } => {
                let input = self.fetch_byte(bus, src);
                let (value, carry) = arithmetic::sra(input);

                self.store_byte(bus, src, value);
                self.update_flags(|flags| {
                    flags.zero = value == 0;
                    flags.sub = false;
                    flags.half = false;
                    flags.carry = carry;
                });
            }
            Instruction::Srl { src } => {
                let input = self.fetch_byte(bus, src);
                let (value, carry) = arithmetic::srl(input);

                self.store_byte(bus, src, value);
                self.update_flags(|flags| {
                    flags.zero = value == 0;
                    flags.sub = false;
                    flags.half = false;
                    flags.carry = carry;
                });
            }
            Instruction::Swap { src } => {
                let input = self.fetch_byte(bus, src);
                let value = input.rotate_right(4);

                self.store_byte(bus, src, value);
                self.update_flags(|flags| {
                    flags.zero = value == 0;
                    flags.sub = false;
                    flags.half = false;
                    flags.carry = false;
                });
            }
            Instruction::Bit { bit, src } => {
                let input = self.fetch_byte(bus, src);

                self.update_flags(|flags| {
                    flags.zero = input & (1 << bit) == 0;
                    flags.sub = false;
                    flags.half = true;
                })
            }
            Instruction::Res { bit, src } => {
                let input = self.fetch_byte(bus, src);
                let value = input & !(1 << bit);

                self.store_byte(bus, src, value);
            }
            Instruction::Set { bit, src } => {
                let input = self.fetch_byte(bus, src);
                let value = input | (1 << bit);

                self.store_byte(bus, src, value);
            }
            Instruction::Stop => todo!("stop"),
            Instruction::Halt => todo!("halt"),
            Instruction::Daa => {
                let flags = self.get_flags();
                let input = self.a;
                let (value, carry) = arithmetic::daa(input, flags.carry, flags.half, flags.sub);

                self.a = value;
                self.update_flags(|flags| {
                    flags.zero = value == 0;
                    flags.half = false;
                    flags.carry = carry;
                });
            }
        }
    }

    pub fn handle_instruction<B>(&mut self, bus: &mut B, instruction: Instruction)
    where
        B: Bus,
    {
        let ime_pending = self.ime_pending;

        self.handle_instruction_inner(bus, instruction);

        if ime_pending {
            if self.halted {
                todo!("handle interrupt while halted");
            }

            self.ime = true;
            self.ime_pending = false;
        }
    }

    fn high_address(off: u8) -> u16 {
        u16::wrapping_add(0xff00, off.into())
    }

    fn get_memory(&mut self, mem: Address) -> u16 {
        match mem {
            Address::Register(reg) => self.get_reg16(reg),
            Address::HL(mode) => {
                let step = match mode {
                    HLMode::Increment => 1,
                    HLMode::Decrement => -1,
                };

                let hl = self.get_hl();

                self.set_hl(hl.wrapping_sub_signed(step));

                hl
            }
            Address::Immediate(addr) => addr,
            Address::HighImmediate(off) => Self::high_address(off),
            Address::HighC => Self::high_address(self.c),
        }
    }

    fn idle<B>(&mut self, bus: &mut B)
    where
        B: Bus,
    {
        bus.tick_mcycle();
    }

    pub fn fetch_byte<B>(&mut self, bus: &mut B, src: Operand8) -> u8
    where
        B: Bus,
    {
        match src {
            Operand8::Register(reg) => self.get_reg8(reg),
            Operand8::Immediate(b) => b,
            Operand8::Memory(mem) => {
                let b = bus.read_byte(self.get_memory(mem));

                bus.tick_mcycle();

                b
            }
        }
    }

    pub fn store_byte<B>(&mut self, bus: &mut B, dst: Operand8, value: u8)
    where
        B: Bus,
    {
        match dst {
            Operand8::Register(reg) => self.set_reg8(reg, value),
            Operand8::Immediate(_) => unreachable!("writing to immediate value"),
            Operand8::Memory(mem) => {
                let address = self.get_memory(mem);

                bus.write_byte(address, value);
                bus.tick_mcycle();
            }
        }
    }

    pub fn fetch_word<B>(&mut self, bus: &mut B, src: Operand16) -> u16
    where
        B: Bus,
    {
        match src {
            Operand16::Register(reg) => self.get_reg16(reg),
            Operand16::Immediate(w) => w,
            Operand16::Absolute(address) => u16::from_le_bytes([
                self.fetch_byte(bus, Operand8::Memory(address.into())),
                self.fetch_byte(bus, Operand8::Memory(address.wrapping_add(1).into())),
            ]),
        }
    }

    pub fn store_word<B>(&mut self, bus: &mut B, dst: Operand16, value: u16)
    where
        B: Bus,
    {
        match dst {
            Operand16::Register(reg) => self.set_reg16(reg, value),
            Operand16::Immediate(_) => unreachable!("writing to immediate value"),
            Operand16::Absolute(address) => {
                let buf = value.to_le_bytes();

                self.store_byte(bus, Operand8::Memory(address.into()), buf[0]);
                self.store_byte(
                    bus,
                    Operand8::Memory(address.wrapping_add(1).into()),
                    buf[1],
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestBus {
        pub ticks: u8,
    }

    impl Bus for TestBus {
        fn read_byte(&self, address: u16) -> u8 {
            address as u8
        }

        fn write_byte(&mut self, _address: u16, _value: u8) {}

        fn tick_mcycle(&mut self) {
            self.ticks += 1;
        }
    }

    #[track_caller]
    fn test_instruction(instruction: Instruction, f: u8, ticks: u8) {
        let mut cpu = Cpu::default();
        let mut bus = TestBus { ticks: 0 };

        cpu.f = f;
        cpu.handle_instruction(&mut bus, instruction);

        assert_eq!(bus.ticks, ticks);
    }

    #[test]
    fn nop() {
        test_instruction(Instruction::Nop, 0, 0);
    }

    #[test]
    fn jump_relative() {
        test_instruction(
            Instruction::JumpRelative {
                offset: -1,
                condition: None,
            },
            0,
            1,
        );

        test_instruction(
            Instruction::JumpRelative {
                offset: -1,
                condition: None,
            },
            0,
            1,
        );
    }

    #[test]
    fn jump_absolute() {
        // JP HL
        test_instruction(Instruction::JumpHL, 0, 0);

        // JP 0x4242
        test_instruction(
            Instruction::JumpAbsolute {
                address: 0x4242,
                condition: None,
            },
            0,
            1,
        );

        // JP 0x4242, Z
        // Z = 0
        test_instruction(
            Instruction::JumpAbsolute {
                address: 0x4242,
                condition: Some(JumpCondition::Z),
            },
            0,
            0,
        );

        // JP 0x4242, Z
        // Z = 1
        test_instruction(
            Instruction::JumpAbsolute {
                address: 0x4242,
                condition: Some(JumpCondition::Z),
            },
            CpuFlags::Z,
            1,
        );

        // JP 0x4242, NZ
        // Z = 0
        test_instruction(
            Instruction::JumpAbsolute {
                address: 0x4242,
                condition: Some(JumpCondition::NZ),
            },
            0,
            1,
        );

        // JP 0x4242, NZ
        // Z = 1
        test_instruction(
            Instruction::JumpAbsolute {
                address: 0x4242,
                condition: Some(JumpCondition::NZ),
            },
            CpuFlags::Z,
            0,
        );
    }
}
