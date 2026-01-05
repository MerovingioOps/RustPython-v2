#![allow(dead_code)]

use crate::vm::{PyDict, PyModule, PyObject, PyValue};
use std::collections::HashMap;
use std::env;
use std::sync::{Arc, Mutex};

pub fn make_os_module() -> Arc<PyModule> {
    let module = Arc::new(PyModule::new("os".to_string()));
    
    let environ = Arc::new(OsEnviron::new());
    module.setattr("environ".to_string(), environ.clone());
    
    let getenv_func = Arc::new(OsGetenv);
    module.setattr("getenv".to_string(), getenv_func);
    
    let putenv_func = Arc::new(OsPutenv);
    module.setattr("putenv".to_string(), putenv_func);
    
    let unsetenv_func = Arc::new(OsUnsetenv);
    module.setattr("unsetenv".to_string(), unsetenv_func);
    
    module
}

pub struct OsEnviron {
    cache: Arc<Mutex<HashMap<String, String>>>,
}

impl OsEnviron {
    fn new() -> Self {
        let mut cache = HashMap::new();
        for (key, value) in env::vars() {
            cache.insert(key, value);
        }
        Self {
            cache: Arc::new(Mutex::new(cache)),
        }
    }

    fn sync_from_env(&self) {
        let mut cache = self.cache.lock().unwrap();
        cache.clear();
        for (key, value) in env::vars() {
            cache.insert(key, value);
        }
    }

    fn sync_to_env(&self) {
        let cache = self.cache.lock().unwrap();
        for (key, value) in cache.iter() {
            unsafe {
                env::set_var(key, value);
            }
        }
    }
}

impl PyValue for OsEnviron {
    fn repr(&self) -> String {
        "<os._Environ object>".to_string()
    }

    fn getattr(&self, name: &str) -> Option<PyObject> {
        let environ_shared = Arc::new(self.clone());
        match name {
            "get" => Some(Arc::new(EnvironGet { environ: environ_shared.clone() })),
            "__setitem__" => Some(Arc::new(EnvironSetItem { environ: environ_shared.clone() })),
            "__delitem__" => Some(Arc::new(EnvironDelItem { environ: environ_shared.clone() })),
            "__getitem__" => Some(Arc::new(EnvironGetItem { environ: environ_shared.clone() })),
            "keys" => Some(Arc::new(EnvironKeys { environ: environ_shared.clone() })),
            "values" => Some(Arc::new(EnvironValues { environ: environ_shared.clone() })),
            "items" => Some(Arc::new(EnvironItems { environ: environ_shared })),
            _ => None,
        }
    }
}

impl Clone for OsEnviron {
    fn clone(&self) -> Self {
        Self {
            cache: Arc::clone(&self.cache),
        }
    }
}

struct EnvironGet {
    environ: Arc<OsEnviron>,
}

impl PyValue for EnvironGet {
    fn repr(&self) -> String {
        "<bound method os._Environ.get>".to_string()
    }

    fn call(&self, args: &[PyObject], _kwargs: &PyDict) -> Result<PyObject, String> {
        if args.is_empty() {
            return Err("get() takes at least 1 argument".to_string());
        }
        let key = crate::vm::downcast_ref::<crate::types::PyStr>(&args[0])
            .ok_or("key must be a string")?;
        let default = if args.len() > 1 {
            Some(args[1].clone())
        } else {
            None
        };
        
        self.environ.sync_from_env();
        let cache = self.environ.cache.lock().unwrap();
        if let Some(value) = cache.get(&key.value) {
            Ok(crate::types::PyStr::new(value.clone()))
        } else if let Some(default) = default {
            Ok(default)
        } else {
            Ok(crate::types::PyNone::new())
        }
    }
}

struct EnvironGetItem {
    environ: Arc<OsEnviron>,
}

impl PyValue for EnvironGetItem {
    fn repr(&self) -> String {
        "<bound method os._Environ.__getitem__>".to_string()
    }

    fn call(&self, args: &[PyObject], _kwargs: &PyDict) -> Result<PyObject, String> {
        if args.len() != 1 {
            return Err("__getitem__() takes exactly 1 argument".to_string());
        }
        let key = crate::vm::downcast_ref::<crate::types::PyStr>(&args[0])
            .ok_or("key must be a string")?;
        
        self.environ.sync_from_env();
        let cache = self.environ.cache.lock().unwrap();
        cache.get(&key.value)
            .map(|v| crate::types::PyStr::new(v.clone()) as PyObject)
            .ok_or_else(|| format!("KeyError: '{}'", key.value))
    }
}

struct EnvironSetItem {
    environ: Arc<OsEnviron>,
}

impl PyValue for EnvironSetItem {
    fn repr(&self) -> String {
        "<bound method os._Environ.__setitem__>".to_string()
    }

    fn call(&self, args: &[PyObject], _kwargs: &PyDict) -> Result<PyObject, String> {
        if args.len() != 2 {
            return Err("__setitem__() takes exactly 2 arguments".to_string());
        }
        let key = crate::vm::downcast_ref::<crate::types::PyStr>(&args[0])
            .ok_or("key must be a string")?;
        let value = crate::vm::downcast_ref::<crate::types::PyStr>(&args[1])
            .ok_or("value must be a string")?;
        
        {
            let mut cache = self.environ.cache.lock().unwrap();
            cache.insert(key.value.clone(), value.value.clone());
        }
        self.environ.sync_to_env();
        unsafe {
            env::set_var(&key.value, &value.value);
        }
        Ok(crate::types::PyNone::new())
    }
}

struct EnvironDelItem {
    environ: Arc<OsEnviron>,
}

impl PyValue for EnvironDelItem {
    fn repr(&self) -> String {
        "<bound method os._Environ.__delitem__>".to_string()
    }

    fn call(&self, args: &[PyObject], _kwargs: &PyDict) -> Result<PyObject, String> {
        if args.len() != 1 {
            return Err("__delitem__() takes exactly 1 argument".to_string());
        }
        let key = crate::vm::downcast_ref::<crate::types::PyStr>(&args[0])
            .ok_or("key must be a string")?;
        
        {
            let mut cache = self.environ.cache.lock().unwrap();
            if !cache.contains_key(&key.value) {
                return Err(format!("KeyError: '{}'", key.value));
            }
            cache.remove(&key.value);
        }
        unsafe {
            env::remove_var(&key.value);
        }
        Ok(crate::types::PyNone::new())
    }
}

struct EnvironKeys {
    environ: Arc<OsEnviron>,
}

impl PyValue for EnvironKeys {
    fn repr(&self) -> String {
        "<bound method os._Environ.keys>".to_string()
    }

    fn call(&self, _args: &[PyObject], _kwargs: &PyDict) -> Result<PyObject, String> {
        self.environ.sync_from_env();
        let cache = self.environ.cache.lock().unwrap();
        let keys: Vec<PyObject> = cache.keys().map(|k| crate::types::PyStr::new(k.clone())).collect();
        Ok(Arc::new(EnvironKeysIter { keys, index: 0 }))
    }
}

struct EnvironValues {
    environ: Arc<OsEnviron>,
}

impl PyValue for EnvironValues {
    fn repr(&self) -> String {
        "<bound method os._Environ.values>".to_string()
    }

    fn call(&self, _args: &[PyObject], _kwargs: &PyDict) -> Result<PyObject, String> {
        self.environ.sync_from_env();
        let cache = self.environ.cache.lock().unwrap();
        let values: Vec<PyObject> = cache.values().map(|v| crate::types::PyStr::new(v.clone())).collect();
        Ok(Arc::new(EnvironValuesIter { values, index: 0 }))
    }
}

struct EnvironItems {
    environ: Arc<OsEnviron>,
}

impl PyValue for EnvironItems {
    fn repr(&self) -> String {
        "<bound method os._Environ.items>".to_string()
    }

    fn call(&self, _args: &[PyObject], _kwargs: &PyDict) -> Result<PyObject, String> {
        self.environ.sync_from_env();
        let cache = self.environ.cache.lock().unwrap();
        let items: Vec<(String, String)> = cache.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
        Ok(Arc::new(EnvironItemsIter { items, index: 0 }))
    }
}

struct EnvironKeysIter {
    keys: Vec<PyObject>,
    index: usize,
}

impl PyValue for EnvironKeysIter {
    fn repr(&self) -> String {
        "<dict_keys iterator>".to_string()
    }
}

struct EnvironValuesIter {
    values: Vec<PyObject>,
    index: usize,
}

impl PyValue for EnvironValuesIter {
    fn repr(&self) -> String {
        "<dict_values iterator>".to_string()
    }
}

struct EnvironItemsIter {
    items: Vec<(String, String)>,
    index: usize,
}

impl PyValue for EnvironItemsIter {
    fn repr(&self) -> String {
        "<dict_items iterator>".to_string()
    }
}

struct OsGetenv;

impl PyValue for OsGetenv {
    fn repr(&self) -> String {
        "<built-in function getenv>".to_string()
    }

    fn call(&self, args: &[PyObject], _kwargs: &PyDict) -> Result<PyObject, String> {
        if args.is_empty() {
            return Err("getenv() takes at least 1 argument".to_string());
        }
        let key = crate::vm::downcast_ref::<crate::types::PyStr>(&args[0])
            .ok_or("key must be a string")?;
        let default = if args.len() > 1 {
            Some(args[1].clone())
        } else {
            None
        };
        
        match env::var(&key.value) {
            Ok(value) => Ok(crate::types::PyStr::new(value)),
            Err(_) => Ok(default.unwrap_or_else(|| crate::types::PyNone::new())),
        }
    }
}

struct OsPutenv;

impl PyValue for OsPutenv {
    fn repr(&self) -> String {
        "<built-in function putenv>".to_string()
    }

    fn call(&self, args: &[PyObject], _kwargs: &PyDict) -> Result<PyObject, String> {
        if args.len() != 2 {
            return Err("putenv() takes exactly 2 arguments".to_string());
        }
        let key = crate::vm::downcast_ref::<crate::types::PyStr>(&args[0])
            .ok_or("key must be a string")?;
        let value = crate::vm::downcast_ref::<crate::types::PyStr>(&args[1])
            .ok_or("value must be a string")?;
        
        unsafe {
            env::set_var(&key.value, &value.value);
        }
        Ok(crate::types::PyNone::new())
    }
}

struct OsUnsetenv;

impl PyValue for OsUnsetenv {
    fn repr(&self) -> String {
        "<built-in function unsetenv>".to_string()
    }

    fn call(&self, args: &[PyObject], _kwargs: &PyDict) -> Result<PyObject, String> {
        if args.len() != 1 {
            return Err("unsetenv() takes exactly 1 argument".to_string());
        }
        let key = crate::vm::downcast_ref::<crate::types::PyStr>(&args[0])
            .ok_or("key must be a string")?;
        
        unsafe {
            env::remove_var(&key.value);
        }
        Ok(crate::types::PyNone::new())
    }
}
