#[derive(Default)]
pub struct CpuRegisters {
    pub af: [u8; 2],
    pub bc: [u8; 2],
    pub de: [u8; 2],
    pub hl: [u8; 2],
    pub pc: u16,
    pub sp: u16,
}

impl CpuRegisters {
    pub fn get_af(&self) -> u16 {
        u16::from_le_bytes(self.af)
    }

    pub fn set_af(&mut self, value: u16) {
        self.af = value.to_le_bytes();
    }

    pub fn get_a(&self) -> u8 {
        self.af[0]
    }

    pub fn get_f(&self) -> u8 {
        self.af[1]
    }

    pub fn set_a(&mut self, value: u8) {
        self.af[0] = value
    }

    pub fn set_f(&mut self, value: u8) {
        self.af[1] = value;
    }

    pub fn get_bc(&self) -> u16 {
        u16::from_le_bytes(self.bc)
    }

    pub fn set_bc(&mut self, value: u16) {
        self.bc = value.to_le_bytes();
    }

    pub fn get_b(&self) -> u8 {
        self.bc[0]
    }

    pub fn get_c(&self) -> u8 {
        self.bc[1]
    }

    pub fn set_b(&mut self, value: u8) {
        self.bc[0] = value
    }

    pub fn set_c(&mut self, value: u8) {
        self.bc[1] = value;
    }

    pub fn get_de(&self) -> u16 {
        u16::from_le_bytes(self.de)
    }

    pub fn set_de(&mut self, value: u16) {
        self.de = value.to_le_bytes();
    }

    pub fn get_d(&self) -> u8 {
        self.de[0]
    }

    pub fn get_e(&self) -> u8 {
        self.de[1]
    }

    pub fn set_d(&mut self, value: u8) {
        self.de[0] = value
    }

    pub fn set_e(&mut self, value: u8) {
        self.de[1] = value;
    }

    pub fn get_hl(&self) -> u16 {
        u16::from_le_bytes(self.hl)
    }

    pub fn set_hl(&mut self, value: u16) {
        self.hl = value.to_le_bytes();
    }

    pub fn get_h(&self) -> u8 {
        self.hl[0]
    }

    pub fn get_l(&self) -> u8 {
        self.hl[1]
    }

    pub fn set_h(&mut self, value: u8) {
        self.hl[0] = value
    }

    pub fn set_l(&mut self, value: u8) {
        self.hl[1] = value;
    }
}

pub struct SchedulerRegisters {
    pub spd: u8,
    pub sys: u8,
    pub wbk: u8,
    pub ie: u8,
    pub ifl: u8,
}
