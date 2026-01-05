use rustpython_v2::os::make_os_module;
use serial_test::serial;

#[test]
#[serial]
fn test_os_module_creation() {
    let module = make_os_module();
    assert_eq!(module.name, "os");
}

#[test]
#[serial]
fn test_os_environ_exists() {
    let module = make_os_module();
    let environ = module.getattr("environ");
    assert!(environ.is_some());
}

#[test]
#[serial]
fn test_os_getenv_exists() {
    let module = make_os_module();
    let getenv = module.getattr("getenv");
    assert!(getenv.is_some());
}

#[test]
#[serial]
fn test_os_putenv_exists() {
    let module = make_os_module();
    let putenv = module.getattr("putenv");
    assert!(putenv.is_some());
}

#[test]
#[serial]
fn test_os_unsetenv_exists() {
    let module = make_os_module();
    let unsetenv = module.getattr("unsetenv");
    assert!(unsetenv.is_some());
}
