use std::fmt;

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

impl fmt::Display for VmError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            VmError::StackUnderflow(msg) => write!(f, "Stack underflow: {}", msg),
            VmError::DivisionByZero(msg) => write!(f, "Division by zero: {}", msg),
            VmError::StackOverFlow(msg) => write!(f, "Stack overflow: {}", msg),
            VmError::UnknownOpcode(msg) => write!(f, "Unknown opcode: {}", msg),
            VmError::IoError(msg) => write!(f, "IO error: {}", msg),
            VmError::FileTooShort => write!(f, "File too short"),
            VmError::InvalidMagic(msg) => write!(f, "Invalid magic: {}", msg),
            VmError::UnsupportedVersion(v) => write!(f, "Unsupported version: {}", v),
            VmError::TruncatedInstruction(msg) => write!(f, "Truncated instruction: {}", msg),
        }
    }
}

impl From<String> for VmError {
    fn from(err: String) -> Self {
        VmError::IoError(err)
    }
}
