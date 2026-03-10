#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum Mode {
    #[default]
    In = 1,
    Out = 2,
    InOut = 3,
}

impl TryFrom<u8> for Mode {
    type Error = ();

    #[inline]
    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(Mode::In),
            2 => Ok(Mode::Out),
            3 => Ok(Mode::InOut),
            _ => Err(()),
        }
    }
}
