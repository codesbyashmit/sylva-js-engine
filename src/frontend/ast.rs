use crate::diagnostics::Span;
#[derive(Debug, Clone, PartialEq)]
pub struct Program {
    pub statements: Vec<Stmt>,
}
#[derive(Debug, Clone, PartialEq)]
pub struct Stmt {
    pub kind: StmtKind,
    pub span: Span,
}
#[derive(Debug, Clone, PartialEq)]
pub enum StmtKind {
    VarDecl { is_const: bool, name: String, init: Option<Expr>, },

ExprStmt(Expr), 
Block(Vec<Stmt>),
If {
    condition: Expr,
    then_branch: Box<Stmt>,
    else_branch: Option<Box<Stmt>>,
}, 
While {
    condition: Expr,
    body: Box<Stmt>,
},
FunctionDecl {
    name: String, 
    params: Vec<String>,
    body: Vec<Stmt>,

},
Return(Option<Expr>),
}
#[derive(Debug, Clone, PartialEq)]
pub enum ExprKind {
    Number(f64),
    String(String),
    Bool(bool),
    Null,
    Identifier(String),
    Unary {
        op: UnaryOp,
        operand: Box<Expr>,
    },
    Binary {
        left: Box<Expr>,
        op: BinaryOp,
        right: Box<Expr>,
    },
    Assign {
        name: String,
        value: Box<Expr>,
    },
    Call {
        callee: Box<Expr>,
        args: Vec<Expr>,
    },
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOp {
    Negate,
    Not,   
}
#[derive(Debug, Clone, PartialEq)]
pub struct Expr{
    pub kind: ExprKind,
    pub span: Span,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOp {
    Add, 
    Sub, 
    Mul,
    Div,
    Mod,
    Eq, 
    StrictEq,
    NotEq,
    StrictNotEq,
    Lt,
    LtEq,
    Gt,
    GtEq,
    And,
    Or,
}

