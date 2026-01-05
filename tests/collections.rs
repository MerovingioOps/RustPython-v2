use rustpython_v2::collections::make_collections_module;
use serial_test::serial;

#[test]
#[serial]
fn test_collections_module_creation() {
    let module = make_collections_module();
    assert_eq!(module.name, "collections");
}

#[test]
#[serial]
fn test_deque_class_exists() {
    let module = make_collections_module();
    let deque_class = module.getattr("deque");
    assert!(deque_class.is_some());
}

#[test]
#[serial]
fn test_deque_creation() {
    let module = make_collections_module();
    let deque_class = module.getattr("deque").unwrap();
    let result = deque_class.call(&[], &rustpython_v2::vm::new_pydict());
    assert!(result.is_ok());
}
