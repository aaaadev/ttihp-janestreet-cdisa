#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Reg(u8);

impl Reg {
    pub const ZERO: Self = Self(0);

    pub fn new(index: u8) -> Option<Self> {
        (index < 16).then_some(Self(index))
    }

    pub fn index(self) -> u8 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kiru1Inst {
    Add(Reg, Reg, Reg),
    Addi(Reg, Reg, i16),
    Sub(Reg, Reg, Reg),

    And(Reg, Reg, Reg),
    Or(Reg, Reg, Reg),
    Xor(Reg, Reg, Reg),

    Andi(Reg, Reg, i16),
    Ori(Reg, Reg, i16),
    Xori(Reg, Reg, i16),

    Sll(Reg, Reg, Reg),
    Srl(Reg, Reg, Reg),
    Slli(Reg, Reg, u8),
    Srli(Reg, Reg, u8),

    Slt(Reg, Reg, Reg),
    Sltu(Reg, Reg, Reg),
}