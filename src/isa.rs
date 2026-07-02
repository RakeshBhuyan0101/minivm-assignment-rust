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

#[cfg(test)]
mod tests {
    use super::*;

    /// Helper: encode then decode, verify round-trip
    fn round_trip(op: Op) {
        let bytes = op.encode();
        let (decoded, consumed) = Op::decode(&bytes).unwrap();
        assert_eq!(consumed, bytes.len());
        // Compare via re-encoding since Op doesn't derive PartialEq
        assert_eq!(decoded.encode(), bytes);
    }

    #[test]
    fn test_encode_decode_push() {
        round_trip(Op::Push(42));
        round_trip(Op::Push(-1));
        round_trip(Op::Push(0));
        round_trip(Op::Push(i64::MAX));
        round_trip(Op::Push(i64::MIN));
    }

    #[test]
    fn test_encode_decode_simple_ops() {
        round_trip(Op::Pop);
        round_trip(Op::Dup);
        round_trip(Op::Swap);
        round_trip(Op::Add);
        round_trip(Op::Sub);
        round_trip(Op::Mul);
        round_trip(Op::Div);
        round_trip(Op::Mod);
        round_trip(Op::Neg);
        round_trip(Op::Print);
        round_trip(Op::Halt);
    }

    #[test]
    fn test_encode_decode_load_store() {
        round_trip(Op::Load(0));
        round_trip(Op::Load(255));
        round_trip(Op::Store(0));
        round_trip(Op::Store(127));
    }

    #[test]
    fn test_push_encoding_size() {
        // PUSH = 1 byte opcode + 8 bytes i64 = 9 bytes
        assert_eq!(Op::Push(0).encode().len(), 9);
    }

    #[test]
    fn test_load_store_encoding_size() {
        // LOAD/STORE = 1 byte opcode + 1 byte slot = 2 bytes
        assert_eq!(Op::Load(0).encode().len(), 2);
        assert_eq!(Op::Store(0).encode().len(), 2);
    }

    #[test]
    fn test_simple_op_encoding_size() {
        // Simple ops = 1 byte
        assert_eq!(Op::Add.encode().len(), 1);
        assert_eq!(Op::Halt.encode().len(), 1);
    }

    #[test]
    fn test_decode_empty_bytes() {
        assert!(Op::decode(&[]).is_err());
    }

    #[test]
    fn test_decode_unknown_opcode() {
        assert!(Op::decode(&[0xAA]).is_err());
    }

    #[test]
    fn test_decode_truncated_push() {
        // PUSH opcode without enough bytes for i64
        assert!(Op::decode(&[0x01, 0x00]).is_err());
    }

    #[test]
    fn test_decode_truncated_load() {
        // LOAD opcode without slot byte
        assert!(Op::decode(&[0x40]).is_err());
    }

    #[test]
    fn test_decode_truncated_store() {
        // STORE opcode without slot byte
        assert!(Op::decode(&[0x41]).is_err());
    }

    #[test]
    fn test_opcode_bytes() {
        // Verify exact opcode byte values match the ISA spec
        assert_eq!(Op::Push(0).encode()[0], 0x01);
        assert_eq!(Op::Pop.encode()[0], 0x02);
        assert_eq!(Op::Dup.encode()[0], 0x03);
        assert_eq!(Op::Swap.encode()[0], 0x04);
        assert_eq!(Op::Add.encode()[0], 0x10);
        assert_eq!(Op::Sub.encode()[0], 0x11);
        assert_eq!(Op::Mul.encode()[0], 0x12);
        assert_eq!(Op::Div.encode()[0], 0x13);
        assert_eq!(Op::Mod.encode()[0], 0x14);
        assert_eq!(Op::Neg.encode()[0], 0x15);
        assert_eq!(Op::Load(0).encode()[0], 0x40);
        assert_eq!(Op::Store(0).encode()[0], 0x41);
        assert_eq!(Op::Print.encode()[0], 0x60);
        assert_eq!(Op::Halt.encode()[0], 0xFF);
    }
}
