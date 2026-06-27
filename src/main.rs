// src/main.rs

mod isa;
mod vm;
mod error;
mod disassembler;
mod assembler;

use vm::VM;
use error::VmError;
use assembler::Assembler;
use disassembler::Disassembler;
use clap::{Parser, Subcommand};
use std::path::PathBuf;
use std::fs;
use std::io::{self, Write};
use crate::isa::Op;

#[derive(Parser)]
#[command(name = "minivm", about = "Stack based bytecode VM")]
#[command(version = "0.1.0")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Assemble a .tasm file to .tbc bytecode
    Asm {
        /// Input assembly file (.tasm)
        input: PathBuf,
        
        /// Output bytecode file (.tbc)
        #[arg(short, long)]
        output: PathBuf,
    },
    
    /// Run a bytecode file (.tbc) on the VM
    Run {
        /// Input bytecode file (.tbc)
        input: PathBuf,
        
        /// Enable trace mode (prints IP, instruction, and stack before each step)
        #[arg(long)]
        trace: bool,
        
        /// Step mode: one instruction per Enter keypress
        #[arg(long)]
        step: bool,
    },
    
    /// Disassemble a .tbc file back to .tasm assembly
    Dis {
        /// Input bytecode file (.tbc)
        input: PathBuf,
        
        /// Output assembly file (.tasm). If not provided, prints to stdout
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
}

fn main() -> Result<(), VmError> {
    let cli = Cli::parse();
    
    match cli.command {
        Commands::Asm { input, output } => {
            Assembler::assemble(&input, &output)?;
            println!("✅ Assembled {} -> {}", input.display(), output.display());
            Ok(())
        }
        
        Commands::Run { input, trace, step } => {
            // Load and decode bytecode
            let bytecode_data = fs::read(&input)
                .map_err(|e| VmError::IoError(format!("failed to read {}: {}", input.display(), e)))?;
            
            let code = extract_bytecode(&bytecode_data)?;
            let instructions = decode_instructions(code)?;
            
            // Validate program ends with HALT
            if let Some(last) = instructions.last() {
                if !matches!(last, Op::Halt) {
                    eprintln!("⚠️  Warning: Program does not end with HALT");
                }
            }
            
            // Create VM and load program
            let mut vm = VM::new();
            vm.load(instructions);
            
            // Run with appropriate mode
            if trace {
                run_with_trace(&mut vm)?;
            } else if step {
                run_with_step(&mut vm)?;
            } else {
                vm.run()?;
            }
            
            Ok(())
        }
        
        Commands::Dis { input, output } => {
            Disassembler::disassemble(&input, output.as_deref())?;
            
            if let Some(path) = output {
                println!("✅ Disassembled {} -> {}", input.display(), path.display());
            }
            Ok(())
        }
    }
}

// Helper: Extract bytecode from .tbc file
fn extract_bytecode(data: &[u8]) -> Result<&[u8], VmError> {
    use crate::isa;
    
    if data.len() < 9 {
        return Err(VmError::FileTooShort);
    }
    
    if data[0..4] != isa::MAGIC {
        return Err(VmError::InvalidMagic(format!("{:02X?}", &data[0..4])));
    }
    
    if data[4] != isa::VERSION {
        return Err(VmError::UnsupportedVersion(data[4]));
    }
    
    let code_len = u32::from_le_bytes(data[5..9].try_into().unwrap()) as usize;
    
    if data.len() < 9 + code_len {
        return Err(VmError::TruncatedInstruction(format!(
            "expected {} bytes, got {}",
            code_len,
            data.len() - 9
        )));
    }
    
    Ok(&data[9..9 + code_len])
}

// Helper: Decode bytecode to instructions
fn decode_instructions(code: &[u8]) -> Result<Vec<Op>, VmError> {
    let mut instructions = Vec::new();
    let mut pos = 0;
    
    while pos < code.len() {
        let (op, consumed) = Op::decode(&code[pos..])
            .map_err(|e| VmError::UnknownOpcode(format!("at position {}: {}", pos, e)))?;
        instructions.push(op);
        pos += consumed;
    }
    
    Ok(instructions)
}

// Run with trace mode
fn run_with_trace(vm: &mut VM) -> Result<(), VmError> {
    println!("🔍 Trace mode enabled");
    println!("─────────────────────────────────────");
    
    while !vm.is_finished() {
        vm.display_state();
        
        // Execute one instruction
        vm.step()?;
        
        // Small delay for readability
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    
    // Show final state
    vm.display_state();
    println!("─────────────────────────────────────");
    println!("✅ Program finished");
    
    Ok(())
}

// Run with step mode
fn run_with_step(vm: &mut VM) -> Result<(), VmError> {
    println!("⏸️  Step mode enabled");
    println!("Press Enter for next instruction, 'q' to quit");
    println!("─────────────────────────────────────");
    
    while !vm.is_finished() {
        vm.display_state();
        
        print!("Press Enter... ");
        io::stdout().flush().unwrap();
        
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        
        if input.trim() == "q" {
            println!("⏹️  Stopped by user");
            break;
        }
        
        vm.step()?;
    }
    
    // Show final state if not stopped by user
    if !vm.is_finished() {
        vm.display_state();
    }
    println!("─────────────────────────────────────");
    
    Ok(())
}