
use std::collections::HashMap;

use std::sync::{Arc, Mutex};
use rathena_script_lang_interpreter::lang::compiler;


use rathena_script_lang_interpreter::lang::vm::{DebugFlag, Vm};

use crate::common::{compile_script, Event, VmHook};

mod common;


#[test]
fn simple_array_assignment() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    .@a$[0] = "hello";
    .@a$[1] = "world";
    .@b$ = .@a$[0] + " " + .@a$[1];
    .@c$ = add_s(.@a$[0]);

    function add_s {
        .@local$ = getarg(0) + "s";
        return .@local$;
    }

    vm_dump_var("a0", .@a$[0]);
    vm_dump_var("a1", .@a$[1]);
    vm_dump_var("b", .@b$);
    vm_dump_var("c", .@c$);
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(String::from("hello"), events.lock().unwrap().get("a0").unwrap().value.string_value().unwrap().clone());
    assert_eq!(String::from("world"), events.lock().unwrap().get("a1").unwrap().value.string_value().unwrap().clone());
    assert_eq!(String::from("hello world"), events.lock().unwrap().get("b").unwrap().value.string_value().unwrap().clone());
    assert_eq!(String::from("hellos"), events.lock().unwrap().get("c").unwrap().value.string_value().unwrap().clone());
}

#[test]
fn getarraysize_should_array_size() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    .@a$[0] = "hello";
    .@a$[1] = "world";
    .@b$[3] = "world";
    .@a_len = getarraysize(.@a$);
    .@b_len = getarraysize(.@b$);
    vm_dump_var("a_len", .@a_len);
    vm_dump_var("b_len", .@b_len);
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(2, events.lock().unwrap().get("a_len").unwrap().value.number_value().unwrap().clone());
    assert_eq!(4, events.lock().unwrap().get("b_len").unwrap().value.number_value().unwrap().clone());
}

#[test]
fn cleararray() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    .@a$[0] = "hello";
    .@b[0] = 1;
    .@b[1] = 1;
    cleararray(.@a$[0], "world", 10);
    cleararray(.@b[1], 2, 10);
    vm_dump_var("a_len", getarraysize(.@a$));
    vm_dump_var("b_len", getarraysize(.@b));
    vm_dump_var("a0", .@a$[0]);
    vm_dump_var("b0", .@b[0]);
    vm_dump_var("b1", .@b[1]);
    vm_dump_var("a9", .@a$[9]);
    vm_dump_var("b10", .@b[10]);
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(10, events.lock().unwrap().get("a_len").unwrap().value.number_value().unwrap().clone());
    assert_eq!(11, events.lock().unwrap().get("b_len").unwrap().value.number_value().unwrap().clone());
    assert_eq!("world", events.lock().unwrap().get("a0").unwrap().value.string_value().unwrap().clone());
    assert_eq!("world", events.lock().unwrap().get("a9").unwrap().value.string_value().unwrap().clone());
    assert_eq!(1, events.lock().unwrap().get("b0").unwrap().value.number_value().unwrap().clone());
    assert_eq!(2, events.lock().unwrap().get("b1").unwrap().value.number_value().unwrap().clone());
    assert_eq!(2, events.lock().unwrap().get("b10").unwrap().value.number_value().unwrap().clone());
}

#[test]
fn setarray() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    .@c$ = "toto";
    setarray .@a$[0], "hello", "world", .@c$;
    setarray(.@b[1], 1, 2, 3);
    setarray .@x[1], 1;
    vm_dump_var("a_len", getarraysize(.@a$));
    vm_dump_var("b_len", getarraysize(.@b));
    vm_dump_var("a0", .@a$[0]);
    vm_dump_var("a1", .@a$[1]);
    vm_dump_var("b1", .@b[1]);
    vm_dump_var("b2", .@b[2]);
    vm_dump_var("x1", .@x[1]);
    .@two = 2;
    vm_dump_var("b3", .@b[.@two + 1]);
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(3, events.lock().unwrap().get("a_len").unwrap().value.number_value().unwrap().clone());
    assert_eq!(4, events.lock().unwrap().get("b_len").unwrap().value.number_value().unwrap().clone());
    assert_eq!("hello", events.lock().unwrap().get("a0").unwrap().value.string_value().unwrap().clone());
    assert_eq!("world", events.lock().unwrap().get("a1").unwrap().value.string_value().unwrap().clone());
    assert_eq!(1, events.lock().unwrap().get("b1").unwrap().value.number_value().unwrap().clone());
    assert_eq!(2, events.lock().unwrap().get("b2").unwrap().value.number_value().unwrap().clone());
    assert_eq!(3, events.lock().unwrap().get("b3").unwrap().value.number_value().unwrap().clone());
    assert_eq!(1, events.lock().unwrap().get("x1").unwrap().value.number_value().unwrap().clone());
}
#[test]
fn getelementofarray() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    function plus_one_to_array_elem_0 {
        return getelementofarray(getarg(0), 0) + 1;
    }
    setarray .@b[0], 1, 2, 3;
    .@c = plus_one_to_array_elem_0(.@b);
    .@d = getelementofarray(.@b, 2);
    vm_dump_var("two", .@c);
    vm_dump_var("three", .@d);
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(2, events.lock().unwrap().get("two").unwrap().value.number_value().unwrap().clone());
    assert_eq!(3, events.lock().unwrap().get("three").unwrap().value.number_value().unwrap().clone());
}

#[test]
fn deletearray() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    setarray(.@b[1], 1, 2, 3, 4,5);
    deletearray(.@b[0], 1);
    vm_dump_var("b_0_after_first_delete", .@b[0]);
    vm_dump_var("b_2_after_first_delete", .@b[2]);
    vm_dump_var("b_len_after_first_delete", getarraysize(.@b));

    deletearray .@b[3], 100;
    vm_dump_var("b_0_after_second_delete", .@b[0]);
    vm_dump_var("b_2_after_second_delete", .@b[2]);
    vm_dump_var("b_len_after_second_delete", getarraysize(.@b));
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(1, events.lock().unwrap().get("b_0_after_first_delete").unwrap().value.number_value().unwrap().clone());
    assert_eq!(3, events.lock().unwrap().get("b_2_after_first_delete").unwrap().value.number_value().unwrap().clone());
    assert_eq!(5, events.lock().unwrap().get("b_len_after_first_delete").unwrap().value.number_value().unwrap().clone());
    assert_eq!(1, events.lock().unwrap().get("b_0_after_second_delete").unwrap().value.number_value().unwrap().clone());
    assert_eq!(3, events.lock().unwrap().get("b_2_after_second_delete").unwrap().value.number_value().unwrap().clone());
    assert_eq!(3, events.lock().unwrap().get("b_len_after_second_delete").unwrap().value.number_value().unwrap().clone());
}

#[test]
fn deletearray_from_the_middle_of_an_array() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    setarray .@a$[0], "1", "2", "3", "4", "5";
    deletearray(.@a$[1], 3);
    vm_dump_var("a", implode(.@a$, "|"));
    setarray .@b$[0], "1", "2", "3", "4", "5";
    deletearray .@b$[3], 1;
    vm_dump_var("b", implode(.@b$, "|"));
    setarray .@c$[0], "1", "2", "3", "4", "5";
    deletearray .@c$[2], 10;
    deletearray .@c$[7], 2;
    vm_dump_var("c", implode(.@c$, "|"));
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(String::from("1|5"), events.lock().unwrap().get("a").unwrap().value.string_value().unwrap().clone());
    assert_eq!(String::from("1|2|3|5"), events.lock().unwrap().get("b").unwrap().value.string_value().unwrap().clone());
    assert_eq!(String::from("1|2"), events.lock().unwrap().get("c").unwrap().value.string_value().unwrap().clone());
}

#[test]
fn inarray() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    .@c$ = "toto";
    setarray .@a$[0], "hello", "world", .@c$;
    setarray .@b[1], 1, 2, 3, 4,5;
    .@toto_index = inarray(.@a$[0], "toto");
    .@four_index = inarray(.@b, 4);
    .@not_found_index = inarray(.@b, 100);
    vm_dump_var("toto_index", .@toto_index);
    vm_dump_var("four_index", .@four_index);
    vm_dump_var("not_found_index", .@not_found_index);
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(2, events.lock().unwrap().get("toto_index").unwrap().value.number_value().unwrap().clone());
    assert_eq!(4, events.lock().unwrap().get("four_index").unwrap().value.number_value().unwrap().clone());
    assert_eq!(-1, events.lock().unwrap().get("not_found_index").unwrap().value.number_value().unwrap().clone());
}


#[test]
fn copyarray() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    .@toto$ = "toto";
    setarray .@a$[0], "hello", "world", .@toto$;
    copyarray .@b$[0], .@a$[0], 1;
    copyarray .@c$[1], .@a$[1], getarraysize(.@a$) - 1;

    vm_dump_var("a_len", getarraysize(.@a$));
    vm_dump_var("b_len", getarraysize(.@b$));
    vm_dump_var("c_len", getarraysize(.@c$));
    vm_dump_var("b0", .@b$[0]);
    vm_dump_var("c1", .@c$[1]);
    vm_dump_var("c2", .@c$[2]);
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(3, events.lock().unwrap().get("a_len").unwrap().value.number_value().unwrap().clone());
    assert_eq!(1, events.lock().unwrap().get("b_len").unwrap().value.number_value().unwrap().clone());
    assert_eq!(3, events.lock().unwrap().get("c_len").unwrap().value.number_value().unwrap().clone());
    assert_eq!(String::from("hello"), events.lock().unwrap().get("b0").unwrap().value.string_value().unwrap().clone());
    assert_eq!(String::from("world"), events.lock().unwrap().get("c1").unwrap().value.string_value().unwrap().clone());
    assert_eq!(String::from("toto"), events.lock().unwrap().get("c2").unwrap().value.string_value().unwrap().clone());
}


#[test]
fn setarray_with_getelementofarray() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    .@toto$ = "toto";
    function my_fn {
        .@arr_size = getarraysize(getarg(0));
        println(getelementofarray(getarg(0), getarg(1)));
        setarray getelementofarray(getarg(0), getarg(1)),getarg(2);
    }
    setarray .@a$[0], "hello", "world", .@toto$;

    my_fn(.@a$, 1, "hello");
    setarray getelementofarray(.@a$, 2),"titi";

    vm_dump_var("a0", .@a$[0]);
    vm_dump_var("a1", .@a$[1]);
    vm_dump_var("a2", .@a$[2]);
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(String::from("hello"), events.lock().unwrap().get("a0").unwrap().value.string_value().unwrap().clone());
    assert_eq!(String::from("hello"), events.lock().unwrap().get("a1").unwrap().value.string_value().unwrap().clone());
    assert_eq!(String::from("titi"), events.lock().unwrap().get("a2").unwrap().value.string_value().unwrap().clone());
}

#[test]
fn setarray_wrong_type_error() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    .@toto = 1;
    setarray .@a$[0], "hello", "world", .@toto;
    setarray .@a$[0], "hello", "world", "2";
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events;
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    let runtime_error = Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).err().unwrap();
    // Then
    assert_eq!(r#"setarray - tried to assign Number (4th arguments) to an array of String
_MainScript 4:4.
l4	    setarray .@a$[0], "hello", "world", .@toto;
	    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^

0: _main
	at _MainScript(_MainScript:4)"#, runtime_error.to_string().trim());
}

#[test]
fn cleararray_wrong_type_error() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    .@a$[0] = "hello";
    cleararray(.@a$[0], 0, 10);
"#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events;
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    let runtime_error = Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).err().unwrap();
    // Then
    assert_eq!(r#"cleararray - tried to assign Number (second argument) to an array of String
_MainScript 4:4.
l4	    cleararray(.@a$[0], 0, 10);
	    ^^^^^^^^^^^^^^^^^^^^^^^^^^

0: _main
	at _MainScript(_MainScript:4)"#, runtime_error.to_string().trim());
}


#[test]
fn copyarray_wrong_type_error() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    .@toto$ = "toto";
    setarray .@a$[0], "hello", "world", .@toto$;
    copyarray .@b[0], .@a[0], 1;
"#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events;
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    let runtime_error = Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).err().unwrap();
    // Then
    assert_eq!(r#"copyarray - tried to assign an array of String (second argument) to an array of Number
_MainScript 5:4.
l5	    copyarray .@b[0], .@a[0], 1;
	    ^^^^^^^^^^^^^^^^^^^^^^^^^^^

0: _main
	at _MainScript(_MainScript:5)"#, runtime_error.to_string().trim());
}

#[test]
fn copyarray_outofbounds_error() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    .@toto$ = "toto";
    setarray .@a$[0], "hello", "world", .@toto$;
    copyarray .@b$[0], .@a$[18], 1;
"#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events;
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    let runtime_error = Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).err().unwrap();
    // Then
    assert_eq!(r#"Array index out of bounds: index 18, length 3
_MainScript 5:4.
l5	    copyarray .@b$[0], .@a$[18], 1;
	    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^

0: _main
	at _MainScript(_MainScript:5)"#, runtime_error.to_string().trim());
}

#[test]
fn setarray_in_a_function() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    declare .@job_opt[0];
    Job_Options(.@job_opt, 1, 2);
    function	Job_Options	{
        .@argcount = getargcount();
        .@arr_size = getarraysize(getarg(0));
        for( .@i = 1; .@i < .@argcount; .@i++) {
            setarray getelementofarray(getarg(0), .@arr_size++),getarg(.@i);
        }
    }
    vm_dump_var("a0", .@job_opt[0]);
    vm_dump_var("a1", .@job_opt[1]);
"#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(1, events.lock().unwrap().get("a0").unwrap().value.number_value().unwrap().clone());
    assert_eq!(2, events.lock().unwrap().get("a1").unwrap().value.number_value().unwrap().clone());
}

#[test]
fn setarray_with_getd() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    .@name$ = ".q_1";
    setarray getd(.@name$ + "[1]"), 2, 3, 4;
    setarray getd(".q_2"), 5, 6;
    setarray getd(".@v"), 4;
    vm_dump_var("q1_1", .q_1[1]);
    vm_dump_var("q1_2", .q_1[2]);
    vm_dump_var("q1_3", .q_1[3]);
    vm_dump_var("q1_size", getarraysize(.q_1));
    vm_dump_var("q2_0", .q_2[0]);
    vm_dump_var("q2_1", .q_2[1]);
    vm_dump_var("q2_size", getarraysize(.q_2));
    vm_dump_var("v0", .@v[0]);
    vm_dump_var("v_size", getarraysize(.@v));
"#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(2, events.lock().unwrap().get("q1_1").unwrap().value.number_value().unwrap().clone());
    assert_eq!(3, events.lock().unwrap().get("q1_2").unwrap().value.number_value().unwrap().clone());
    assert_eq!(4, events.lock().unwrap().get("q1_3").unwrap().value.number_value().unwrap().clone());
    assert_eq!(4, events.lock().unwrap().get("q1_size").unwrap().value.number_value().unwrap().clone());
    assert_eq!(5, events.lock().unwrap().get("q2_0").unwrap().value.number_value().unwrap().clone());
    assert_eq!(6, events.lock().unwrap().get("q2_1").unwrap().value.number_value().unwrap().clone());
    assert_eq!(2, events.lock().unwrap().get("q2_size").unwrap().value.number_value().unwrap().clone());
    assert_eq!(4, events.lock().unwrap().get("v0").unwrap().value.number_value().unwrap().clone());
    assert_eq!(1, events.lock().unwrap().get("v_size").unwrap().value.number_value().unwrap().clone());
    // A plain setarray on a text variable without index is not a setarray with getd
    let script = compile_script(r#"
    setarray .@m$, "x", "y";
"#, compiler::DebugFlag::None.value()).unwrap();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    let vm_hook = VmHook::new( Box::new(|_| {}));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    let runtime_error = Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).err().unwrap();
    assert!(runtime_error.to_string().starts_with("setarray first argument should be array name"));
    assert!(vm_hook.global_variable_store.lock().unwrap().is_empty());
}

#[test]
fn copyarray_with_getd() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    function	Next_name	{
        .calls++;
        return ".d" + .calls;
    }
    .calls = 0;
    setarray .@s[0], 7, 8, 9;
    copyarray getd(Next_name() + "[1]"), getd(".@s[0]"), 3;
    vm_dump_var("d1_1", .d1[1]);
    vm_dump_var("d1_2", .d1[2]);
    vm_dump_var("d1_3", .d1[3]);
    vm_dump_var("d1_size", getarraysize(.d1));
    vm_dump_var("calls", .calls);
"#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(7, events.lock().unwrap().get("d1_1").unwrap().value.number_value().unwrap().clone());
    assert_eq!(8, events.lock().unwrap().get("d1_2").unwrap().value.number_value().unwrap().clone());
    assert_eq!(9, events.lock().unwrap().get("d1_3").unwrap().value.number_value().unwrap().clone());
    assert_eq!(4, events.lock().unwrap().get("d1_size").unwrap().value.number_value().unwrap().clone());
    assert_eq!(1, events.lock().unwrap().get("calls").unwrap().value.number_value().unwrap().clone());
}

#[test]
fn copyarray_on_itself_and_with_elements_never_set() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    setarray .@a$[0], "1", "2", "3";
    copyarray .@a$[1], .@a$[0], 3;
    setarray .@b$[0], "1", "2", "3";
    copyarray .@b$[0], .@b$[1], 2;
    setarray .@c$[0], "1", "2", "3";
    copyarray getd(".@c$[1]"), .@c$[0], 3;
    .@h$[0] = "a";
    .@h$[2] = "c";
    setarray .@e$[0], "x", "y", "z", "w";
    copyarray .@e$[0], .@h$[0], 3;
    setarray .@f$[0], "x", "y", "z", "w";
    copyarray .@f$[1], .@h$[1], 4;
    setarray .@g$[0], "x", "y";
    copyarray .@g$[1], .@h$[1], 1;
    setarray .@k$[0], "x";
    copyarray .@k$[0], .@a$[10], 0;
    vm_dump_var("a", implode(.@a$, ","));
    vm_dump_var("a_size", getarraysize(.@a$));
    vm_dump_var("b", implode(.@b$, ","));
    vm_dump_var("b_size", getarraysize(.@b$));
    vm_dump_var("c", implode(.@c$, ","));
    vm_dump_var("c_size", getarraysize(.@c$));
    vm_dump_var("e", implode(.@e$, ","));
    vm_dump_var("e2", .@e$[2]);
    vm_dump_var("e_size", getarraysize(.@e$));
    vm_dump_var("f", implode(.@f$, ","));
    vm_dump_var("f2", .@f$[2]);
    vm_dump_var("f_size", getarraysize(.@f$));
    vm_dump_var("g", implode(.@g$, ","));
    vm_dump_var("g_size", getarraysize(.@g$));
    vm_dump_var("k", implode(.@k$, ","));
    vm_dump_var("k_size", getarraysize(.@k$));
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
    assert_eq!("1,1,2,3", string("a"));
    assert_eq!(4, number("a_size"));
    assert_eq!("2,3,3", string("b"));
    assert_eq!(3, number("b_size"));
    assert_eq!("1,1,2,3", string("c"));
    assert_eq!(4, number("c_size"));
    // implode skips an element never set
    assert_eq!("a,c,w", string("e"));
    assert_eq!("c", string("e2"));
    assert_eq!(4, number("e_size"));
    assert_eq!("x,c", string("f"));
    assert_eq!("c", string("f2"));
    assert_eq!(3, number("f_size"));
    assert_eq!("x", string("g"));
    assert_eq!(1, number("g_size"));
    assert_eq!("x", string("k"));
    assert_eq!(1, number("k_size"));
}

#[test]
fn element_never_set_in_a_filled_array() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    function Return_arg {
        return getarg(0);
    }
    function Return_hole {
        .@r[1] = 5;
        return .@r[0];
    }
    .@a[2] = 7;
    .@s$[2] = "x";
    .n[2] = 7;
    .@operator = .@a[0] + 1;
    .@concat$ = .@s$[0] + "y";
    if (.@a[1] == 0 && .@s$[5] == "") .@condition = 1;
    switch (.@a[9]) {
        case 0: .@switch = 1; break;
        default: .@switch = 2;
    }
    .@assign = .@a[0];
    .@assign_s$ = .@s$[1];
    .@b[0] = .@a[1];
    .@return = Return_hole();
    .@getarg = Return_arg(.@a[1]);
    .@getarg_s$ = Return_arg(.@s$[0]);
    .@pow = pow(.@a[0], 2);
    .@a[5] += 1;
    .@element = getelementofarray(.@a, 0);
    setarray .@c[0], 1, .@a[6], 2;
    vm_dump_var("operator", .@operator);
    vm_dump_var("concat", .@concat$);
    vm_dump_var("condition", .@condition);
    vm_dump_var("switch", .@switch);
    vm_dump_var("assign", .@assign);
    vm_dump_var("assign_s", .@assign_s$);
    vm_dump_var("array_store", .@b[0]);
    vm_dump_var("return", .@return);
    vm_dump_var("getarg", .@getarg);
    vm_dump_var("getarg_s", .@getarg_s$);
    vm_dump_var("pow", .@pow);
    vm_dump_var("compound", .@a[5]);
    vm_dump_var("element", .@element);
    vm_dump_var("setarray_size", getarraysize(.@c));
    vm_dump_var("setarray_1", .@c[1]);
    vm_dump_var("setarray_2", .@c[2]);
    vm_dump_var("host", .@a[3]);
    vm_dump_var("host_s", .@s$[3]);
    vm_dump_var("getd", getd(".@a[10]"));
    vm_dump_var("getvariableofnpc", getvariableofnpc(.n[5], "_MainScript"));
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
    assert_eq!(1, number("operator"));
    assert_eq!("y", string("concat"));
    assert_eq!(1, number("condition"));
    assert_eq!(1, number("switch"));
    assert_eq!(0, number("assign"));
    assert_eq!("", string("assign_s"));
    assert_eq!(0, number("array_store"));
    assert_eq!(0, number("return"));
    assert_eq!(0, number("getarg"));
    assert_eq!("", string("getarg_s"));
    assert_eq!(0, number("pow"));
    assert_eq!(1, number("compound"));
    assert_eq!(0, number("element"));
    assert_eq!(3, number("setarray_size"));
    assert_eq!(0, number("setarray_1"));
    assert_eq!(2, number("setarray_2"));
    assert_eq!(0, number("host"));
    assert!(!events.lock().unwrap().get("host").unwrap().value.is_empty());
    assert_eq!("", string("host_s"));
    assert_eq!(0, number("getd"));
    assert_eq!(0, number("getvariableofnpc"));
}

#[test]
fn element_of_an_array_never_filled() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    if (0) {
        setarray .@l[0], 1;
        setarray .@ls$[0], "a";
        setarray .n[0], 1;
        setarray 'i$[0], "a";
        setarray $g[0], 1;
    }
    vm_dump_var("local", .@l[0]);
    vm_dump_var("local_s", .@ls$[3]);
    vm_dump_var("npc", .n[1]);
    vm_dump_var("instance", 'i$[0]);
    vm_dump_var("global", $g[0]);
    vm_dump_var("getd_local", getd(".@l[2]"));
    vm_dump_var("getd_npc", getd(".n[0]"));
    vm_dump_var("getd_instance", getd("'i$[1]"));
    vm_dump_var("getd_global", getd("$g[0]"));
    vm_dump_var("getvariableofnpc", getvariableofnpc(.n[0], "_MainScript"));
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
    assert_eq!(0, number("local"));
    assert_eq!("", string("local_s"));
    assert_eq!(0, number("npc"));
    assert_eq!("", string("instance"));
    assert_eq!(0, number("global"));
    assert_eq!(0, number("getd_local"));
    assert_eq!(0, number("getd_npc"));
    assert_eq!("", string("getd_instance"));
    assert_eq!(0, number("getd_global"));
    assert_eq!(0, number("getvariableofnpc"));
}

#[test]
fn negative_array_index_is_a_runtime_error() {
    // Given
    let negative = "Array index should not be negative: -1";
    let scripts = [
        (".@a[0] = 1; .@x = .@a[-1];", negative),
        (".@a[0] = 1; .@b[0] = .@a[-1];", negative),
        (".@a[0] = 1; if (.@a[-1] == 0) end;", negative),
        ("if (0) setarray .@a[0], 1; .@x = .@a[-1];", negative),
        (".@a[0] = 1; setarray .@b[0], 1, .@a[-1];", negative),
        (".@a[-1] = 1;", negative),
        (".@a[0] = 1; .@a[-1] += 1;", negative),
        ("setarray .@a[-1], 1, 2;", negative),
        (".@a[0] = 1; .@x = getd(\".@a[-1]\");", "Array index of .@a[-1] should be a number and not negative"),
    ];
    for (script, expected_message) in scripts {
        let classes = compile_script(script, compiler::DebugFlag::None.value()).unwrap();
        let vm = crate::common::setup_vm(DebugFlag::None.value());
        let vm_hook = VmHook::new( Box::new(|_| {}));
        Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
        // When
        let runtime_error = Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).err().unwrap();
        // Then
        assert!(runtime_error.to_string().starts_with(expected_message), "{}: {}", script, runtime_error);
    }
}

#[test]
fn native_with_a_whole_array_never_filled_is_a_runtime_error() {
    // Given
    let scripts = [
        ("vm_dump_var(\"x\", getarraysize(.@a));", "getarraysize first argument is an array that was never filled"),
        ("vm_dump_var(\"x\", getelementofarray(.@a, 0));", "getelementofarray first argument is an array that was never filled"),
        ("vm_dump_var(\"x\", implode(.@a$, \"|\"));", "implode first argument is an array that was never filled"),
    ];
    for (read, expected_message) in scripts {
        let script = format!(r#"
        setarray .@a[0], 1, 2;
        setarray .@a$[0], "x", "y";
        callsub L_Sub;
        end;
        L_Sub:
            {}
            return;
        "#, read);
        let classes = compile_script(&script, compiler::DebugFlag::None.value()).unwrap();
        let vm = crate::common::setup_vm(DebugFlag::None.value());
        let vm_hook = VmHook::new( Box::new(|_| {}));
        Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
        // When
        let runtime_error = Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).err().unwrap();
        // Then
        assert!(runtime_error.to_string().starts_with(expected_message), "{}: {}", read, runtime_error);
    }
}
