

#[derive(Debug)]
pub enum VmError {
    StackUnderflow(String),
    DivisionByZero(String),
    StackOverFlow(String),
    UnknownOpcode(String),
    IoError(String),
    FileTooShort,
    InvalidMagic(String),
    UnsupportedVersion(u8),
    TruncatedInstruction(String),
}

impl From<String> for VmError {
    fn from(err: String) -> Self {
        VmError::IoError(err)
    }
}

