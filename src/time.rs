#![allow(dead_code)]

use crate::vm::{PyDict, PyModule, PyObject, PyValue};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn make_time_module() -> Arc<PyModule> {
    let module = Arc::new(PyModule::new("time".to_string()));

    let time_func = Arc::new(TimeTime);
    module.setattr("time".to_string(), time_func);

    module
}

struct TimeTime;

impl PyValue for TimeTime {
    fn repr(&self) -> String {
        "<built-in function time.time>".to_string()
    }

    fn call(&self, args: &[PyObject], _kwargs: &PyDict) -> Result<PyObject, String> {
        if !args.is_empty() {
            return Err("time() takes no arguments".to_string());
        }
        
        let duration = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| "System time error".to_string())?;
        
        let seconds = duration.as_secs() as f64 + duration.subsec_nanos() as f64 / 1_000_000_000.0;
        Ok(crate::types::PyFloat::new(seconds))
    }
}
