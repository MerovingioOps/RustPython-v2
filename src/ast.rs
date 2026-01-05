
#![allow(dead_code)]

#[derive(Debug, Clone)]
pub enum Stmt {
    Match {
        subject: Expr,
        cases: Vec<MatchCase>,
    },
    Expr(Expr),
    Assign {
        target: Expr,
        value: Expr,
    },
}

#[derive(Debug, Clone)]
pub struct MatchCase {
    pub pattern: Pattern,
    pub guard: Option<Expr>,
    pub body: Vec<Stmt>,
}

#[derive(Debug, Clone)]
pub enum Pattern {
    MatchValue(Expr),
    MatchSingleton(Expr),
    MatchSequence(Vec<Pattern>),
    MatchMapping {
        keys: Vec<Expr>,
        patterns: Vec<Pattern>,
        rest: Option<String>,
    },
    MatchClass {
        cls: Expr,
        patterns: Vec<Pattern>,
        kwd_attrs: Vec<String>,
        kwd_patterns: Vec<Pattern>,
    },
    MatchStar(String),
    MatchAs {
        pattern: Option<Box<Pattern>>,
        name: Option<String>,
    },
    MatchOr(Vec<Pattern>),
}

#[derive(Debug, Clone)]
pub enum Expr {
    Name(String),
    Constant(Constant),
    BinOp {
        left: Box<Expr>,
        op: Operator,
        right: Box<Expr>,
    },
    Call {
        func: Box<Expr>,
        args: Vec<Expr>,
    },
}

#[derive(Debug, Clone)]
pub enum Constant {
    Int(i64),
    Str(String),
    None,
    Bool(bool),
}

#[derive(Debug, Clone)]
pub enum Operator {
    Add,
    Sub,
    Mul,
    Div,
}

pub struct MatchStmt {
    subject: Expr,
    cases: Vec<MatchCase>,
}

impl MatchStmt {
    pub fn new(subject: Expr, cases: Vec<MatchCase>) -> Self {
        Self { subject, cases }
    }
}

pub fn parse_match_stmt(_code: &str) -> Result<Stmt, String> {
    Err("Match statement parsing not yet implemented".to_string())
}
