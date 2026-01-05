#![allow(dead_code)]

mod deque;
pub use deque::PyDeque;

use crate::vm::{PyDict, PyModule, PyObject, PyValue};
use std::sync::Arc;

pub fn make_collections_module() -> Arc<PyModule> {
    let module: Arc<PyModule> = Arc::new(PyModule::new("collections".to_string()));
    
    let deque_class: Arc<DequeClass> = Arc::new(DequeClass);
    module.setattr("deque".to_string(), deque_class);
    
    module
}

struct DequeClass;

impl PyValue for DequeClass {
    fn repr(&self) -> String {
        "<class 'collections.deque'>".to_string()
    }

    fn call(&self, args: &[PyObject], _kwargs: &PyDict) -> Result<PyObject, String> {
        let maxlen = if args.len() > 1 {
            return Err("deque() takes at most 1 positional argument".to_string());
        } else if args.len() == 1 {
            crate::vm::downcast_ref::<crate::types::PyInt>(&args[0]).map(|iterable| iterable.value as usize)
        } else {
            None
        };
        
        Ok(PyDeque::new(maxlen))
    }
}
