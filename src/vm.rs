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
    #[allow(dead_code)]
    pub fn current_instruction(&self) -> Option<&Op> {
        if self.ip < self.program.len() {
            Some(&self.program[self.ip])
        } else {
            None
        }
    }

    // Get stack for external display (read-only)
    #[allow(dead_code)]
    pub fn stack_snapshot(&self) -> &[i64] {
        &self.stack
    }

    // Reset VM state
    #[allow(dead_code)]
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::isa::Op;

    /// Helper: create a VM, load a program, run it, return the stack snapshot.
    fn run_program(ops: Vec<Op>) -> Result<Vec<i64>, VmError> {
        let mut vm = VM::new();
        vm.load(ops);
        vm.run()?;
        Ok(vm.stack_snapshot().to_vec())
    }

    // ──────────────────────────────────────────────
    // Arithmetic tests
    // ──────────────────────────────────────────────

    #[test]
    fn test_push() {
        let stack = run_program(vec![Op::Push(42), Op::Halt]).unwrap();
        assert_eq!(stack, vec![42]);
    }

    #[test]
    fn test_push_negative() {
        let stack = run_program(vec![Op::Push(-100), Op::Halt]).unwrap();
        assert_eq!(stack, vec![-100]);
    }

    #[test]
    fn test_add() {
        let stack = run_program(vec![Op::Push(7), Op::Push(3), Op::Add, Op::Halt]).unwrap();
        assert_eq!(stack, vec![10]);
    }

    #[test]
    fn test_sub() {
        let stack = run_program(vec![Op::Push(9), Op::Push(4), Op::Sub, Op::Halt]).unwrap();
        assert_eq!(stack, vec![5]);
    }

    #[test]
    fn test_mul() {
        let stack = run_program(vec![Op::Push(6), Op::Push(7), Op::Mul, Op::Halt]).unwrap();
        assert_eq!(stack, vec![42]);
    }

    #[test]
    fn test_div() {
        let stack = run_program(vec![Op::Push(50), Op::Push(5), Op::Div, Op::Halt]).unwrap();
        assert_eq!(stack, vec![10]);
    }

    #[test]
    fn test_mod() {
        let stack = run_program(vec![Op::Push(17), Op::Push(5), Op::Mod, Op::Halt]).unwrap();
        assert_eq!(stack, vec![2]);
    }

    #[test]
    fn test_neg() {
        let stack = run_program(vec![Op::Push(42), Op::Neg, Op::Halt]).unwrap();
        assert_eq!(stack, vec![-42]);
    }

    #[test]
    fn test_neg_negative() {
        let stack = run_program(vec![Op::Push(-42), Op::Neg, Op::Halt]).unwrap();
        assert_eq!(stack, vec![42]);
    }

    // ──────────────────────────────────────────────
    // Stack manipulation tests
    // ──────────────────────────────────────────────

    #[test]
    fn test_pop() {
        let stack = run_program(vec![Op::Push(1), Op::Push(2), Op::Pop, Op::Halt]).unwrap();
        assert_eq!(stack, vec![1]);
    }

    #[test]
    fn test_dup() {
        let stack = run_program(vec![Op::Push(5), Op::Dup, Op::Halt]).unwrap();
        assert_eq!(stack, vec![5, 5]);
    }

    #[test]
    fn test_swap() {
        let stack = run_program(vec![Op::Push(1), Op::Push(2), Op::Swap, Op::Halt]).unwrap();
        assert_eq!(stack, vec![2, 1]);
    }

    // ──────────────────────────────────────────────
    // Global slot (LOAD/STORE) tests
    // ──────────────────────────────────────────────

    #[test]
    fn test_store_and_load() {
        let stack = run_program(vec![
            Op::Push(99),
            Op::Store(0),
            Op::Load(0),
            Op::Halt,
        ])
        .unwrap();
        assert_eq!(stack, vec![99]);
    }

    #[test]
    fn test_multiple_slots() {
        let stack = run_program(vec![
            Op::Push(10),
            Op::Store(0),
            Op::Push(20),
            Op::Store(1),
            Op::Load(0),
            Op::Load(1),
            Op::Add,
            Op::Halt,
        ])
        .unwrap();
        assert_eq!(stack, vec![30]);
    }

    // ──────────────────────────────────────────────
    // Acceptance test programs
    // ──────────────────────────────────────────────

    #[test]
    fn test_arith_acceptance() {
        // (7 + 3) * (9 - 4) / 5 = 10
        let stack = run_program(vec![
            Op::Push(7),
            Op::Push(3),
            Op::Add,
            Op::Push(9),
            Op::Push(4),
            Op::Sub,
            Op::Mul,
            Op::Push(5),
            Op::Div,
            Op::Halt,
        ])
        .unwrap();
        assert_eq!(stack, vec![10]);
    }

    #[test]
    fn test_horner_acceptance() {
        // 3x³ + 2x² + 5x + 7 at x=11 = 4297
        let stack = run_program(vec![
            Op::Push(11),
            Op::Store(0),
            Op::Push(3),
            Op::Load(0),
            Op::Mul,
            Op::Push(2),
            Op::Add,
            Op::Load(0),
            Op::Mul,
            Op::Push(5),
            Op::Add,
            Op::Load(0),
            Op::Mul,
            Op::Push(7),
            Op::Add,
            Op::Halt,
        ])
        .unwrap();
        assert_eq!(stack, vec![4297]);
    }

    #[test]
    fn test_celsius_to_fahrenheit() {
        // (100 * 9 / 5) + 32 = 212
        let stack = run_program(vec![
            Op::Push(100),
            Op::Push(9),
            Op::Mul,
            Op::Push(5),
            Op::Div,
            Op::Push(32),
            Op::Add,
            Op::Halt,
        ])
        .unwrap();
        assert_eq!(stack, vec![212]);
    }

    #[test]
    fn test_pythagorean_dup_swap() {
        // a² + b² where a=12, b=35 → 144 + 1225 = 1369
        let stack = run_program(vec![
            Op::Push(12),
            Op::Dup,
            Op::Mul,
            Op::Push(35),
            Op::Dup,
            Op::Mul,
            Op::Add,
            Op::Halt,
        ])
        .unwrap();
        assert_eq!(stack, vec![1369]);
    }

    // ──────────────────────────────────────────────
    // Error / Trap tests
    // ──────────────────────────────────────────────

    #[test]
    fn test_stack_underflow_pop() {
        let result = run_program(vec![Op::Pop, Op::Halt]);
        assert!(matches!(result, Err(VmError::StackUnderflow(_))));
    }

    #[test]
    fn test_stack_underflow_add() {
        let result = run_program(vec![Op::Push(1), Op::Add, Op::Halt]);
        assert!(matches!(result, Err(VmError::StackUnderflow(_))));
    }

    #[test]
    fn test_stack_underflow_dup() {
        let result = run_program(vec![Op::Dup, Op::Halt]);
        assert!(matches!(result, Err(VmError::StackUnderflow(_))));
    }

    #[test]
    fn test_division_by_zero() {
        let result = run_program(vec![Op::Push(5), Op::Push(0), Op::Div, Op::Halt]);
        assert!(matches!(result, Err(VmError::DivisionByZero(_))));
    }

    #[test]
    fn test_modulo_by_zero() {
        let result = run_program(vec![Op::Push(5), Op::Push(0), Op::Mod, Op::Halt]);
        assert!(matches!(result, Err(VmError::DivisionByZero(_))));
    }

    #[test]
    fn test_stack_overflow() {
        // Push 1025 items (exceeds 1024 limit)
        let mut ops: Vec<Op> = (0..1025).map(|i| Op::Push(i)).collect();
        ops.push(Op::Halt);
        let result = run_program(ops);
        assert!(matches!(result, Err(VmError::StackOverFlow(_))));
    }

    // ──────────────────────────────────────────────
    // VM state tests
    // ──────────────────────────────────────────────

    #[test]
    fn test_halt_stops_execution() {
        // Instructions after HALT should not execute
        let stack = run_program(vec![Op::Push(1), Op::Halt, Op::Push(2)]).unwrap();
        assert_eq!(stack, vec![1]);
    }

    #[test]
    fn test_reset() {
        let mut vm = VM::new();
        vm.load(vec![Op::Push(42), Op::Halt]);
        vm.run().unwrap();
        assert_eq!(vm.stack_snapshot(), &[42]);

        vm.reset();
        assert!(vm.stack_snapshot().is_empty());
        assert!(!vm.is_finished()); // ip=0, program still loaded — can be re-run
    }

    #[test]
    fn test_step_mode() {
        let mut vm = VM::new();
        vm.load(vec![Op::Push(1), Op::Push(2), Op::Add, Op::Halt]);

        assert!(!vm.is_finished());
        vm.step().unwrap(); // PUSH 1
        assert_eq!(vm.stack_snapshot(), &[1]);

        vm.step().unwrap(); // PUSH 2
        assert_eq!(vm.stack_snapshot(), &[1, 2]);

        vm.step().unwrap(); // ADD
        assert_eq!(vm.stack_snapshot(), &[3]);

        vm.step().unwrap(); // HALT
        assert!(vm.is_finished());
    }

    #[test]
    fn test_current_instruction() {
        let mut vm = VM::new();
        vm.load(vec![Op::Push(1), Op::Halt]);

        assert!(matches!(vm.current_instruction(), Some(Op::Push(1))));
        vm.step().unwrap();
        assert!(matches!(vm.current_instruction(), Some(Op::Halt)));
    }

    #[test]
    fn test_empty_program() {
        let mut vm = VM::new();
        vm.load(vec![]);
        assert!(vm.is_finished());
        vm.run().unwrap(); // Should not panic
    }
}