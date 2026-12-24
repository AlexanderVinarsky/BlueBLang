use crate::mir::mir;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemorySize {
    Byte,
    Word,
    Dword,
    Qword
}

impl MemorySize {
    pub fn bytes(self) -> usize {
        match self {
            Self::Byte => 1,
            Self::Word => 2,
            Self::Dword => 4,
            Self::Qword => 8
        }
    }
}

impl fmt::Display for MemorySize {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::Byte => "BYTE PTR",
            Self::Word => "WORD PTR",
            Self::Dword => "DWORD PTR",
            Self::Qword => "QWORD PTR"
        };
        formatter.write_str(name)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodegenError {
    pub message: String
}

fn load_operand(operand: &mir::Operand, offsets: &[Option<usize>], assembly: &mut String) -> Result<(), CodegenError> {
    match operand {
        mir::Operand::Constant(mir::Constant::Int(value)) => {
            assembly.push_str(&format!("\tmov rax, {value}\n"));
        }
        mir::Operand::Constant(mir::Constant::Bool(value)) => {
            assembly.push_str(&format!("\tmov rax, {}\n", u8::from(*value)));
        }
        mir::Operand::Local(id) => {
            let Some(Some(offset)) = offsets.get(id.0 as usize) else {
                return Err(CodegenError {
                    message: format!("!no stack slot for local {:?}", id)
                });
            };
            assembly.push_str(&format!("\tmov rax, {} [rbp - {offset}]\n", MemorySize::Qword));
        }
        _ => return Err(CodegenError { message: "!unsupported operand".into() }),
    }
    Ok(())
}

pub fn generate(program: &mir::Program) -> Result<String, CodegenError> {
    let mut assembly = String::from(".intel_syntax noprefix\n");
    assembly.push_str(".text\n");

    for function in &program.functions {
        if !function.params.is_empty() {
            return Err(CodegenError {
                message: format!("!unsupported parameters in function `{}`", function.name)
            });
        }

        let [block] = function.blocks.as_slice() else {
            return Err(CodegenError {
                message: format!("!expected one basic block in function `{}`", function.name)
            });
        };


        let mut stack_offset = 0_usize;
        let mut offsets = Vec::with_capacity(function.locals.len());

        for local in &function.locals {
            match local.ty {
                mir::Type::Int | mir::Type::Bool => {
                    stack_offset += MemorySize::Qword.bytes();
                    offsets.push(Some(stack_offset));
                }
                mir::Type::Unit => offsets.push(None),
                mir::Type::String => return Err(CodegenError {
                    message: format!("!unsupported string local in function `{}`", function.name)
                })
            }
        }
        let frame_size = stack_offset.next_multiple_of(16);

        assembly.push_str(&format!(".globl {}\n", function.name));
        assembly.push_str(&format!("{}:\n", function.name));

        if (frame_size > 0) {
            assembly.push_str("\tpush rbp\n");
            assembly.push_str("\tmov rbp, rsp\n");
            assembly.push_str(&format!("\tsub rsp, {frame_size}\n"));
        }

        for instruction in &block.instructions {
            match instruction {
                mir::Instruction::Copy {destination: mir::Place::Local(id), source} => {
                    load_operand(source, &offsets, &mut assembly)?;
                    let Some(Some(offset)) = offsets.get(id.0 as usize) else {
                        return Err(CodegenError {message: format!("!no stack slot for local {:?}", id)});
                    };
                    assembly.push_str(&format!("\tmov {} [rbp - {offset}], rax\n", MemorySize::Qword));
                }
                _ => return Err(CodegenError {message: format!("!unsupported MIR in function `{}`", function.name)})
            }
        }

        match &block.terminator {
            mir::Terminator::Return(Some(value)) => load_operand(value, &offsets, &mut assembly)?,
            mir::Terminator::Return(None) => {},
            _ => return Err(CodegenError {message: format!("!unsupported terminator in function `{}`", function.name)})
        }

        if frame_size > 0 {
            assembly.push_str("\tleave\n");
        }
        assembly.push_str("\tret\n");
    }
    return Ok(assembly)
}
