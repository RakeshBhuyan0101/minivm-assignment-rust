# minivm - A Stack-Based Bytecode VM

A complete implementation of a stack-based bytecode virtual machine with assembler and disassembler, written in Rust with zero external crates (except `clap` for CLI).

## Architecture

- **64-bit signed integers** on a 1024-element operand stack
- **256 global slots** for persistent storage (zero-initialized)
- **14 core instructions** covering arithmetic, stack manipulation, memory, and I/O
- **Bytecode format** with magic header, version, and length validation
- **Trace and step modes** for debugging

## Building

```bash
cargo build
```

## Usage

### Assemble

Compile assembly to bytecode:
```bash
./target/debug/minivm asm program.tasm -o program.tbc
```

### Run

Execute bytecode on the VM:
```bash
./target/debug/minivm run program.tbc         # Normal execution
./target/debug/minivm run program.tbc --trace # Trace mode (prints each instruction)
./target/debug/minivm run program.tbc --step  # Step mode (press Enter per instruction)
```

### Disassemble

Convert bytecode back to assembly:
```bash
./target/debug/minivm dis program.tbc              # Print to stdout
./target/debug/minivm dis program.tbc -o output.tasm # Write to file
```

## The ISA (Instruction Set Architecture)

| Byte | Mnemonic | Operand | Effect |
|------|----------|---------|--------|
| 0x01 | `PUSH n` | i64 | Push `n` onto stack |
| 0x02 | `POP` | - | Discard top of stack |
| 0x03 | `DUP` | - | Duplicate top of stack |
| 0x04 | `SWAP` | - | Swap top two stack elements |
| 0x10 | `ADD` | - | Pop b, pop a, push a+b |
| 0x11 | `SUB` | - | Pop b, pop a, push a-b |
| 0x12 | `MUL` | - | Pop b, pop a, push a*b |
| 0x13 | `DIV` | - | Pop b, pop a, push a/b (trap if b=0) |
| 0x14 | `MOD` | - | Pop b, pop a, push a%b (trap if b=0) |
| 0x15 | `NEG` | - | Pop a, push -a |
| 0x40 | `LOAD s` | u8 slot | Push value from global slot `s` |
| 0x41 | `STORE s` | u8 slot | Pop and store into global slot `s` |
| 0x60 | `PRINT` | - | Pop and print with newline |
| 0xFF | `HALT` | - | Stop execution |

## Error Handling

The VM detects and reports 5 trap classes:
1. **Stack Underflow** - operation on empty stack
2. **Stack Overflow** - pushing to a full stack (>1024 items)
3. **Division by Zero** - DIV or MOD with divisor=0
4. **Unknown Opcode** - invalid instruction byte (runtime)
5. **Truncated Instruction** - instruction incomplete at end of code

## Infix-to-Stack Translation Reference

### Test 1: Simple Arithmetic

**Infix:** `(7 + 3) * (9 - 4) / 5`

**Translation Table:**
| Infix | Operation | Stack Effect |
|-------|-----------|------|
| `7` | PUSH 7 | `[7]` |
| `3` | PUSH 3 | `[7, 3]` |
| `+` | ADD | `[10]` |
| `9` | PUSH 9 | `[10, 9]` |
| `4` | PUSH 4 | `[10, 9, 4]` |
| `-` | SUB | `[10, 5]` |
| `*` | MUL | `[50]` |
| `5` | PUSH 5 | `[50, 5]` |
| `/` | DIV | `[10]` |
| print | PRINT | `[]` |

**Assembly:**
```asm
PUSH 7
PUSH 3
ADD
PUSH 9
PUSH 4
SUB
MUL
PUSH 5
DIV
PRINT
HALT
```

**Output:** `10`

---

### Test 2: Horner's Method Polynomial

**Infix:** `3x³ + 2x² + 5x + 7` at `x = 11`

**Horner's Form:** `((3*x + 2)*x + 5)*x + 7 = 4297`

**Translation Table:**
| Step | Operation | Stack Effect |
|------|-----------|------|
| input | PUSH 11 | `[11]` |
| store x | STORE 0 | `[]` (x in slot 0) |
| coefficient | PUSH 3 | `[3]` |
| load x | LOAD 0 | `[3, 11]` |
| multiply | MUL | `[33]` |
| add 2 | PUSH 2, ADD | `[35]` |
| load x | LOAD 0 | `[35, 11]` |
| multiply | MUL | `[385]` |
| add 5 | PUSH 5, ADD | `[390]` |
| load x | LOAD 0 | `[390, 11]` |
| multiply | MUL | `[4290]` |
| add 7 | PUSH 7, ADD | `[4297]` |
| output | PRINT | `[]` |

**Assembly:**
```asm
PUSH 11
STORE 0
PUSH 3
LOAD 0
MUL
PUSH 2
ADD
LOAD 0
MUL
PUSH 5
ADD
LOAD 0
MUL
PUSH 7
ADD
PRINT
HALT
```

**Output:** `4297`

---

### Test 3: Celsius to Fahrenheit

**Infix:** `(C × 9 ÷ 5) + 32` where C=100°

**Formula:** `(100 * 9 / 5) + 32 = 212`

**Translation Table:**
| Step | Operation | Stack Effect |
|------|-----------|------|
| input | PUSH 100 | `[100]` |
| multiply by 9 | PUSH 9, MUL | `[900]` |
| divide by 5 | PUSH 5, DIV | `[180]` |
| add 32 | PUSH 32, ADD | `[212]` |
| output | PRINT | `[]` |

**Assembly:**
```asm
PUSH 100
PUSH 9
MUL
PUSH 5
DIV
PUSH 32
ADD
PRINT
HALT
```

**Output:** `212`

---

### Test 4: DUP/SWAP - Pythagorean

**Infix:** `a² + b²` where a=12, b=35, each input pushed once

**Key:** Requires `DUP` to square each value

**Translation Table:**
| Step | Operation | Stack Effect |
|------|-----------|------|
| input a | PUSH 12 | `[12]` |
| duplicate a | DUP | `[12, 12]` |
| square a | MUL | `[144]` |
| input b | PUSH 35 | `[144, 35]` |
| duplicate b | DUP | `[144, 35, 35]` |
| square b | MUL | `[144, 1225]` |
| sum | ADD | `[1369]` |
| output | PRINT | `[]` |

**Assembly:**
```asm
PUSH 12
DUP
MUL
PUSH 35
DUP
MUL
ADD
PRINT
HALT
```

**Output:** `1369`

---

### Test 5: Digit Extraction

**Goal:** Print digits of 9274 as: 2, 7, 4, 9

**Method:** Use MOD and DIV to extract each position

**Translation Table:**
| Digit | Formula | Stack Operations | Result |
|-------|---------|------------------|--------|
| Hundreds | (9274 % 1000) / 100 | PUSH 9274, PUSH 1000, MOD, PUSH 100, DIV | 2 |
| Tens | (9274 % 100) / 10 | PUSH 9274, PUSH 100, MOD, PUSH 10, DIV | 7 |
| Ones | 9274 % 10 | PUSH 9274, PUSH 10, MOD | 4 |
| Thousands | 9274 / 1000 | PUSH 9274, PUSH 1000, DIV | 9 |

**Assembly:**
```asm
PUSH 9274
PUSH 1000
MOD
PUSH 100
DIV
PRINT

PUSH 9274
PUSH 100
MOD
PUSH 10
DIV
PRINT

PUSH 9274
PUSH 10
MOD
PRINT

PUSH 9274
PUSH 1000
DIV
PRINT

HALT
```

**Output:**
```
2
7
4
9
```

---

## Bytecode File Format

All `.tbc` files follow this binary format:

```
Byte Offset | Field | Size | Value |
|-----------|-------|------|-------|
| 0-3 | Magic | 4 | 0x4D 0x56 0x4D 0x00 ("MVM\0") |
| 4 | Version | 1 | 0x01 |
| 5-8 | Code Length | 4 | Length in bytes (little-endian u32) |
| 9+ | Bytecode | variable | Encoded instructions |
```

## Testing

### Running All Tests

```bash
cargo test
```

This runs all **41 unit tests** across the ISA and VM modules.

### Running Specific Test Modules

```bash
# Run only ISA encode/decode tests
cargo test isa::tests

# Run only VM execution tests
cargo test vm::tests
```

### Running a Single Test

```bash
cargo test test_arith_acceptance
cargo test test_division_by_zero
```

### Test Coverage

#### ISA Tests (12 tests in `src/isa.rs`)

| Test | What it verifies |
|------|-----------------|
| `test_encode_decode_push` | PUSH round-trip (0, -1, 42, i64::MAX, i64::MIN) |
| `test_encode_decode_simple_ops` | All 11 single-byte ops round-trip |
| `test_encode_decode_load_store` | LOAD/STORE with slot 0, 127, 255 |
| `test_push_encoding_size` | PUSH = 9 bytes (1 opcode + 8 i64) |
| `test_load_store_encoding_size` | LOAD/STORE = 2 bytes |
| `test_simple_op_encoding_size` | Simple ops = 1 byte |
| `test_decode_empty_bytes` | Error on empty input |
| `test_decode_unknown_opcode` | Error on invalid opcode byte |
| `test_decode_truncated_push` | Error when PUSH has insufficient bytes |
| `test_decode_truncated_load` | Error when LOAD missing slot byte |
| `test_decode_truncated_store` | Error when STORE missing slot byte |
| `test_opcode_bytes` | All 14 opcodes match ISA spec byte values |

#### VM Tests (29 tests in `src/vm.rs`)

| Category | Tests | What they verify |
|----------|-------|-----------------|
| **Arithmetic** | `test_push`, `test_push_negative`, `test_add`, `test_sub`, `test_mul`, `test_div`, `test_mod`, `test_neg`, `test_neg_negative` | All arithmetic operations |
| **Stack Ops** | `test_pop`, `test_dup`, `test_swap` | Stack manipulation |
| **Memory** | `test_store_and_load`, `test_multiple_slots` | Global slot read/write |
| **Acceptance** | `test_arith_acceptance`, `test_horner_acceptance`, `test_celsius_to_fahrenheit`, `test_pythagorean_dup_swap` | Full program correctness |
| **Error Traps** | `test_stack_underflow_pop`, `test_stack_underflow_add`, `test_stack_underflow_dup`, `test_division_by_zero`, `test_modulo_by_zero`, `test_stack_overflow` | All 5 trap classes |
| **VM State** | `test_halt_stops_execution`, `test_reset`, `test_step_mode`, `test_current_instruction`, `test_empty_program` | Halt, reset, stepping, edge cases |

### Manual Testing with Assembly Files

Test programs are in the `tests/` directory. Run them end-to-end:

```bash
# 1. Assemble a test program
cargo run -- asm tests/arith.tasm -o /tmp/arith.tbc

# 2. Run it
cargo run -- run /tmp/arith.tbc

# 3. Run with trace mode (see each instruction + stack state)
cargo run -- run /tmp/arith.tbc --trace

# 4. Disassemble to verify round-trip
cargo run -- dis /tmp/arith.tbc
```

#### Acceptance Test Programs

| File | Expression | Expected Output |
|------|-----------|----------------|
| `tests/arith.tasm` | `(7 + 3) * (9 - 4) / 5` | `10` |
| `tests/horner.tasm` | `3x³ + 2x² + 5x + 7` at x=11 | `4297` |
| `tests/celsius.tasm` | `(100 × 9 ÷ 5) + 32` | `212` |
| `tests/stackplay.tasm` | `12² + 35²` | `1369` |
| `tests/digits.tasm` | Extract digits of 9274 | `2 7 4 9` |

#### Trap Test Programs

| File | Trap Class | Expected Behavior |
|------|-----------|-------------------|
| `tests/trap_stack_underflow.tasm` | Stack Underflow | Error on POP with empty stack |
| `tests/trap_stack_overflow.tasm` | Stack Overflow | Error when pushing >1024 items |
| `tests/trap_div_by_zero.tasm` | Division by Zero | Error on DIV by 0 |
| `tests/trap_mod_by_zero.tasm` | Modulo by Zero | Error on MOD by 0 |
| `tests/trap_unknown_opcode.tasm` | Unknown Opcode | Error on invalid instruction |

### Round-Trip Verification

Verify asm → dis → asm produces identical bytecode:

```bash
# Assemble
cargo run -- asm tests/arith.tasm -o /tmp/arith.tbc

# Disassemble
cargo run -- dis /tmp/arith.tbc -o /tmp/arith_roundtrip.tasm

# Re-assemble
cargo run -- asm /tmp/arith_roundtrip.tasm -o /tmp/arith_roundtrip.tbc

# Compare (should produce no output = identical)
diff /tmp/arith.tbc /tmp/arith_roundtrip.tbc
```

## Test Results

✅ **41 unit tests pass** (12 ISA + 29 VM)

✅ **All 5 acceptance tests pass**
- arith.tasm → 10
- horner.tasm → 4297
- celsius.tasm → 212
- stackplay.tasm → 1369
- digits.tasm → 2, 7, 4, 9

✅ **All 5 trap classes detected**
- Stack underflow
- Stack overflow (if pushed >1024 items)
- Division by zero
- Modulo by zero
- Unknown opcode

✅ **Round-trip verified**
- asm → dis → asm produces byte-identical bytecode

✅ **Bytecode validation**
- Magic number check
- Version check
- Length header validation

## Implementation Details

### Instruction Encoding

- Most instructions: 1 byte (opcode only)
- `PUSH n`: 9 bytes (1 byte opcode + 8 bytes little-endian i64)
- `LOAD s`, `STORE s`: 2 bytes (1 byte opcode + 1 byte slot number)

### Stack Machine State

- **Program Counter (IP):** Incremented before executing each instruction
- **Operand Stack:** Vec<i64>, max 1024 items
- **Global Slots:** [i64; 256], zero-initialized
- **Halt Behavior:** IP jumps to program end, then execution stops

## Files

- `src/isa.rs` - Instruction set definition, encode/decode
- `src/vm.rs` - Virtual machine execution engine
- `src/assembler.rs` - Single-pass assembler (`.tasm` → `.tbc`)
- `src/disassembler.rs` - Bytecode disassembler (`.tbc` → `.tasm`)
- `src/main.rs` - CLI integration
- `src/error.rs` - Error types

## Design Principles

1. **isa.rs is the single source of truth** - all byte encodings live here
2. **Single-pass assembly** - no label resolution, straight-line code only
3. **Bytecode validation** - every run checks magic, version, length
4. **Trace mode built early** - essential debugging tool
5. **Round-trip verification** - asm ↔ dis proves correctness
