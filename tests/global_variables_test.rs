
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
    assert_eq!(expected(&[(0, "1"), (1, "1"), (2, "2"), (3, "3")]), entries("a$", "server_permanent"));
    assert_eq!(expected(&[(0, "a"), (2, "z")]), entries("b$", "char_temporary"));
    assert_eq!(expected(&[(0, "x"), (1, "a")]), entries("c$", "account_permanent"));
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

#[test]
fn deletearray_global_array_from_the_middle() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile_script(r#"
    setarray $a$[0], "1", "2", "3", "4", "5";
    setarray @b[0], 1, 2, 3, 4, 5, 6;
    #c[1] = 1;
    #c[3] = 3;
    #c[5] = 5;
    deletearray $a$[1], 3;
    deletearray @b[0], 2;
    deletearray #c[0], 1;
    vm_dump_var("a", getarraysize($a$));
    vm_dump_var("b", getarraysize(@b));
    vm_dump_var("c", getarraysize(#c));
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    let vm_hook = VmHook::new(Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    // When
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(2, events.lock().unwrap().get("a").unwrap().value.number_value().unwrap());
    assert_eq!(4, events.lock().unwrap().get("b").unwrap().value.number_value().unwrap());
    assert_eq!(5, events.lock().unwrap().get("c").unwrap().value.number_value().unwrap());
    let mut store = vm_hook.global_variable_store.lock().unwrap().iter()
        .map(|entry| (entry.name.clone(), entry.scope.clone(), entry.index.unwrap(), entry.value.clone()))
        .collect::<Vec<(String, String, usize, Value)>>();
    store.sort_by_key(|(name, scope, index, _)| (name.clone(), scope.clone(), *index));
    let string = |value: &str| Value::new_string(value.to_string());
    let expected = vec![
        ("a$", "server_permanent", 0, string("1")), ("a$", "server_permanent", 1, string("5")),
        ("b", "char_temporary", 0, Value::new_number(3)), ("b", "char_temporary", 1, Value::new_number(4)),
        ("b", "char_temporary", 2, Value::new_number(5)), ("b", "char_temporary", 3, Value::new_number(6)),
        ("c", "account_permanent", 0, Value::new_number(1)), ("c", "account_permanent", 2, Value::new_number(3)),
        ("c", "account_permanent", 4, Value::new_number(5)),
    ].into_iter().map(|(name, scope, index, value)| (name.to_string(), scope.to_string(), index, value)).collect::<Vec<(String, String, usize, Value)>>();
    assert_eq!(expected, store);
}

#[test]
fn global_array_of_another_player_is_not_visible() {
    // Given
    let events_a = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let events_b = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let mut classes = compile_script(r#"
    setarray @a[0], 1, 2;
    vm_dump_var("a", @a[0] + countitem(501));
    vm_dump_var("size_a", getarraysize(@a));
    "#, compiler::DebugFlag::None.value()).unwrap();
    classes.extend(compiler::Compiler::compile_script("_PlayerB".to_string(), r#"
    @a[5] = 7;
    deletearray @a[5], 1;
    @a[3] = 9;
    vm_dump_var("b0", @a[0]);
    vm_dump_var("size_b", getarraysize(@a));
    "#, "native_functions_list.txt", compiler::DebugFlag::None.value()).unwrap());
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    let events_b_clone = events_b.clone();
    let vm_hook_b = Arc::new(VmHook::new(Box::new(move |e| { events_b_clone.lock().unwrap().insert(e.name.clone(), e); })));
    let vm_hook_b_clone = vm_hook_b.clone();
    let events_a_clone = events_a.clone();
    // Player B runs while player A evaluates countitem
    let vm_hook_a = VmHook::new_with_custom_handler(Box::new(move |e| { events_a_clone.lock().unwrap().insert(e.name.clone(), e); }),
        Box::new(move |name, thread| {
            if name == "countitem" {
                Vm::repl_on_registered_class(thread.vm.clone(), "_PlayerB", Box::new(vm_hook_b_clone.as_ref()), vec![]).unwrap();
                thread.push_constant_on_stack(Value::new_number(100));
                return false;
            }
            true
        }));
    // When
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook_a));
    Vm::execute_main_script(vm, Box::new(&vm_hook_a), vec![]).unwrap();
    // Then
    assert_eq!(101, events_a.lock().unwrap().get("a").unwrap().value.number_value().unwrap());
    assert_eq!(2, events_a.lock().unwrap().get("size_a").unwrap().value.number_value().unwrap());
    assert_eq!(0, events_b.lock().unwrap().get("b0").unwrap().value.number_value().unwrap());
    assert_eq!(4, events_b.lock().unwrap().get("size_b").unwrap().value.number_value().unwrap());
    let store_b = vm_hook_b.global_variable_store.lock().unwrap().clone();
    assert_eq!(vec![GlobalVariableEntry { name: "a".to_string(), value: Value::new_number(9), scope: "char_temporary".to_string(), index: Some(3) }], store_b);
}

#[test]
fn global_array_changed_inside_an_expression() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile_script(r#"
    function f {
        deletearray $a[0], 1;
        return 0;
    }
    setarray $a[0], 10, 20, 30;
    vm_dump_var("read", $a[f()]);
    $a[f()] = 5;
    vm_dump_var("size", getarraysize($a));
    vm_dump_var("a0", $a[0]);
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    let vm_hook = VmHook::new(Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    // When
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(20, events.lock().unwrap().get("read").unwrap().value.number_value().unwrap());
    assert_eq!(1, events.lock().unwrap().get("size").unwrap().value.number_value().unwrap());
    assert_eq!(5, events.lock().unwrap().get("a0").unwrap().value.number_value().unwrap());
    assert_eq!(vec![GlobalVariableEntry { name: "a".to_string(), value: Value::new_number(5), scope: "server_permanent".to_string(), index: Some(0) }],
               vm_hook.global_variable_store.lock().unwrap().clone());
}

#[test]
fn server_array_set_in_on_init_with_a_host_that_does_not_store_it() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let mut classes = crate::common::compile(r#"
    - script My class -1, {
        end;
        OnInit:
            setarray $a[0], 1, 2;
            setarray $@b$[0], "x", "y";
            end;
    }
    "#, compiler::DebugFlag::None.value()).unwrap();
    classes.extend(compile_script(r#"
    vm_dump_var("a", $a[1]);
    vm_dump_var("b", $@b$[0]);
    vm_dump_var("size", getarraysize($a));
    "#, compiler::DebugFlag::None.value()).unwrap());
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    let host_ignoring_arrays = VmHook::new_with_custom_handler(Box::new(|_| {}),
        Box::new(|name, _| !["getglobalarray", "setglobalarray", "removeitemsglobalarray"].contains(&name.as_str())));
    let events_clone = events.clone();
    let vm_hook = VmHook::new(Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    // When
    Vm::bootstrap(vm.clone(), classes, Box::new(&host_ignoring_arrays));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(2, events.lock().unwrap().get("a").unwrap().value.number_value().unwrap());
    assert_eq!(String::from("x"), events.lock().unwrap().get("b").unwrap().value.string_value().unwrap().clone());
    assert_eq!(2, events.lock().unwrap().get("size").unwrap().value.number_value().unwrap());
}

#[test]
fn arrays_of_a_player_are_freed_at_the_end_of_the_thread() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile_script(r#"
    $a[0] = 1;
    @b[0] = 2;
    #c[0] = 3;
    d[0] = 4;
    vm_dump_var("a", getglobalarrayref($a));
    vm_dump_var("b", getglobalarrayref(@b));
    vm_dump_var("c", getglobalarrayref(#c));
    vm_dump_var("d", getglobalarrayref(d));
    .@r = rand(1);
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    let vm_hook = VmHook::new(Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    // When
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    let result = Vm::execute_main_script(vm.clone(), Box::new(&vm_hook), vec![]);
    // Then
    assert!(result.is_err());
    let is_in_heap = |name: &str| {
        let (owner_reference, reference) = events.lock().unwrap().get(name).unwrap().value.reference_value().unwrap();
        vm.array_from_heap_reference(owner_reference, reference).is_ok()
    };
    assert!(is_in_heap("a"));
    assert!(!is_in_heap("b"));
    assert!(!is_in_heap("c"));
    assert!(!is_in_heap("d"));
}

#[test]
fn string_array_and_number_array_have_different_names_in_the_host() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile_script(r###"
    c[0] = 1;
    c$[0] = "c";
    @c[0] = 2;
    @c$[0] = "@c";
    #c[0] = 3;
    #c$[0] = "#c";
    ##c[0] = 4;
    ##c$[0] = "##c";
    $c[0] = 5;
    $c$[0] = "$c";
    $@c[0] = 6;
    $@c$[0] = "$@c";
    vm_dump_var("c", c[0]);
    vm_dump_var("c$", c$[0]);
    vm_dump_var("@c", @c[0]);
    vm_dump_var("@c$", @c$[0]);
    vm_dump_var("#c", #c[0]);
    vm_dump_var("#c$", #c$[0]);
    vm_dump_var("##c", ##c[0]);
    vm_dump_var("##c$", ##c$[0]);
    vm_dump_var("$c", $c[0]);
    vm_dump_var("$c$", $c$[0]);
    vm_dump_var("$@c", $@c[0]);
    vm_dump_var("$@c$", $@c$[0]);
    "###, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    let vm_hook = VmHook::new(Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    // When
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    for (name, value) in [("c", 1), ("@c", 2), ("#c", 3), ("##c", 4), ("$c", 5), ("$@c", 6)] {
        assert_eq!(value, events.lock().unwrap().get(name).unwrap().value.number_value().unwrap(), "{}", name);
        assert_eq!(&name.to_string(), events.lock().unwrap().get(&format!("{}$", name)).unwrap().value.string_value().unwrap(), "{}$", name);
    }
    let mut store = vm_hook.global_variable_store.lock().unwrap().iter()
        .map(|entry| (entry.name.clone(), entry.scope.clone()))
        .collect::<Vec<(String, String)>>();
    store.sort();
    let mut expected = [("c", "char_permanent"), ("c$", "char_permanent"), ("c", "char_temporary"), ("c$", "char_temporary"),
        ("c", "account_permanent"), ("c$", "account_permanent"), ("#c", "account_permanent"), ("#c$", "account_permanent"),
        ("c", "server_permanent"), ("c$", "server_permanent"), ("c", "server_temporary"), ("c$", "server_temporary")]
        .iter().map(|(name, scope)| (name.to_string(), scope.to_string())).collect::<Vec<(String, String)>>();
    expected.sort();
    assert_eq!(expected, store);
}
