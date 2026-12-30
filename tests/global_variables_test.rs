
use std::collections::HashMap;

use std::sync::{Arc, Mutex};
use rathena_script_lang_interpreter::lang::compiler;
use rathena_script_lang_interpreter::lang::value::Value;


use rathena_script_lang_interpreter::lang::vm::{DebugFlag, Vm};
use crate::common::{compile_script, Event, GlobalVariableEntry, VmHook};

mod common;

#[test]
fn char_variable_set_get() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile_script(r#"
    a$ = "hello world";
    set c, 2;
    setd "char_variable" + "$", "using setd";
    set getd("char_variable_set_getd" + "$"), "using set + getd";
    b = 1;
    vm_dump_var("a", a$);
    vm_dump_var("b", b);
    vm_dump_var("c", c);
    vm_dump_var("d", char_variable$);
    vm_dump_var("e", char_variable_set_getd$);
    vm_dump_var("f", getd("char_variable" + "$"));
    vm_dump_var("g", existing_variable); // Variable already exist in DB
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    let vm_hook = VmHook::new(Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    vm_hook.global_variable_store.lock().unwrap().push(GlobalVariableEntry {
        name: "existing_variable".to_string(),
        value: Value::Number(Some(11)),
        scope: "char_permanent".to_string(),
        index: None
    });
    // When
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(String::from("hello world"), events.lock().unwrap().get("a").unwrap().value.string_value().unwrap().clone());
    assert_eq!(String::from("hello world"), vm_hook.find_global_by_name_and_scope(&String::from("a$"), &String::from("char_permanent")).unwrap().value.string_value().unwrap().clone());
    assert_eq!(1, events.lock().unwrap().get("b").unwrap().value.number_value().unwrap().clone());
    assert_eq!(2, events.lock().unwrap().get("c").unwrap().value.number_value().unwrap().clone());
    assert_eq!(String::from("using setd"), events.lock().unwrap().get("d").unwrap().value.string_value().unwrap().clone());
    assert_eq!(String::from("using set + getd"), events.lock().unwrap().get("e").unwrap().value.string_value().unwrap().clone());
    assert_eq!(String::from("using setd"), events.lock().unwrap().get("f").unwrap().value.string_value().unwrap().clone());
    assert_eq!(11, events.lock().unwrap().get("g").unwrap().value.number_value().unwrap().clone());
}
#[test]
fn char_variable_plus_equal() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile_script(r#"
    a$ = "hello";
    a$ += " world";
    vm_dump_var("a", a$);
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new(Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    vm_hook.global_variable_store.lock().unwrap().iter().for_each(|entry| println!("{:?}", entry));
    assert_eq!(String::from("hello world"), events.lock().unwrap().get("a").unwrap().value.string_value().unwrap().clone());
}
#[test]
fn char_variable_array() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile_script(r#"
    setarray a$[0], "hello", "world";
    set b[0], 1;
    b[1] = 2;
    copyarray c$[2], a$[1], 1;
    vm_dump_var("array_a_size", getarraysize(a$));
    vm_dump_var("array_c_size", getarraysize(c$));
    vm_dump_var("a0", a$[0]);
    vm_dump_var("a1", a$[1]);
    vm_dump_var("c0", c$[2]);
    vm_dump_var("existing_array_3", existing_array[3]);
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    let vm_hook = VmHook::new(Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    vm_hook.global_variable_store.lock().unwrap().push(GlobalVariableEntry {
        name: "existing_array".to_string(),
        value: Value::Number(Some(11)),
        scope: "char_permanent".to_string(),
        index: Some(3)
    });vm_hook.global_variable_store.lock().unwrap().push(GlobalVariableEntry {
        name: "existing_array".to_string(),
        value: Value::Number(Some(12)),
        scope: "char_permanent".to_string(),
        index: Some(4)
    });
    // When
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    vm_hook.global_variable_store.lock().unwrap().iter().for_each(|entry| println!("{:?}", entry));
    assert_eq!(2, events.lock().unwrap().get("array_a_size").unwrap().value.number_value().unwrap().clone());
    assert_eq!(3, events.lock().unwrap().get("array_c_size").unwrap().value.number_value().unwrap().clone());
    assert_eq!(String::from("hello"), events.lock().unwrap().get("a0").unwrap().value.string_value().unwrap().clone());
    assert_eq!(String::from("world"), events.lock().unwrap().get("a1").unwrap().value.string_value().unwrap().clone());
    assert_eq!(String::from("world"), events.lock().unwrap().get("c0").unwrap().value.string_value().unwrap().clone());
    assert_eq!(11, events.lock().unwrap().get("existing_array_3").unwrap().value.number_value().unwrap().clone());
}

#[test]
fn deletearray_global_char_variable_array() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile_script(r#"
    setarray a$[0], "hello", "world";
    vm_dump_var("array_size", getarraysize(a$));
    vm_dump_var("a0", a$[0]);
    vm_dump_var("a1", a$[1]);
    deletearray a$[0], getarraysize(a$);
    vm_dump_var("array_size_after_delete", getarraysize(a$));
    vm_dump_var("a0_after_delete", a$[0]);
    vm_dump_var("a1_after_delete", a$[1]);
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    let vm_hook = VmHook::new(Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    // When
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    vm_hook.global_variable_store.lock().unwrap().iter().for_each(|entry| println!("{:?}", entry));
    assert_eq!(2, events.lock().unwrap().get("array_size").unwrap().value.number_value().unwrap().clone());
    assert_eq!(String::from("hello"), events.lock().unwrap().get("a0").unwrap().value.string_value().unwrap().clone());
    assert_eq!(String::from("world"), events.lock().unwrap().get("a1").unwrap().value.string_value().unwrap().clone());
    assert_eq!(0, events.lock().unwrap().get("array_size_after_delete").unwrap().value.number_value().unwrap().clone());
    assert_eq!("", events.lock().unwrap().get("a0_after_delete").unwrap().value.string_value().unwrap());
    assert_eq!("", events.lock().unwrap().get("a1_after_delete").unwrap().value.string_value().unwrap());
}


#[test]
fn global_array_get_ref() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile_script(r#"
    setarray a$[0], "hello", "world";
    nativeacceptingarrayref getglobalarrayref(a$);
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events;
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    let vm_hook = VmHook::new(Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    // When
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
}
#[test]
fn copyarray_to_a_global_array() {
    // Given
    let classes = compile_script(r#"
    .@h$[0] = "a";
    .@h$[2] = "c";
    setarray $a$[0], "1", "2", "3";
    copyarray $a$[1], $a$[0], 3;
    setarray @b$[0], "x", "y", "z";
    copyarray @b$[0], .@h$[0], 2;
    setarray #c$[0], "x", "y", "z";
    copyarray #c$[1], .@h$[0], 2;
    "#, compiler::DebugFlag::None.value()).unwrap();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    let vm_hook = VmHook::new(Box::new(|_| {}));
    // When
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    let entries = |name: &str, scope: &str| {
        let mut entries = vm_hook.find_global_array_entries(&name.to_string(), &scope.to_string()).iter()
            .map(|entry| (entry.index.unwrap(), entry.value.string_value().unwrap().clone())).collect::<Vec<(usize, String)>>();
        entries.sort();
        entries
    };
    let expected = |values: &[(usize, &str)]| values.iter().map(|(index, value)| (*index, value.to_string())).collect::<Vec<(usize, String)>>();
    assert_eq!(expected(&[(0, "1"), (1, "1"), (2, "2"), (3, "3")]), entries("a", "server_permanent"));
    assert_eq!(expected(&[(0, "a"), (2, "z")]), entries("b", "char_temporary"));
    assert_eq!(expected(&[(0, "x"), (1, "a")]), entries("c", "account_permanent"));
    assert_eq!(8, vm_hook.global_variable_store.lock().unwrap().len());
}

#[test]
fn getd_global_array_element() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile_script(r#"
    $a[1] = 2;
    vm_dump_var("a1", getd("$a[1]"));
    vm_dump_var("a0", getd("$a[0]"));
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    let vm_hook = VmHook::new(Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    // When
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(2, events.lock().unwrap().get("a1").unwrap().value.number_value().unwrap());
    assert_eq!(0, events.lock().unwrap().get("a0").unwrap().value.number_value().unwrap());
}

#[test]
fn variables_with_a_two_character_prefix() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile_script(r###"
    $a = 1;
    $@a = 2;
    #a = 3;
    ##a = 4;
    $b[1] = 10;
    $@b[1] = 20;
    #b[1] = 30;
    ##b[1] = 40;
    vm_dump_var("$a", $a);
    vm_dump_var("$@a", $@a);
    vm_dump_var("#a", #a);
    vm_dump_var("##a", ##a);
    vm_dump_var("$b", $b[1]);
    vm_dump_var("$@b", $@b[1]);
    vm_dump_var("#b", #b[1]);
    vm_dump_var("##b", ##b[1]);
    vm_dump_var("getd $a", getd("$a"));
    vm_dump_var("getd $@a", getd("$@a"));
    vm_dump_var("getd #a", getd("#a"));
    vm_dump_var("getd ##a", getd("##a"));
    vm_dump_var("getd $b", getd("$b[1]"));
    vm_dump_var("getd $@b", getd("$@b[1]"));
    vm_dump_var("getd #b", getd("#b[1]"));
    vm_dump_var("getd ##b", getd("##b[1]"));
    "###, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    let vm_hook = VmHook::new(Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    // When
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    for (name, value) in [("$a", 1), ("$@a", 2), ("#a", 3), ("##a", 4), ("$b", 10), ("$@b", 20), ("#b", 30), ("##b", 40)] {
        assert_eq!(value, events.lock().unwrap().get(name).unwrap().value.number_value().unwrap(), "{}", name);
        assert_eq!(value, events.lock().unwrap().get(&format!("getd {}", name)).unwrap().value.number_value().unwrap(), "getd {}", name);
    }
    let mut store = vm_hook.global_variable_store.lock().unwrap().iter()
        .map(|entry| (entry.name.clone(), entry.scope.clone(), entry.index, entry.value.number_value().unwrap()))
        .collect::<Vec<(String, String, Option<usize>, i32)>>();
    store.sort();
    let mut expected = [("$a", "server_permanent", None, 1), ("$@a", "server_temporary", None, 2), ("#a", "account_permanent", None, 3), ("##a", "account_permanent", None, 4),
        ("b", "server_permanent", Some(1), 10), ("b", "server_temporary", Some(1), 20), ("b", "account_permanent", Some(1), 30), ("#b", "account_permanent", Some(1), 40)]
        .iter().map(|(name, scope, index, value)| (name.to_string(), scope.to_string(), *index, *value)).collect::<Vec<(String, String, Option<usize>, i32)>>();
    expected.sort();
    assert_eq!(expected, store);
}
