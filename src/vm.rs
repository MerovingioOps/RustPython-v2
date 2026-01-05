#![allow(dead_code)]

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::any::Any;

#[allow(dead_code)]
pub type PyObject = Arc<dyn PyValue>;
#[allow(dead_code)]
pub type PyDict = HashMap<String, PyObject>;

#[allow(dead_code)]
pub trait PyValue: Send + Sync + Any {
    fn repr(&self) -> String;
    fn str(&self) -> String {
        self.repr()
    }
    fn len(&self) -> Option<usize> {
        None
    }
    fn call(&self, _args: &[PyObject], _kwargs: &PyDict) -> Result<PyObject, String> {
        Err("Object is not callable".to_string())
    }
    fn getattr(&self, _name: &str) -> Option<PyObject> {
        None
    }
}

#[allow(dead_code)]
pub fn downcast_ref<T: PyValue>(obj: &PyObject) -> Option<&T> {
    (obj.as_ref() as &dyn Any).downcast_ref::<T>()
}

pub fn new_pydict() -> PyDict {
    HashMap::new()
}

#[allow(dead_code)]
pub struct PyModule {
    pub name: String,
    pub dict: Arc<Mutex<PyDict>>,
}

impl PyModule {
    pub fn new(name: String) -> Self {
        Self {
            name,
            dict: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn setattr(&self, name: String, value: PyObject) {
        self.dict.lock().unwrap().insert(name, value);
    }

    pub fn getattr(&self, name: &str) -> Option<PyObject> {
        self.dict.lock().unwrap().get(name).cloned()
    }
}

#[allow(dead_code)]
pub struct VM {
    modules: Arc<Mutex<HashMap<String, Arc<PyModule>>>>,
}

impl VM {
    pub fn new() -> Self {
        Self {
            modules: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn register_module(&self, module: Arc<PyModule>) {
        self.modules.lock().unwrap().insert(module.name.clone(), module);
    }

    pub fn get_module(&self, name: &str) -> Option<Arc<PyModule>> {
        self.modules.lock().unwrap().get(name).cloned()
    }
}

impl Default for VM {
    fn default() -> Self {
        Self::new()
    }
}
