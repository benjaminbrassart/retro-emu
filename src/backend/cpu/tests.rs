

#[test]
fn execute_ld_r8_r8() {
    let mut cpu = Cpu::default();
    let mut bus = TestBus(vec![]);

    let flags = cpu.get_flags();

    cpu.a = 0xff;
    cpu.b = 0x42;

    let instruction = Instruction::Load8 {
        dst: Reg8::A.into(),
        src: Reg8::B.into(),
    };

    cpu.handle_instruction(&mut bus, instruction);

    assert_eq!(cpu.a, 0x42);
    assert_eq!(cpu.get_flags(), flags);
}
