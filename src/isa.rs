#[derive(Debug, Clone, Copy)]
pub enum Op {
    Push(i64),
    Pop,
    Dup,
    Swap,

    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Neg,

    Load(u8),
    Store(u8),

    Print,
    Halt,
}

impl Op {
    pub fn encode(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        match self {
            Op::Push(n) => {
                bytes.push(0x01);
                bytes.extend_from_slice(&n.to_le_bytes());
            }
            Op::Pop => bytes.push(0x02),
            Op::Dup => bytes.push(0x03),
            Op::Swap => bytes.push(0x04),
            Op::Add => bytes.push(0x10),
            Op::Sub => bytes.push(0x11),
            Op::Mul => bytes.push(0x12),
            Op::Div => bytes.push(0x13),
            Op::Mod => bytes.push(0x14),
            Op::Neg => bytes.push(0x15),
            Op::Load(slot) => {
                bytes.push(0x40);
                bytes.push(*slot);
            }
            Op::Store(slot) => {
                bytes.push(0x41);
                bytes.push(*slot);
            }
            Op::Print => bytes.push(0x60),
            Op::Halt => bytes.push(0xFF),
        }
        bytes
    }

    pub fn decode (bytes:&[u8]) -> Result<(Self,usize) , String> {
        if bytes.is_empty() {
            return  Err("truncated instruction".to_string());
        }
        match bytes[0] {
            0x01 => {
                if bytes.len() < 9 {
                    return Err("truncated PUSH instruction".to_string());
                }
                let n = i64:: from_le_bytes(bytes[1..9].try_into().unwrap());
                Ok((Op::Push(n) , 9))
            },

            0x02 => Ok((Op::Pop,1)),
            0x03 => Ok((Op::Dup ,1)),
            0x04 => Ok((Op::Swap , 1)),

            0x10 => Ok((Op::Add,1)),
            0x11 => Ok((Op::Sub,1)),
            0x12 => Ok((Op::Mul,1)),
            0x13 => Ok((Op::Div,1)),
            0x14 => Ok((Op::Mod,1)),
            0x15 => Ok((Op::Neg,1)),

            0x40 => {
                if bytes.len() < 2 {
                    return Err("truncated LOAD instruction".to_string());
                }
                Ok((Op::Load(bytes[1]), 2))
            },
            0x41 => {
                if bytes.len() < 2 {
                    return Err("truncated STORE instruction".to_string());
                }
                Ok((Op::Store(bytes[1]), 2))
            },
            0x60 => Ok((Op::Print, 1)),
            0xFF => Ok((Op::Halt, 1)),

            _ => Err("UnknownOpcode arrive".to_string())


        }
    }

}

pub const MAGIC: [u8; 4] = [0x4D, 0x56, 0x4D, 0x00]; // "MVM\0"
pub const VERSION: u8 = 0x01;
