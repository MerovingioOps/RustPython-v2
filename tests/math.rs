use rustpython_v2::math::make_math_module;
use rustpython_v2::types::{PyInt, PyFloat};
use serial_test::serial;

#[test]
#[serial]
fn test_math_module_creation() {
    let module = make_math_module();
    assert_eq!(module.name, "math");
}

#[test]
#[serial]
fn test_math_sqrt_exists() {
    let module = make_math_module();
    let sqrt = module.getattr("sqrt");
    assert!(sqrt.is_some());
}

#[test]
#[serial]
fn test_math_floor_exists() {
    let module = make_math_module();
    let floor = module.getattr("floor");
    assert!(floor.is_some());
}

#[test]
#[serial]
fn test_math_sqrt_call() {
    let module = make_math_module();
    let sqrt = module.getattr("sqrt").unwrap();
    let arg = PyInt::new(4);
    let result = sqrt.call(&[arg], &rustpython_v2::vm::new_pydict());
    assert!(result.is_ok());
}

#[test]
#[serial]
fn test_math_floor_call() {
    let module = make_math_module();
    let floor = module.getattr("floor").unwrap();
    let arg = PyFloat::new(3.7);
    let result = floor.call(&[arg], &rustpython_v2::vm::new_pydict());
    assert!(result.is_ok());
}
