#![allow(dead_code)]

use crate::vm::{PyDict, PyModule, PyObject, PyValue};
use std::sync::{Arc, Mutex};
use std::thread;

lazy_static::lazy_static! {
    static ref GIL: Mutex<()> = Mutex::new(());
}

pub fn acquire_gil() -> std::sync::MutexGuard<'static, ()> {
    GIL.lock().unwrap()
}

pub fn make_threading_module() -> Arc<PyModule> {
    let module = Arc::new(PyModule::new("threading".to_string()));
    
    let thread_class = Arc::new(ThreadClass);
    module.setattr("Thread".to_string(), thread_class);
    
    module
}

struct ThreadClass;

impl PyValue for ThreadClass {
    fn repr(&self) -> String {
        "<class 'threading.Thread'>".to_string()
    }

    fn call(&self, args: &[PyObject], kwargs: &PyDict) -> Result<PyObject, String> {
        let target = if let Some(target_obj) = kwargs.get("target") {
            Some(target_obj.clone())
        } else if !args.is_empty() {
            Some(args[0].clone())
        } else {
            None
        };
        
        static THREAD_COUNTER: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(1);
        let name = kwargs.get("name")
            .and_then(|n| crate::vm::downcast_ref::<crate::types::PyStr>(n))
            .map(|s| s.value.clone())
            .unwrap_or_else(|| format!("Thread-{}", THREAD_COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
        
        Ok(Arc::new(PyThread {
            target,
            name,
            handle: Arc::new(Mutex::new(None)),
            started: Arc::new(Mutex::new(false)),
            joined: Arc::new(Mutex::new(false)),
        }))
    }
}

pub struct PyThread {
    target: Option<PyObject>,
    name: String,
    handle: Arc<Mutex<Option<thread::JoinHandle<()>>>>,
    started: Arc<Mutex<bool>>,
    joined: Arc<Mutex<bool>>,
}

impl PyThread {
    fn start_internal(&self) -> Result<(), String> {
        let mut started = self.started.lock().unwrap();
        if *started {
            return Err("threads can only be started once".to_string());
        }
        *started = true;
        drop(started);

        let target = self.target.clone();
        let name = self.name.clone();
        let handle_arc = Arc::clone(&self.handle);
        
        let handle = thread::spawn(move || {
            let _gil = acquire_gil();
            if let Some(target) = target
                && let Err(e) = target.call(&[], &HashMap::new()) {
                    eprintln!("Thread '{}' error: {}", name, e);
                }
        });
        
        *handle_arc.lock().unwrap() = Some(handle);
        Ok(())
    }

    fn join_internal(&self) -> Result<(), String> {
        let mut joined = self.joined.lock().unwrap();
        if *joined {
            return Ok(());
        }
        *joined = true;
        drop(joined);

        let handle_opt = {
            let mut handle_guard = self.handle.lock().unwrap();
            handle_guard.take()
        };
        
        if let Some(handle) = handle_opt {
            handle.join().map_err(|_| "Thread join failed".to_string())?;
        }
        Ok(())
    }
}

impl PyValue for PyThread {
    fn repr(&self) -> String {
        format!("<Thread({}, {})>", self.name, if *self.started.lock().unwrap() { "started" } else { "initial" })
    }

    fn getattr(&self, name: &str) -> Option<PyObject> {
        let thread_arc = Arc::new(self.clone());
        match name {
            "start" => Some(Arc::new(ThreadMethod {
                thread: Arc::downgrade(&thread_arc),
                method: ThreadMethodType::Start,
            })),
            "join" => Some(Arc::new(ThreadMethod {
                thread: Arc::downgrade(&thread_arc),
                method: ThreadMethodType::Join,
            })),
            "name" => Some(crate::types::PyStr::new(self.name.clone())),
            _ => None,
        }
    }
}

impl Clone for PyThread {
    fn clone(&self) -> Self {
        Self {
            target: self.target.clone(),
            name: self.name.clone(),
            handle: Arc::clone(&self.handle),
            started: Arc::clone(&self.started),
            joined: Arc::clone(&self.joined),
        }
    }
}

enum ThreadMethodType {
    Start,
    Join,
}

struct ThreadMethod {
    thread: std::sync::Weak<PyThread>,
    method: ThreadMethodType,
}

impl PyValue for ThreadMethod {
    fn repr(&self) -> String {
        "<bound method of Thread>".to_string()
    }

    fn call(&self, args: &[PyObject], _kwargs: &PyDict) -> Result<PyObject, String> {
        let thread = self.thread.upgrade().ok_or("Thread was dropped")?;
        match self.method {
            ThreadMethodType::Start => {
                if !args.is_empty() {
                    return Err("start() takes no arguments".to_string());
                }
                thread.start_internal()?;
                Ok(crate::types::PyNone::new())
            }
            ThreadMethodType::Join => {
                if !args.is_empty() {
                    return Err("join() takes no arguments".to_string());
                }
                thread.join_internal()?;
                Ok(crate::types::PyNone::new())
            }
        }
    }
}

use std::collections::HashMap;
