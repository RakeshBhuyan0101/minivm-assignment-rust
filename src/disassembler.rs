
use crate::isa::{self, Op};
use std::fs;
use std::path::Path;


pub struct Disassembler;

impl Disassembler {
    pub fn disassemble (input_path : &Path , output_path : Option<&Path>) -> Result < () , String> {
        // 1.read the byte file
        let bytecode = fs::read(input_path)
            .map_err(|e| format!("failed to read file {} : {}" , input_path.display() , e))?;

        // validate header
        Self::validate_header(&bytecode)?;

        // 3. extract the code section
        let code_len = u32:: from_le_bytes(bytecode[5..9].try_into().unwrap()) as usize;
        let code = &bytecode[9..9 + code_len];

        // Disassemble instruction by instruction
        let mut output = String::new();
        let mut pos = 0;

        while pos < code.len() {
            let (op , consumed) = Op::decode(&code[pos..])?;
            output.push_str(&Self::op_to_string(op));
            output.push('\n');
            pos += consumed;
        }

        match  output_path {
            Some(path) => {
                fs::write(path, output)
                    .map_err(|e| format!("failed to write {} : {}" ,  path.display() , e))?;
            },
            None => print!("{}" , output),
        }
        Ok(())
    }

    fn validate_header (bytecode : &[u8] ) -> Result<() , String> {
        if bytecode.len() < 9 {
            return  Err("file to short for header".to_string());
        }

        // check magic number
        if bytecode[0..4] != isa::MAGIC {
            return Err(format!("invalid magic: {:02X?}", &bytecode[0..4]));
        }

        //check version 
        if bytecode[4] != isa::VERSION {
            return  Err(format!("unsupported version {}" , bytecode[4]));
        }

        // check the code length matches file size
        let code_len = u32:: from_le_bytes(bytecode[5..9].try_into().unwrap()) as usize;
        if bytecode.len() > 9+code_len {
            return  Err("truncated bytecode".to_string());
        }

        Ok(())
    }

    fn op_to_string(op: Op) -> String {
        match op {
            Op::Push(n) => format!("PUSH {}", n),
            Op::Pop => "POP".to_string(),
            Op::Dup => "DUP".to_string(),
            Op::Swap => "SWAP".to_string(),
            Op::Add => "ADD".to_string(),
            Op::Sub => "SUB".to_string(),
            Op::Mul => "MUL".to_string(),
            Op::Div => "DIV".to_string(),
            Op::Mod => "MOD".to_string(),
            Op::Neg => "NEG".to_string(),
            Op::Load(slot) => format!("LOAD {}", slot),
            Op::Store(slot) => format!("STORE {}", slot),
            Op::Print => "PRINT".to_string(),
            Op::Halt => "HALT".to_string(),
        }
    }

}