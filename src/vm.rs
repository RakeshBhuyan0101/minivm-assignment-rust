// src/vm.rs

use crate::error::VmError;
use crate::isa::Op;

pub struct VM {
    stack: Vec<i64>,
    globals: [i64; 256],
    ip: usize,
    program: Vec<Op>,
}

impl VM {
    pub fn new() -> Self {
        Self {
            stack: Vec::new(),
            globals: [0; 256],
            ip: 0,
            program: Vec::new(),
        }
    }

    // Core operations
    fn pop(&mut self) -> Result<i64, VmError> {
        self.stack
            .pop()
            .ok_or_else(|| VmError::StackUnderflow("Stack underflow".to_string()))
    }

    fn push(&mut self, value: i64) -> Result<(), VmError> {
        if self.stack.len() >= 1024 {
            return Err(VmError::StackOverFlow("Stack overflow".to_string()));
        }
        self.stack.push(value);
        Ok(())
    }

    // Load program and reset state
    pub fn load(&mut self, program: Vec<Op>) {
        self.program = program;
        self.ip = 0;
        self.stack.clear();
        self.globals = [0; 256];
    }

    // ⭐ FIXED: Execute one instruction at current IP
    pub fn step(&mut self) -> Result<bool, VmError> {
        if self.ip >= self.program.len() {
            return Ok(false);
        }

        // Clone the op to avoid borrowing issues
        let op = self.program[self.ip].clone();
        self.ip += 1;  // Increment IP before executing
        
        // Execute the instruction
        self.execute(&op)?;

        Ok(self.ip < self.program.len())
    }

    // Execute all instructions (normal run)
    pub fn run(&mut self) -> Result<(), VmError> {
        while self.ip < self.program.len() {
            let op = self.program[self.ip].clone();
            self.ip += 1;
            self.execute(&op)?;
        }
        Ok(())
    }

    // ⭐ FIXED: Execute a single instruction
    fn execute(&mut self, op: &Op) -> Result<(), VmError> {
        match op {
            Op::Push(i) => self.push(*i)?,
            Op::Pop => {
                self.pop()?;
            }
            Op::Dup => {
                let a = *self
                    .stack
                    .last()
                    .ok_or_else(|| VmError::StackUnderflow("DUP on empty stack".to_string()))?;
                self.push(a)?;
            }
            Op::Swap => {
                let a = self.pop()?;
                let b = self.pop()?;
                self.push(a)?;
                self.push(b)?;
            }
            Op::Add => {
                let a = self.pop()?;
                let b = self.pop()?;
                self.push(a + b)?;
            }
            Op::Sub => {
                let b = self.pop()?;
                let a = self.pop()?;
                self.push(a - b)?;
            }
            Op::Mul => {
                let b = self.pop()?;
                let a = self.pop()?;
                self.push(a * b)?;
            }
            Op::Div => {
                let b = self.pop()?;
                let a = self.pop()?;
                if b == 0 {
                    return Err(VmError::DivisionByZero(
                        "Division by zero".to_string(),
                    ));
                }
                self.push(a / b)?;
            }
            Op::Mod => {
                let b = self.pop()?;
                let a = self.pop()?;
                if b == 0 {
                    return Err(VmError::DivisionByZero(
                        "Modulo by zero".to_string(),
                    ));
                }
                self.push(a % b)?;
            }
            Op::Neg => {
                let a = self.pop()?;
                self.push(-a)?;
            }
            Op::Load(slot) => {
                let value = self.globals[*slot as usize];
                self.push(value)?;
            }
            Op::Store(slot) => {
                let value = self.pop()?;
                self.globals[*slot as usize] = value;
            }
            Op::Print => {
                println!("{}", self.pop()?);
            }
            Op::Halt => {
                self.ip = self.program.len(); // Stop execution
            }
        }
        Ok(())
    }

    // Display current state (for trace/step)
    pub fn display_state(&self) {
        print!("ip=0x{:04X}: ", self.ip);
        
        if self.ip < self.program.len() {
            print!("{:?} ", self.program[self.ip]);
        } else {
            print!("END ");
        }
        
        print!("stack=[");
        for (i, val) in self.stack.iter().enumerate() {
            if i > 0 {
                print!(", ");
            }
            print!("{}", val);
        }
        println!("]");
    }

    // Check if program is finished
    pub fn is_finished(&self) -> bool {
        self.ip >= self.program.len()
    }

    // Get current instruction (for display)
    pub fn current_instruction(&self) -> Option<&Op> {
        if self.ip < self.program.len() {
            Some(&self.program[self.ip])
        } else {
            None
        }
    }

    // Get stack for external display (read-only)
    pub fn stack_snapshot(&self) -> &[i64] {
        &self.stack
    }

    // Reset VM state
    pub fn reset(&mut self) {
        self.ip = 0;
        self.stack.clear();
        self.globals = [0; 256];
    }
}

impl Default for VM {
    fn default() -> Self {
        Self::new()
    }
}