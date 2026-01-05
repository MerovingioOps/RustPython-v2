use rustpython_v2::collections::PyDeque;
use rustpython_v2::types::PyInt;
use rustpython_v2::vm::downcast_ref;
use serial_test::serial;

#[test]
#[serial]
fn test_deque_new() {
    let deque_obj = PyDeque::new(None);
    assert_eq!(deque_obj.len(), Some(0));
}

#[test]
#[serial]
fn test_deque_append() {
    let deque_obj = PyDeque::new(None);
    let deque = downcast_ref::<rustpython_v2::collections::PyDeque>(&deque_obj).unwrap();
    let item = PyInt::new(42);
    deque.append(item);
    assert_eq!(deque_obj.len(), Some(1));
}

#[test]
#[serial]
fn test_deque_appendleft() {
    let deque_obj = PyDeque::new(None);
    let deque = downcast_ref::<rustpython_v2::collections::PyDeque>(&deque_obj).unwrap();
    let item1 = PyInt::new(1);
    let item2 = PyInt::new(2);
    deque.append(item1);
    deque.appendleft(item2);
    assert_eq!(deque_obj.len(), Some(2));
}

#[test]
#[serial]
fn test_deque_pop() {
    let deque_obj = PyDeque::new(None);
    let deque = downcast_ref::<rustpython_v2::collections::PyDeque>(&deque_obj).unwrap();
    let item = PyInt::new(42);
    deque.append(item);
    let popped = deque.pop();
    assert!(popped.is_some());
    assert_eq!(deque_obj.len(), Some(0));
}

#[test]
#[serial]
fn test_deque_popleft() {
    let deque_obj = PyDeque::new(None);
    let deque = downcast_ref::<rustpython_v2::collections::PyDeque>(&deque_obj).unwrap();
    let item = PyInt::new(42);
    deque.append(item);
    let popped = deque.popleft();
    assert!(popped.is_some());
    assert_eq!(deque_obj.len(), Some(0));
}

#[test]
#[serial]
fn test_deque_maxlen() {
    let deque_obj = PyDeque::new(Some(2));
    let deque = downcast_ref::<rustpython_v2::collections::PyDeque>(&deque_obj).unwrap();
    assert_eq!(deque.get_maxlen(), Some(2));
    
    let item1 = PyInt::new(1);
    let item2 = PyInt::new(2);
    let item3 = PyInt::new(3);
    
    deque.append(item1);
    deque.append(item2);
    deque.append(item3);
    
    assert_eq!(deque_obj.len(), Some(2));
}

#[test]
#[serial]
fn test_deque_repr() {
    let deque_obj = PyDeque::new(None);
    let repr = deque_obj.repr();
    assert!(repr.contains("deque"));
}
