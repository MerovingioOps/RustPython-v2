#![allow(dead_code)]

use crate::vm::{PyObject, PyValue};
use std::sync::Arc;

pub struct PyInt {
    pub value: i64,
}

impl PyInt {
    pub fn new(value: i64) -> PyObject {
        Arc::new(Self { value })
    }
}

impl PyValue for PyInt {
    fn repr(&self) -> String {
        self.value.to_string()
    }
}

pub struct PyStr {
    pub value: String,
}

impl PyStr {
    pub fn new(value: String) -> PyObject {
        Arc::new(Self { value })
    }
}

impl PyValue for PyStr {
    fn repr(&self) -> String {
        format!("'{}'", self.value)
    }
}

pub struct PyNone;

impl PyNone {
    pub fn new() -> PyObject {
        Arc::new(Self)
    }
}

impl PyValue for PyNone {
    fn repr(&self) -> String {
        "None".to_string()
    }
}

pub struct PyBool {
    pub value: bool,
}

impl PyBool {
    pub fn new(value: bool) -> PyObject {
        Arc::new(Self { value })
    }
}

impl PyValue for PyBool {
    fn repr(&self) -> String {
        if self.value {
            "True".to_string()
        } else {
            "False".to_string()
        }
    }
}

pub struct PyFloat {
    pub value: f64,
}

impl PyFloat {
    pub fn new(value: f64) -> PyObject {
        Arc::new(Self { value })
    }
}

impl PyValue for PyFloat {
    fn repr(&self) -> String {
        self.value.to_string()
    }
}
