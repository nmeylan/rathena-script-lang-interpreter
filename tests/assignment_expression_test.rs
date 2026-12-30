mod common;


use std::collections::HashMap;

use std::sync::{Arc, Mutex};

use rathena_script_lang_interpreter::lang::vm::{DebugFlag, Vm};
use common::Event;
use rathena_script_lang_interpreter::lang::compiler;
use rathena_script_lang_interpreter::lang::value::Value;


use crate::common::{compile_script, VmHook};


#[test]
fn simple_assigment() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    .@a$ = "hello world";
    vm_dump_var("a", .@a$);"#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(String::from("hello world"), events.lock().unwrap().get("a").unwrap().value.string_value().unwrap().clone());
}
#[test]
fn double_assigment() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    .@a$ = .@b$ = "hello world";
    vm_dump_var("a", .@a$);
    vm_dump_var("b", .@b$);
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(String::from("hello world"), events.lock().unwrap().get("a").unwrap().value.string_value().unwrap().clone());
    assert_eq!(String::from("hello world"), events.lock().unwrap().get("b").unwrap().value.string_value().unwrap().clone());
}

#[test]
fn assignment_in_parentheses_as_an_expression() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    .@n = 0;
    while ((.@s = .@n + 1) != 4) .@n++;
    vm_dump_var("s", .@s);
    vm_dump_var("n", .@n);
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(4, events.lock().unwrap().get("s").unwrap().value.number_value().unwrap().clone());
    assert_eq!(3, events.lock().unwrap().get("n").unwrap().value.number_value().unwrap().clone());
}

#[test]
fn hex_number() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    .@a = 0xE;
    vm_dump_var("a", .@a);
    vm_dump_var("b", .@a + 1);
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(14, events.lock().unwrap().get("a").unwrap().value.number_value().unwrap().clone());
    assert_eq!(15, events.lock().unwrap().get("b").unwrap().value.number_value().unwrap().clone());
}

#[test]
fn assigment_to_local_variable() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    .@a$ = "hello world";
    .@b$ = .@a$;
    vm_dump_var("a", .@a$);
    vm_dump_var("b", .@b$);
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(String::from("hello world"), events.lock().unwrap().get("a").unwrap().value.string_value().unwrap().clone());
    assert_eq!(String::from("hello world"), events.lock().unwrap().get("b").unwrap().value.string_value().unwrap().clone());
}

#[test]
fn assignment_with_string_concat() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    .@a$ = "hello" + " world " + 1;
    vm_dump_var("a", .@a$);"#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(String::from("hello world 1"), events.lock().unwrap().get("a").unwrap().value.string_value().unwrap().clone());
}
#[test]
fn assignment_with_complex_string_concat() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#" setarray .@Styles[1], 1;
    set .@Revert, 1;
    set .@Style, 1;
    setarray .@Styles[1], 10,20,30,4,5;
    set .@s,1;
    set .@menu$, " ~ Next (^0055FF"+((.@Style!=.@Styles[.@s])?.@Style+1:1)+"^000000): Jump to...: ~ Revert to original (^0055FF"+.@Revert+"^000000)";

    vm_dump_var("menu", .@menu$);"#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(String::from(" ~ Next (^0055FF2^000000): Jump to...: ~ Revert to original (^0055FF1^000000)"), events.lock().unwrap().get("menu").unwrap().value.string_value().unwrap().clone());
}

#[test]
fn assignment_with_number_operation() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    .@a = 1 + 1;
    .@b = 4 - 1;
    .@c = 4 * 2;
    .@d = 4 / 2;
    .@e = 3 % 2;
    .@i = 4 * .@c;
    .@f = 2 + 3 * 2;
    .@g = 1 + (2 + 3) * (2 + (10 / 2 + 7) * 2 + (2 + 2 * 3));
    .@h = 2 - 3 + 2 - 1 + (2 - 3 - 1 + 1);
    .@j = 1 << 4;
    .@k = 32 >> 1;
    set .@a1, 1 + 1;
    set .@b1, 4 - 1;
    set .@c1, 4 * 2;
    set .@d1, 4 / 2;
    set .@e1, 3 % 2;
    set(.@i1, 4 * .@c + 2);
    set .@f1, 2 + 3 * 2;
    set .@g1, 1 + (2 + 3) * (2 + (10 / 2 + 7) * 2 + (2 + 2 * 3));
    set .@h1, 2 - 3 + 2 - 1 + (2 - 3 - 1 + 1);
    vm_dump_locals();"#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    events.lock().unwrap().iter().for_each(|(k, v)| println!("{} = {}", k, v.value));
    assert_eq!(2, events.lock().unwrap().get("a").unwrap().value.number_value().unwrap().clone());
    assert_eq!(3, events.lock().unwrap().get("b").unwrap().value.number_value().unwrap().clone());
    assert_eq!(8, events.lock().unwrap().get("c").unwrap().value.number_value().unwrap().clone());
    assert_eq!(2, events.lock().unwrap().get("d").unwrap().value.number_value().unwrap().clone());
    assert_eq!(1, events.lock().unwrap().get("e").unwrap().value.number_value().unwrap().clone());
    assert_eq!(32, events.lock().unwrap().get("i").unwrap().value.number_value().unwrap().clone());
    assert_eq!(8, events.lock().unwrap().get("f").unwrap().value.number_value().unwrap().clone());
    assert_eq!(171, events.lock().unwrap().get("g").unwrap().value.number_value().unwrap().clone());
    assert_eq!(-1, events.lock().unwrap().get("h").unwrap().value.number_value().unwrap().clone());
    assert_eq!(16, events.lock().unwrap().get("j").unwrap().value.number_value().unwrap().clone());
    assert_eq!(16, events.lock().unwrap().get("k").unwrap().value.number_value().unwrap().clone());
    assert_eq!(2, events.lock().unwrap().get("a1").unwrap().value.number_value().unwrap().clone());
    assert_eq!(3, events.lock().unwrap().get("b1").unwrap().value.number_value().unwrap().clone());
    assert_eq!(8, events.lock().unwrap().get("c1").unwrap().value.number_value().unwrap().clone());
    assert_eq!(2, events.lock().unwrap().get("d1").unwrap().value.number_value().unwrap().clone());
    assert_eq!(1, events.lock().unwrap().get("e1").unwrap().value.number_value().unwrap().clone());
    assert_eq!(34, events.lock().unwrap().get("i1").unwrap().value.number_value().unwrap().clone());
    assert_eq!(8, events.lock().unwrap().get("f1").unwrap().value.number_value().unwrap().clone());
    assert_eq!(171, events.lock().unwrap().get("g1").unwrap().value.number_value().unwrap().clone());
    assert_eq!(-1, events.lock().unwrap().get("h1").unwrap().value.number_value().unwrap().clone());
}

#[test]
fn simple_re_assigment() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    .@a$ = "hello world";
    .@a$ = "hello wrld";
    vm_dump_var("a", .@a$);"#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(String::from("hello wrld"), events.lock().unwrap().get("a").unwrap().value.string_value().unwrap().clone());
}
#[test]
fn plus_equal_string_concat() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    .@a$ = "hello";
    .@a$ += " world";
    vm_dump_var("a", .@a$);"#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(String::from("hello world"), events.lock().unwrap().get("a").unwrap().value.string_value().unwrap().clone());
}
#[test]
fn plus_equal_num_addition() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    .@a = 1;
    .@a += 2;
    vm_dump_var("a", .@a);"#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(3_i32, events.lock().unwrap().get("a").unwrap().value.number_value().unwrap());
}

#[test]
fn setd_function() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    .@var_name$ = "var";
    .@full_variable_name$ = ".@my_" + .@var_name$ + "$";
    setd ".@my_" + .@var_name$ + "$", "hello_world";
    setd(".@my_" + .@var_name$ + 2 + "$", "hello_world2");
    setd(".@my_array$[" + 1 + "]", "hello_world array");
    for(.@i=0;.@i<10;.@i+=1) {
        setd ".@v" + .@i, .@i;
    }
    set .@set_with_getd_value$, getd(".@my_" + .@var_name$ + "$");
    vm_dump_locals();
    vm_dump_var("arraysize", getarraysize(.@my_array$));
    vm_dump_var("a", .@my_array$[1]);
    vm_dump_var("my_var_via_getd", getd(".@my_" + .@var_name$ + "$"));
    vm_dump_var("my_var_via_getd_with_variable", getd(.@full_variable_name$));
    vm_dump_var("array_via_getd", getd(".@my_array$[" + 1 + "]"));
    vm_dump_var("set_with_getd_value$", .@set_with_getd_value$);
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(String::from("hello_world"), events.lock().unwrap().get("my_var").unwrap().value.string_value().unwrap().clone());
    assert_eq!(String::from("hello_world"), events.lock().unwrap().get("my_var_via_getd").unwrap().value.string_value().unwrap().clone());
    assert_eq!(String::from("hello_world"), events.lock().unwrap().get("my_var_via_getd_with_variable").unwrap().value.string_value().unwrap().clone());
    assert_eq!(String::from("hello_world"), events.lock().unwrap().get("set_with_getd_value").unwrap().value.string_value().unwrap().clone());
    assert_eq!(String::from("hello_world2"), events.lock().unwrap().get("my_var2").unwrap().value.string_value().unwrap().clone());
    assert_eq!(0, events.lock().unwrap().get("v0").unwrap().value.number_value().unwrap().clone());
    assert_eq!(9, events.lock().unwrap().get("v9").unwrap().value.number_value().unwrap().clone());
    assert_eq!(String::from("hello_world array"), events.lock().unwrap().get("a").unwrap().value.string_value().unwrap().clone());
    assert_eq!(String::from("hello_world array"), events.lock().unwrap().get("array_via_getd").unwrap().value.string_value().unwrap().clone());
    assert_eq!(2, events.lock().unwrap().get("arraysize").unwrap().value.number_value().unwrap().clone());
}
#[test]
fn set_with_getd_function() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    .@one = 1;
    set getd(".@"+"set_with_getd"), 2;
    setd(".@"+"setd", 2);
    vm_dump_var("set_with_getd", .@set_with_getd);
    vm_dump_var("set_with_getd_1", getd(".@set_with_getd"));
    vm_dump_var("setd", .@setd);
    vm_dump_var("setd_1", getd(".@setd"));
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(2, events.lock().unwrap().get("set_with_getd").unwrap().value.number_value().unwrap().clone());
    assert_eq!(2, events.lock().unwrap().get("set_with_getd_1").unwrap().value.number_value().unwrap().clone());
    assert_eq!(2, events.lock().unwrap().get("setd").unwrap().value.number_value().unwrap().clone());
    assert_eq!(2, events.lock().unwrap().get("setd_1").unwrap().value.number_value().unwrap().clone());
}
#[test]
fn setd_function_error_wrong_type() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    .@var_name$ = "var";
    setd ".@my_" + .@var_name$, "hello_world";
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events;
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    let runtime_error = Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).err().unwrap();
    // Then
    assert_eq!(r#"tried to assign a String to a variable declared as Number
_MainScript 4:4.
l4	    setd ".@my_" + .@var_name$, "hello_world";
	    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^

0: _main
	at _MainScript(_MainScript:4)"#, runtime_error.to_string().trim());
}

#[test]
fn setd_function_error_undefined_variable() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    .@var_name$ = "var";
    setd ".@my_" + .@var_name$, 1;
    println(.@a);
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events;
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    let runtime_error = Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).err().unwrap();
    // Then
    assert_eq!(r#"Variable is not declared in local scope
_MainScript 5:12.
l5	    println(.@a);
	            ^^^"#, runtime_error.to_string().trim());
}

#[test]
fn input_assign_variable() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    input .@a$;
    vm_dump_var("a", .@a$);
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(String::from("Hello world from input"), events.lock().unwrap().get("a").unwrap().value.string_value().unwrap().clone());
}

#[test]
fn inc_then_load() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    .@a = 0;
    vm_dump_var("a", ++.@a);
    vm_dump_var("b", .@a);
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(1, events.lock().unwrap().get("a").unwrap().value.number_value().unwrap().clone());
    assert_eq!(1, events.lock().unwrap().get("b").unwrap().value.number_value().unwrap().clone());
}
#[test]
fn load_then_inc() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    .@a = 0;
    vm_dump_var("a", .@a++);
    vm_dump_var("b", .@a);
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(0, events.lock().unwrap().get("a").unwrap().value.number_value().unwrap().clone());
    assert_eq!(1, events.lock().unwrap().get("b").unwrap().value.number_value().unwrap().clone());
}

#[test]
fn variables_with_same_name_and_different_type() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let names = ["a", "module", "count", "item", "name", "value"];
    let prefixes = [".@", ".", "'"];
    let mut assignments = String::new();
    let mut reads = String::new();
    for prefix in prefixes {
        for name in names {
            let variable = format!("{prefix}{name}");
            assignments.push_str(&format!("{variable} = 5; {variable}$ = \"text\";\n"));
            reads.push_str(&format!("vm_dump_var(\"{variable}\", {variable}); vm_dump_var(\"{variable}$\", {variable}$);\n"));
        }
    }
    for name in names {
        let variable = format!(".@input_{name}");
        assignments.push_str(&format!("{variable}$ = \"text\"; input {variable}; if ({variable} > 5) {variable} = 5;\n"));
        reads.push_str(&format!("vm_dump_var(\"{variable}\", {variable}); vm_dump_var(\"{variable}$\", {variable}$);\n"));
    }
    let script = compile_script(&format!("{assignments}{reads}"), compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    let events = events.lock().unwrap();
    for prefix in [".@", ".", "'", ".@input_"] {
        for name in names {
            let variable = format!("{prefix}{name}");
            assert_eq!(Value::new_number(5), events.get(&variable).unwrap().value, "{variable}");
            assert_eq!(Value::new_string("text".to_string()), events.get(&format!("{variable}$")).unwrap().value, "{variable}$");
        }
    }
}

#[test]
fn variable_name_starting_with_a_digit_or_reserved_word() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    .@3rd = 3;
    $2012_x = 2012;
    .@end = 5;
    .@end = .@end + 1;
    .@shop$ = "shop";
    explode(.@2nd$, "a:b", ":");
    vm_dump_var("3rd", .@3rd);
    vm_dump_var("2012_x", $2012_x);
    vm_dump_var("end", .@end);
    vm_dump_var("shop", .@shop$);
    vm_dump_var("2nd", .@2nd$[1]);
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    let events = events.lock().unwrap();
    assert_eq!(Value::new_number(3), events.get("3rd").unwrap().value);
    assert_eq!(Value::new_number(2012), events.get("2012_x").unwrap().value);
    assert_eq!(Value::new_number(6), events.get("end").unwrap().value);
    assert_eq!(Value::new_string("shop".to_string()), events.get("shop").unwrap().value);
    assert_eq!("b", events.get("2nd").unwrap().value.string_value().unwrap());
}

#[test]
fn set_as_an_expression() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    function three {
        return 3;
    }
    if (set(.@a, three()) > 0) .@in_condition = 1;
    .@b = 1 + set(.@c, 4);
    .@d = 2 * set(getd(".@e"), 5);
    .@f[0] = 1;
    .@g = set(.@f[getarraysize(.@f)], 5);
    vm_dump_var("a", .@a);
    vm_dump_var("in_condition", .@in_condition);
    vm_dump_var("b", .@b);
    vm_dump_var("c", .@c);
    vm_dump_var("d", .@d);
    vm_dump_var("e", .@e);
    vm_dump_var("g", .@g);
    vm_dump_var("f1", .@f[1]);
    vm_dump_var("f_size", getarraysize(.@f));
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(3, events.lock().unwrap().get("a").unwrap().value.number_value().unwrap().clone());
    assert_eq!(1, events.lock().unwrap().get("in_condition").unwrap().value.number_value().unwrap().clone());
    assert_eq!(5, events.lock().unwrap().get("b").unwrap().value.number_value().unwrap().clone());
    assert_eq!(4, events.lock().unwrap().get("c").unwrap().value.number_value().unwrap().clone());
    assert_eq!(10, events.lock().unwrap().get("d").unwrap().value.number_value().unwrap().clone());
    assert_eq!(5, events.lock().unwrap().get("e").unwrap().value.number_value().unwrap().clone());
    assert_eq!(5, events.lock().unwrap().get("g").unwrap().value.number_value().unwrap().clone());
    assert_eq!(5, events.lock().unwrap().get("f1").unwrap().value.number_value().unwrap().clone());
    assert_eq!(2, events.lock().unwrap().get("f_size").unwrap().value.number_value().unwrap().clone());
}

#[test]
fn scalar_whose_assignment_never_ran() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    function echo {
        return getarg(0);
    }
    function local_of_function {
        if (0) .@r = 1;
        return .@r;
    }
    if (0) {
        .@n = 1; .@s$ = "a"; .n = 1; .s$ = "a"; 'n = 1; 's$ = "a";
        .@add = 1; .@inc = 1; .@post = 1; .@dec = 1; .add = 1; .inc = 1; 'add = 1; 'inc = 1; .@value = 1;
    }
    vm_dump_var("expression", .@n + 2);
    vm_dump_var("expression_s", .@s$ + "b");
    vm_dump_var("vm_native", getstrlen(.@s$) + pow(.@n, 1));
    vm_dump_var("host_native", .@n);
    vm_dump_var("host_native_s", .@s$);
    vm_dump_var("npc", .n);
    vm_dump_var("npc_s", .s$);
    vm_dump_var("instance", 'n);
    vm_dump_var("instance_s", 's$);
    vm_dump_var("argument", echo(.@n));
    vm_dump_var("argument_s", echo(.s$));
    vm_dump_var("return", local_of_function());
    .@add += 4;
    .add += 4;
    'add += 4;
    .@inc++;
    .inc++;
    'inc++;
    .@dec--;
    vm_dump_var("post", .@post++);
    vm_dump_var("value", ++.@value);
    vm_dump_var("add", .@add);
    vm_dump_var("npc_add", .add);
    vm_dump_var("instance_add", 'add);
    vm_dump_var("inc", .@inc);
    vm_dump_var("npc_inc", .inc);
    vm_dump_var("instance_inc", 'inc);
    vm_dump_var("dec", .@dec);
    vm_dump_var("post_after", .@post);
    vm_dump_var("getd", getd(".@n"));
    vm_dump_var("getd_s", getd(".@s$"));
    vm_dump_var("getd_npc", getd(".n"));
    vm_dump_var("getd_instance", getd("'s$"));
    vm_dump_var("getd_undeclared", getd(".@x1"));
    vm_dump_var("getd_undeclared_s", getd(".@x1$"));
    vm_dump_var("getvariableofnpc", getvariableofnpc(.n, "_MainScript"));
    vm_dump_var("getvariableofnpc_s", getvariableofnpc(.s$, "_MainScript"));
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    let string = |name: &str| events.lock().unwrap().get(name).unwrap().value.string_value().unwrap().clone();
    let number = |name: &str| events.lock().unwrap().get(name).unwrap().value.number_value().unwrap();
    assert_eq!(2, number("expression"));
    assert_eq!("b", string("expression_s"));
    assert_eq!(0, number("vm_native"));
    assert_eq!(0, number("host_native"));
    assert_eq!("", string("host_native_s"));
    assert_eq!(0, number("npc"));
    assert_eq!("", string("npc_s"));
    assert_eq!(0, number("instance"));
    assert_eq!("", string("instance_s"));
    assert_eq!(0, number("argument"));
    assert_eq!("", string("argument_s"));
    assert_eq!(0, number("return"));
    assert_eq!(0, number("post"));
    assert_eq!(1, number("value"));
    assert_eq!(4, number("add"));
    assert_eq!(4, number("npc_add"));
    assert_eq!(4, number("instance_add"));
    assert_eq!(1, number("inc"));
    assert_eq!(1, number("npc_inc"));
    assert_eq!(1, number("instance_inc"));
    assert_eq!(-1, number("dec"));
    assert_eq!(1, number("post_after"));
    assert_eq!(0, number("getd"));
    assert_eq!("", string("getd_s"));
    assert_eq!(0, number("getd_npc"));
    assert_eq!("", string("getd_instance"));
    assert_eq!(0, number("getd_undeclared"));
    assert_eq!("", string("getd_undeclared_s"));
    assert_eq!(0, number("getvariableofnpc"));
    assert_eq!("", string("getvariableofnpc_s"));
}

#[test]
fn variable_without_assignment_in_the_label_or_in_the_npc() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = crate::common::compile(r#"
    - script Reader -1, {
        .@n = 5;
        .@s$ = "x";
        .@a[1] = 7;
        callsub L_Sub;
        vm_dump_var("main_n", .@n);
        vm_dump_var("main_s", .@s$);
        vm_dump_var("main_a", .@a[1]);
        vm_dump_var("main_v", .v);
        vm_dump_var("main_v_s", .v$);
        vm_dump_var("main_w", .w[1]);
        vm_dump_var("main_i", 'i);
        vm_dump_var("main_j", 'j$[2]);
        vm_dump_var("other_npc", getvariableofnpc(.none, "Other"));
        vm_dump_var("other_npc_s", getvariableofnpc(.none$, "Other"));
        vm_dump_var("other_npc_element", getvariableofnpc(.none[1], "Other"));
        end;
    L_Sub:
        vm_dump_var("label_n", .@n);
        vm_dump_var("label_s", .@s$);
        vm_dump_var("label_a", .@a[1]);
        vm_dump_var("label_v", .v);
        vm_dump_var("label_w", .w[1]);
        vm_dump_var("label_i", 'i);
        return;
    OnInit:
        vm_dump_var("init_n", .@n);
        vm_dump_var("init_a", .@a[1]);
        vm_dump_var("init_v", .v);
        vm_dump_var("init_w", .w[1]);
        vm_dump_var("init_other_npc", getvariableofnpc(.none, "Other"));
        end;
    }
    - script Other -1, {
        end;
    }
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    let (class_reference, instance_reference) = Vm::create_instance(vm.clone(), "Reader".to_string(), Box::new(&vm_hook), vec![]).unwrap();
    Vm::run_main_function(vm, class_reference, instance_reference, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    let string = |name: &str| events.lock().unwrap().get(name).unwrap().value.string_value().unwrap().clone();
    let number = |name: &str| events.lock().unwrap().get(name).unwrap().value.number_value().unwrap();
    assert_eq!(0, number("init_n"));
    assert_eq!(0, number("init_a"));
    assert_eq!(0, number("init_v"));
    assert_eq!(0, number("init_w"));
    assert_eq!(0, number("init_other_npc"));
    assert_eq!(0, number("label_n"));
    assert_eq!("", string("label_s"));
    assert_eq!(0, number("label_a"));
    assert_eq!(0, number("label_v"));
    assert_eq!(0, number("label_w"));
    assert_eq!(0, number("label_i"));
    assert_eq!(5, number("main_n"));
    assert_eq!("x", string("main_s"));
    assert_eq!(7, number("main_a"));
    assert_eq!(0, number("main_v"));
    assert_eq!("", string("main_v_s"));
    assert_eq!(0, number("main_w"));
    assert_eq!(0, number("main_i"));
    assert_eq!("", string("main_j"));
    assert_eq!(0, number("other_npc"));
    assert_eq!("", string("other_npc_s"));
    assert_eq!(0, number("other_npc_element"));
}
