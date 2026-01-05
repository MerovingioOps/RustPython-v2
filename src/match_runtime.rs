#![allow(dead_code)]

use crate::vm::PyObject;
use crate::ast::{Stmt, Pattern, Expr};
use std::collections::HashMap;

#[allow(dead_code)]
pub fn execute_match(stmt: &Stmt) -> Result<PyObject, String> {
    match stmt {
        Stmt::Match { subject, cases } => {
            let subject_value = evaluate_expr(subject)?;
            
            for case in cases {
                if let Some(guard) = &case.guard {
                    let guard_value = evaluate_expr(guard)?;
                    if !is_truthy(&guard_value) {
                        continue;
                    }
                }
                
                if pattern_matches(&case.pattern, &subject_value) {
                    return execute_statements(&case.body);
                }
            }
            
            Err("Match statement: no case matched".to_string())
        }
        _ => Err("Not a match statement".to_string()),
    }
}

fn pattern_matches(pattern: &Pattern, value: &PyObject) -> bool {
    match pattern {
        Pattern::MatchValue(expr) => {
            if let Ok(pattern_value) = evaluate_expr(expr) {
                values_equal(&pattern_value, value)
            } else {
                false
            }
        }
        Pattern::MatchOr(patterns) => {
            patterns.iter().any(|p| pattern_matches(p, value))
        }
        Pattern::MatchAs { pattern: Some(p), name: _ } => {
            pattern_matches(p, value)
        }
        Pattern::MatchAs { pattern: None, name: _ } => {
            true
        }
        _ => {
            false
        }
    }
}

fn values_equal(a: &PyObject, b: &PyObject) -> bool {
    a.repr() == b.repr()
}

fn is_truthy(value: &PyObject) -> bool {
    if let Some(int_val) = crate::vm::downcast_ref::<crate::types::PyInt>(value) {
        int_val.value != 0
    } else if let Some(bool_val) = crate::vm::downcast_ref::<crate::types::PyBool>(value) {
        bool_val.value
    } else {
        crate::vm::downcast_ref::<crate::types::PyNone>(value).is_none()
    }
}

fn evaluate_expr(expr: &Expr) -> Result<PyObject, String> {
    match expr {
        Expr::Name(name) => {
            Err(format!("Name '{}' not found in scope", name))
        }
        Expr::Constant(constant) => {
            match constant {
                crate::ast::Constant::Int(i) => Ok(crate::types::PyInt::new(*i)),
                crate::ast::Constant::Str(s) => Ok(crate::types::PyStr::new(s.clone())),
                crate::ast::Constant::None => Ok(crate::types::PyNone::new()),
                crate::ast::Constant::Bool(b) => Ok(crate::types::PyBool::new(*b)),
            }
        }
        Expr::BinOp { left, op, right } => {
            let left_val = evaluate_expr(left)?;
            let right_val = evaluate_expr(right)?;
            evaluate_binop(&left_val, op, &right_val)
        }
        Expr::Call { func, args } => {
            let func_val = evaluate_expr(func)?;
            let arg_vals: Result<Vec<_>, _> = args.iter().map(evaluate_expr).collect();
            func_val.call(&arg_vals?, &HashMap::new())
        }
    }
}

fn evaluate_binop(left: &PyObject, op: &crate::ast::Operator, right: &PyObject) -> Result<PyObject, String> {
    let left_int = crate::vm::downcast_ref::<crate::types::PyInt>(left)
        .ok_or("Left operand must be an integer")?;
    let right_int = crate::vm::downcast_ref::<crate::types::PyInt>(right)
        .ok_or("Right operand must be an integer")?;
    
    let result = match op {
        crate::ast::Operator::Add => left_int.value + right_int.value,
        crate::ast::Operator::Sub => left_int.value - right_int.value,
        crate::ast::Operator::Mul => left_int.value * right_int.value,
        crate::ast::Operator::Div => {
            if right_int.value == 0 {
                return Err("Division by zero".to_string());
            }
            left_int.value / right_int.value
        }
    };
    
    Ok(crate::types::PyInt::new(result))
}

fn execute_statements(stmts: &[Stmt]) -> Result<PyObject, String> {
    for stmt in stmts {
        match stmt {
            Stmt::Expr(expr) => {
                evaluate_expr(expr)?;
            }
            Stmt::Assign { target: _, value } => {
                evaluate_expr(value)?;
            }
            Stmt::Match { .. } => {
                return Err("Match statement execution not fully implemented. Use NotImplementedError".to_string());
            }
        }
    }
    Ok(crate::types::PyNone::new())
}

pub fn raise_not_implemented() -> Result<crate::vm::PyObject, String> {
    Err("NotImplementedError: match/case statement execution not yet implemented".to_string())
}
