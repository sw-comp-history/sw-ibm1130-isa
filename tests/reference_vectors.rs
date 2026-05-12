//! Reference vectors and exhaustive round-trip sweep.
//!
//! Vectors are constructed from the encoding rules captured in
//! `gen-isa/docs/spec-examples/ibm1130.toml`. Those rules in turn match
//! the bit layout from *IBM 1130 Functional Characteristics*
//! (GA26-5881). Verifying that `encode(decode(bytes)) == bytes` and
//! `decode(encode(insn)) == insn` for these vectors gives confidence
//! that the spec-driven encode/decode matches the manual.
//!
//! When the actual *Functional Characteristics* manual is consulted in
//! a follow-up review, replace any vectors below that disagree with the
//! manual's exact byte sequences.

use sw_ibm1130_isa::{Addr, Ibm1130, Instruction, Opcode};
use sw_isa_core::Architecture;

const REFERENCE_VECTORS: &[(&str, &[u8], Instruction)] = &[
    (
        "LD short, tag=0, disp=0",
        &[0xC0, 0x00],
        Instruction::Short {
            op: Opcode::Load,
            tag: 0,
            disp: 0,
        },
    ),
    (
        "LD short, tag=2, disp=16",
        &[0xC2, 0x10],
        Instruction::Short {
            op: Opcode::Load,
            tag: 2,
            disp: 16,
        },
    ),
    (
        "A short, tag=0, disp=0",
        &[0x80, 0x00],
        Instruction::Short {
            op: Opcode::Add,
            tag: 0,
            disp: 0,
        },
    ),
    (
        "STO short, tag=0, disp=0",
        &[0xD0, 0x00],
        Instruction::Short {
            op: Opcode::Store,
            tag: 0,
            disp: 0,
        },
    ),
    (
        "WAIT short, tag=0, disp=0",
        &[0x30, 0x00],
        Instruction::Short {
            op: Opcode::Wait,
            tag: 0,
            disp: 0,
        },
    ),
    (
        "LD long, tag=0, indirect=false, address=0x1234",
        &[0xC4, 0x00, 0x12, 0x34],
        Instruction::Long {
            op: Opcode::Load,
            tag: 0,
            indirect: false,
            mask: 0,
            address: 0x1234,
        },
    ),
];

#[test]
fn reference_vectors_decode_correctly() {
    for (name, bytes, expected) in REFERENCE_VECTORS {
        let (decoded, n) = Ibm1130::decode(bytes, Addr(0))
            .unwrap_or_else(|e| panic!("decode failed for {name}: {e:?}"));
        assert_eq!(n, bytes.len(), "{name}: byte count");
        assert_eq!(&decoded, expected, "{name}: instruction mismatch");
    }
}

#[test]
fn reference_vectors_encode_correctly() {
    for (name, bytes, instruction) in REFERENCE_VECTORS {
        let mut buf = [0u8; 4];
        let n = Ibm1130::encode(instruction, &mut buf)
            .unwrap_or_else(|e| panic!("encode failed for {name}: {e:?}"));
        assert_eq!(n, bytes.len(), "{name}: byte count");
        assert_eq!(&buf[..n], *bytes, "{name}: byte mismatch");
    }
}

#[test]
fn exhaustive_short_form_roundtrip() {
    let opcodes = [
        Opcode::Load,
        Opcode::LoadDouble,
        Opcode::Store,
        Opcode::StoreDouble,
        Opcode::LoadIndex,
        Opcode::StoreIndex,
        Opcode::LoadStatus,
        Opcode::StoreStatus,
        Opcode::Add,
        Opcode::AddDouble,
        Opcode::Subtract,
        Opcode::SubtractDouble,
        Opcode::Multiply,
        Opcode::Divide,
        Opcode::And,
        Opcode::Or,
        Opcode::ExclusiveOr,
        Opcode::ShiftLeft,
        Opcode::ShiftRight,
        Opcode::BranchSkipCondition,
        Opcode::BranchStore,
        Opcode::ModifyIndex,
        Opcode::Wait,
    ];
    let mut total = 0usize;
    for op in opcodes {
        for tag in 0u8..=3 {
            for disp in i8::MIN..=i8::MAX {
                let ins = Instruction::Short { op, tag, disp };
                let mut buf = [0u8; 2];
                let n = Ibm1130::encode(&ins, &mut buf).unwrap();
                assert_eq!(n, 2);
                let (decoded, m) = Ibm1130::decode(&buf, Addr(0)).unwrap();
                assert_eq!(m, 2);
                assert_eq!(decoded, ins, "round-trip mismatch for {ins:?}");
                total += 1;
            }
        }
    }
    assert_eq!(total, 23 * 4 * 256);
}

#[test]
fn exhaustive_long_form_roundtrip_sampled() {
    let opcodes = [
        Opcode::Load,
        Opcode::Add,
        Opcode::Store,
        Opcode::BranchSkipCondition,
        Opcode::ExecuteInputOutput,
    ];
    let addresses: [u16; 8] = [0, 1, 0xFF, 0x100, 0x1234, 0x7FFF, 0x8000, 0xFFFF];
    let mut total = 0usize;
    for op in opcodes {
        for tag in 0u8..=3 {
            for indirect in [false, true] {
                for &address in &addresses {
                    let ins = Instruction::Long {
                        op,
                        tag,
                        indirect,
                        mask: 0,
                        address,
                    };
                    let mut buf = [0u8; 4];
                    let n = Ibm1130::encode(&ins, &mut buf).unwrap();
                    assert_eq!(n, 4);
                    let (decoded, m) = Ibm1130::decode(&buf, Addr(0)).unwrap();
                    assert_eq!(m, 4);
                    assert_eq!(decoded, ins, "round-trip mismatch for {ins:?}");
                    total += 1;
                }
            }
        }
    }
    assert_eq!(total, 5 * 4 * 2 * 8);
}
