#![allow(dead_code)]

use crate::vm::{PyObject, PyValue};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicUsize, Ordering};
// Remove unused import: AtomicUsize, Ordering are actually used, so keep them.
// Remove unused import: PyValue is not used in this file.
 // Remove PyValue import if not needed.
 // Remove unused import: nothing else to remove.


static DEQUE_ID_COUNTER: AtomicUsize = AtomicUsize::new(1);

pub struct PyDeque {
    inner: Mutex<VecDeque<PyObject>>,
    maxlen: Option<usize>,
    id: usize,
}

lazy_static::lazy_static! {
    static ref DEQUE_REGISTRY: Mutex<std::collections::HashMap<usize, Arc<PyDeque>>> = Mutex::new(std::collections::HashMap::new());
}

impl PyDeque {
    pub fn new(maxlen: Option<usize>) -> PyObject {
        let id = DEQUE_ID_COUNTER.fetch_add(1, Ordering::Relaxed);
        let deque = Arc::new(Self {
            inner: Mutex::new(VecDeque::new()),
            maxlen,
            id,
        });
        DEQUE_REGISTRY.lock().unwrap().insert(id, deque.clone());
        deque
    }

    fn get_arc(&self) -> Arc<Self> {
        DEQUE_REGISTRY.lock().unwrap().get(&self.id).unwrap().clone()
    }

    pub fn append(&self, item: PyObject) {
        let mut inner = self.inner.lock().unwrap();
        if let Some(maxlen) = self.maxlen
            && inner.len() >= maxlen {
                inner.pop_front();
            }
        inner.push_back(item);
    }

    pub fn appendleft(&self, item: PyObject) {
        let mut inner = self.inner.lock().unwrap();
        if let Some(maxlen) = self.maxlen
            && inner.len() >= maxlen {
                inner.pop_back();
            }
        inner.push_front(item);
    }

    pub fn pop(&self) -> Option<PyObject> {
        self.inner.lock().unwrap().pop_back()
    }

    pub fn popleft(&self) -> Option<PyObject> {
        self.inner.lock().unwrap().pop_front()
    }

    pub fn get_maxlen(&self) -> Option<usize> {
        self.maxlen
    }

    pub fn len(&self) -> usize {
        self.inner.lock().unwrap().len()
    }
}

impl PyValue for PyDeque {
    fn repr(&self) -> String {
        let inner = self.inner.lock().unwrap();
        let items: Vec<String> = inner.iter().map(|x| x.repr()).collect();
        let maxlen_str = self
            .maxlen
            .map(|m| format!(", maxlen={}", m))
            .unwrap_or_default();
        format!("deque([{}]{})", items.join(", "), maxlen_str)
    }

    fn len(&self) -> Option<usize> {
        Some(self.inner.lock().unwrap().len())
    }

    fn getattr(&self, name: &str) -> Option<PyObject> {
        let deque_arc = self.get_arc();
        match name {
            "append" => Some(Arc::new(DequeMethod {
                deque: Arc::downgrade(&deque_arc),
                method: MethodType::Append,
            })),
            "appendleft" => Some(Arc::new(DequeMethod {
                deque: Arc::downgrade(&deque_arc),
                method: MethodType::AppendLeft,
            })),
            "pop" => Some(Arc::new(DequeMethod {
                deque: Arc::downgrade(&deque_arc),
                method: MethodType::Pop,
            })),
            "popleft" => Some(Arc::new(DequeMethod {
                deque: Arc::downgrade(&deque_arc),
                method: MethodType::Popleft,
            })),
            "maxlen" => {
                if let Some(maxlen) = self.maxlen {
                    Some(crate::types::PyInt::new(maxlen as i64))
                } else {
                    Some(crate::types::PyNone::new())
                }
            }
            "__iter__" => {
                let deque_arc = self.get_arc();
                Some(Arc::new(DequeIterator {
                    deque: Arc::downgrade(&deque_arc),
                    index: 0,
                }))
            }
            _ => None,
        }
    }
}

use std::sync::Weak;
use crate::vm::{PyDict, PyValue as PyValueTrait};

enum MethodType {
    Append,
    AppendLeft,
    Pop,
    Popleft,
}

struct DequeMethod {
    deque: Weak<PyDeque>,
    method: MethodType,
}

impl PyValueTrait for DequeMethod {
    fn repr(&self) -> String {
        "<bound method of deque>".to_string()
    }

    fn call(&self, args: &[PyObject], _kwargs: &PyDict) -> Result<PyObject, String> {
        let deque = self.deque.upgrade().ok_or("deque was dropped")?;
        match self.method {
            MethodType::Append => {
                if args.len() != 1 {
                    return Err("append() takes exactly 1 argument".to_string());
                }
                deque.append(args[0].clone());
                Ok(crate::types::PyNone::new())
            }
            MethodType::AppendLeft => {
                if args.len() != 1 {
                    return Err("appendleft() takes exactly 1 argument".to_string());
                }
                deque.appendleft(args[0].clone());
                Ok(crate::types::PyNone::new())
            }
            MethodType::Pop => {
                if !args.is_empty() {
                    return Err("pop() takes no arguments".to_string());
                }
                deque.pop().ok_or_else(|| "pop from an empty deque".to_string())
            }
            MethodType::Popleft => {
                if !args.is_empty() {
                    return Err("popleft() takes no arguments".to_string());
                }
                deque.popleft().ok_or_else(|| "pop from an empty deque".to_string())
            }
        }
    }
}

struct DequeIterator {
    deque: Weak<PyDeque>,
    index: usize,
}

impl PyValueTrait for DequeIterator {
    fn repr(&self) -> String {
        "<deque_iterator object>".to_string()
    }

    fn call(&self, args: &[PyObject], _kwargs: &PyDict) -> Result<PyObject, String> {
        if !args.is_empty() {
            return Err("__next__() takes no arguments".to_string());
        }
        let deque = self.deque.upgrade().ok_or("deque was dropped")?;
        let inner = deque.inner.lock().unwrap();
        if self.index >= inner.len() {
            Err("StopIteration".to_string())
        } else {
            let item = inner.get(self.index).unwrap().clone();
            Ok(item)
        }
    }
}
