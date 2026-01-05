#![allow(dead_code)]

use crate::vm::{PyDict, PyModule, PyObject, PyValue};
use std::sync::Arc;

pub fn make_math_module() -> Arc<PyModule> {
    let module = Arc::new(PyModule::new("math".to_string()));
    
    let sqrt_func = Arc::new(MathSqrt);
    module.setattr("sqrt".to_string(), sqrt_func);
    
    let floor_func = Arc::new(MathFloor);
    module.setattr("floor".to_string(), floor_func);
    
    module
}

struct MathSqrt;

impl PyValue for MathSqrt {
    fn repr(&self) -> String {
        "<built-in function math.sqrt>".to_string()
    }

    fn call(&self, args: &[PyObject], _kwargs: &PyDict) -> Result<PyObject, String> {
        if args.len() != 1 {
            return Err("sqrt() takes exactly 1 argument".to_string());
        }
        let value = if let Some(int_val) = crate::vm::downcast_ref::<crate::types::PyInt>(&args[0]) {
            int_val.value as f64
        } else if let Some(float_val) = crate::vm::downcast_ref::<crate::types::PyFloat>(&args[0]) {
            float_val.value
        } else {
            return Err("sqrt() argument must be a number".to_string());
        };
        
        let result = value.sqrt();
        Ok(crate::types::PyFloat::new(result))
    }
}

struct MathFloor;

impl PyValue for MathFloor {
    fn repr(&self) -> String {
        "<built-in function math.floor>".to_string()
    }

    fn call(&self, args: &[PyObject], _kwargs: &PyDict) -> Result<PyObject, String> {
        if args.len() != 1 {
            return Err("floor() takes exactly 1 argument".to_string());
        }
        let value = if let Some(int_val) = crate::vm::downcast_ref::<crate::types::PyInt>(&args[0]) {
            int_val.value as f64
        } else if let Some(float_val) = crate::vm::downcast_ref::<crate::types::PyFloat>(&args[0]) {
            float_val.value
        } else {
            return Err("floor() argument must be a number".to_string());
        };
        
        let result = value.floor() as i64;
        Ok(crate::types::PyInt::new(result))
    }
}
