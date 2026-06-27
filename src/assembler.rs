use crate::isa::Op;
use std::fs;
use std::io::Write;
use std::path::Path;

pub struct Assembler;

impl Assembler {
    pub fn assemble(source_path: &Path, destination_path: &Path) -> Result<(), String> {
        let source = fs::read_to_string(source_path)
            .map_err(|e| format!("Failled to read {} {}", source_path.display(), e))?;

        let mut bytecode = Vec::new();
        let mut last_op_was_halt = false;

        for (line_num, line) in source.lines().enumerate() {
            let line_num = line_num + 1;
            let line = line.trim();

            // skip empty and comment lines
            if line.is_empty() || line.starts_with(';') {
                continue;
            }

            // remove inline comments
            let line = match line.split_once(';') {
                Some((code, _)) => code.trim(),
                None => line,
            };

            if line.is_empty() {
                continue;
            }

            // Parse instructions
            let parts: Vec<&str> = line.split_whitespace().collect(); // [push , 7]
            let numonics = parts[0].to_uppercase(); // PUSH

            let op = match numonics.as_str() {
                "PUSH" => {
                    if parts.len() != 2 {
                        return Err(format!("Line {} push required an argument", line_num));
                    }
                    let n = parts[1].parse::<i64>().map_err(|_| {
                        format!("line {}: invalid integer '{}'", line_num, parts[1])
                    })?;

                    Op::Push(n)
                }
                "POP" => {
                    if parts.len() != 1 {
                        return Err(format!("line {}: POP takes no arguments", line_num));
                    }
                    Op::Pop
                }
                "DUP" => {
                    if parts.len() != 1 {
                        return Err(format!("line {} Dup take no argument", line_num));
                    }
                    Op::Dup
                }
                "SWAP" => {
                    if parts.len() != 1 {
                        return Err(format!("line {} Swap take no argument", line_num));
                    }
                    Op::Swap
                }
                "ADD" => {
                    if parts.len() != 1 {
                        return Err(format!("line {}: ADD takes no arguments", line_num));
                    }
                    Op::Add
                }
                "SUB" => {
                    if parts.len() != 1 {
                        return Err(format!("line {}: SUB takes no arguments", line_num));
                    }
                    Op::Sub
                }
                "MUL" => {
                    if parts.len() != 1 {
                        return Err(format!("line {}: MUL takes no arguments", line_num));
                    }
                    Op::Mul
                }
                "DIV" => {
                    if parts.len() != 1 {
                        return Err(format!("line {}: DIV takes no arguments", line_num));
                    }
                    Op::Div
                }
                "MOD" => {
                    if parts.len() != 1 {
                        return Err(format!("line {}: MOD takes no arguments", line_num));
                    }
                    Op::Mod
                }
                "NEG" => {
                    if parts.len() != 1 {
                        return Err(format!("line {}: NEG takes no arguments", line_num));
                    }
                    Op::Neg
                }
                "LOAD" => {
                    if parts.len() != 2 {
                        return Err(format!("line {}: LOAD requires slot argument", line_num));
                    }
                    let slot = parts[1]
                        .parse::<u8>()
                        .map_err(|_| format!("line {}: invalid slot '{}'", line_num, parts[1]))?;
                    Op::Load(slot)
                }
                "STORE" => {
                    if parts.len() != 2 {
                        return Err(format!("line {}: STORE requires slot argument", line_num));
                    }
                    let slot = parts[1]
                        .parse::<u8>()
                        .map_err(|_| format!("line {}: invalid slot '{}'", line_num, parts[1]))?;
                    Op::Store(slot)
                }
                "PRINT" => {
                    if parts.len() != 1 {
                        return Err(format!("line {}: PRINT takes no arguments", line_num));
                    }
                    Op::Print
                }
                "HALT" => {
                    if parts.len() != 1 {
                        return Err(format!("line {}: HALT takes no arguments", line_num));
                    }
                    last_op_was_halt = true;
                    Op::Halt
                }
                _ => {
                    return Err(format!(
                        "line {}: unknown mnemonic '{}'",
                        line_num, numonics
                    ));
                }
            };
            bytecode.extend_from_slice(&op.encode());
        }

         if !last_op_was_halt {
            eprintln!("warning: program does not end with HALT");
        }

        // // Write bytecode file with header
        Self::write_bytecode_file(destination_path, &bytecode)?;
        Ok(())
    }

    pub fn write_bytecode_file ( path: &Path, bytecode: &[u8]) -> Result<() , String> {
        // create file if not exists
        let mut file = fs::File::create(path)
            .map_err(|e| format!("Failled to create {} : {} " , path.display() , e))?;

        file.write_all(&crate::isa::MAGIC)
            .map_err(|e| format! ("failed to write magic: {}", e))?;
        
        // WRITE VERSION
        file.write_all(&[crate::isa::VERSION]) 
        .map_err(|e| format!("failed to wrie version : {}",e))?;

        let len = bytecode.len() as u32;
        file.write_all(&len.to_le_bytes()) 
            .map_err(|e|format!("failled to write length {}" , e))?;

        file.write_all(bytecode)
            .map_err(|e| format!("failled to write bytecode {}" , e))?;
        Ok(())
    }
}
