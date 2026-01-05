use rustpython_v2::time::make_time_module;
use serial_test::serial;

#[test]
#[serial]
fn test_time_module_creation() {
    let module = make_time_module();
    assert_eq!(module.name, "time");
}

#[test]
#[serial]
fn test_time_time_exists() {
    let module = make_time_module();
    let time_func = module.getattr("time");
    assert!(time_func.is_some());
}

#[test]
#[serial]
fn test_time_time_call() {
    let module = make_time_module();
    let time_func = module.getattr("time").unwrap();
    let result = time_func.call(&[], &rustpython_v2::vm::new_pydict());
    assert!(result.is_ok());
    
    if let Ok(value) = result {
        let repr = value.repr();
        assert!(!repr.is_empty());
    }
}
