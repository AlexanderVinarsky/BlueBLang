use crate::mir::mir;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodegenError {
    pub message: String
}

pub fn generate(program: &mir::Program) -> Result<String, CodegenError> {
    let mut assembly = String::from(".intel_syntax noprefix\n.text\n");

    for function in &program.functions {
        let [block] = function.blocks.as_slice() else {
            return Err(CodegenError {
                message: format!("!expected one basic block in function `{}`", function.name)
            });
        };

        let mir::Terminator::Return(Some(mir::Operand::Constant(mir::Constant::Int(value)))) = &block.terminator
        else {
            return Err(CodegenError {
                message: format!("!unsupported return in function `{}`", function.name)
            });
        };

        if !function.params.is_empty() || !block.instructions.is_empty() {
            return Err(CodegenError {
                message: format!("!unsupported MIR in function `{}`", function.name)
            });
        }

        assembly.push_str(&format!(
            ".globl {name}\n{name}:\n    mov rax, {value}\n    ret\n",
            name = function.name
        ));
    }
    return Ok(assembly)
}