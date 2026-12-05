use crate::compiler::opcode::OpCode;
use crate::diagnostics::Span;
use std::fmt;
#[derive(Debug, Clone, PartialEq)]
pub enum Constant {
    Number(f64),
    String(String),
}
impl fmt::Display for Constant {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Constant::Number(n) => write!(f, "{}", n),
            Constant::String(s) => write!(f, "\"{}\"", s),
        }
    }
}
#[derive(Debug, Clone, Default)]
pub struct Chunk {
    pub code: Vec<OpCode>,
    pub constants: Vec<Constant>,
    pub spans: Vec<Span>,
}
impl Chunk {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn emit(&mut self, op: OpCode, span: Span) -> usize {
        let index = self.code.len();
        self.code.push(op);
        self.spans.push(span);
        index
    }
    pub fn add_constant(&mut self, constant: Constant) -> u16 {
        if let Some(pos) = self.constants.iter().position(|c| c == &constant) {
            return pos as u16;
        }
        let idx = self.constants.len();
        assert!(idx <= u16::MAX as usize, "pool overflow"); //max 65,536
        self.constants.push(constant);
        idx as u16
    }
    pub fn patch_jump(&mut self, jump_idx: usize) {
        let jump_distance = self.code.len() - jump_idx - 1;
        assert!(jump_distance <= u16::MAX as usize, "Jump offset too large");
        let offset = jump_distance as u16;

        match &mut self.code[jump_idx] {
            OpCode::Jump(target) | OpCode::JumpIfFalse(target) => *target = offset,
            other => panic!("Attempted to patch non-jump instruction: {:?}", other),
        }
    }
    pub fn disassemble(&self, name: &str) -> String {
        let mut out = format!("== {} ==\n", name);
        for (i, op) in self.code.iter().enumerate() {
            let line = match op {
                OpCode::LoadConst(idx) => {
                    format!(
                        "{:04}  {:<16} {:>4} ({})",
                        i, "LOAD_CONST", idx, self.constants[*idx as usize]
                    )
                }
                OpCode::DefineGlobal(idx) => {
                    format!(
                        "{:04}  {:<16} {:>4} ({})",
                        i, "DEFINE_GLOBAL", idx, self.constants[*idx as usize]
                    )
                }
                OpCode::GetGlobal(idx) => {
                    format!(
                        "{:04}  {:<16} {:>4} ({})",
                        i, "GET_GLOBAL", idx, self.constants[*idx as usize]
                    )
                }
                OpCode::SetGlobal(idx) => {
                    format!(
                        "{:04}  {:<16} {:>4} ({})",
                        i, "SET_GLOBAL", idx, self.constants[*idx as usize]
                    )
                }
                OpCode::GetLocal(slot) => format!("{:04}  {:<16} {:>4}", i, "GET_LOCAL", slot),
                OpCode::SetLocal(slot) => format!("{:04}  {:<16} {:>4}", i, "SET_LOCAL", slot),
                OpCode::Jump(offset) => {
                    format!("{:04}  {:<16} -> {:04}", i, "JUMP", i + 1 + *offset as usize)
                }
                OpCode::JumpIfFalse(offset) => {
                    format!(
                        "{:04}  {:<16} -> {:04}",
                        i,
                        "JUMP_IF_FALSE",
                        i + 1 + *offset as usize
                    )
                }
                OpCode::Loop(offset) => {
                    format!("{:04}  {:<16} -> {:04}", i, "LOOP", i + 1 - *offset as usize)
                }
                OpCode::Call(argc) => format!("{:04}  {:<16} ({} args)", i, "CALL", argc),
                simple => format!("{:04}  {:?}", i, simple),
            };
            out.push_str(&line);
            out.push('\n');
        }
        out
    }
}