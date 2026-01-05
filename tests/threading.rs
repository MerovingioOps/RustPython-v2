use rustpython_v2::threading::make_threading_module;
use serial_test::serial;

#[test]
#[serial]
fn test_threading_module_creation() {
    let module = make_threading_module();
    assert_eq!(module.name, "threading");
}

#[test]
#[serial]
fn test_thread_class_exists() {
    let module = make_threading_module();
    let thread_class = module.getattr("Thread");
    assert!(thread_class.is_some());
}

#[test]
#[serial]
fn test_thread_creation() {
    let module = make_threading_module();
    let thread_class = module.getattr("Thread").unwrap();
    let result = thread_class.call(&[], &rustpython_v2::vm::new_pydict());
    assert!(result.is_ok());
}
