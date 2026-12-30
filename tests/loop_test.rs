
use std::collections::HashMap;

use std::sync::{Arc, Mutex};
use rathena_script_lang_interpreter::lang::compiler;
use rathena_script_lang_interpreter::lang::error::CompilationErrorType;
use rathena_script_lang_interpreter::lang::value::Value;


use rathena_script_lang_interpreter::lang::vm::{DebugFlag, Vm};
use crate::common::{compile_script, Event, GlobalVariableEntry, VmHook};

mod common;

#[test]
fn simple_for_loop() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile_script(r#"
    .@j = 100;
    for(.@i = 0; .@i < 100; .@i += 1) {
		.@j -= 1;
    }
    vm_dump_locals();
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(100, events.lock().unwrap().get("i").unwrap().value.number_value().unwrap());
    assert_eq!(0, events.lock().unwrap().get("j").unwrap().value.number_value().unwrap());
}

#[test]
fn simple_while_loop() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile_script(r#"
    .@j = 100;
    while (.@j >= 0) {
        .@j -= 1;
    }
    vm_dump_locals();
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(-1, events.lock().unwrap().get("j").unwrap().value.number_value().unwrap());
}

#[test]
fn simple_while_loop_in_a_function() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile_script(r#"
    function iterate {
        .@i = getarg(0);
        while (.@i >= 0) {
            .@i -= 1;
        }
        return .@i;
    }
    .@j = iterate(100);
    vm_dump_locals();
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(-1, events.lock().unwrap().get("j").unwrap().value.number_value().unwrap());
}

#[test]
fn simple_for_loop_with_already_init() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile_script(r#"
    .@j = 100;
    .@i = 0;
    for(;.@i < 100; .@i += 1) {
		.@j -= 1;
    }
    vm_dump_locals();
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(100, events.lock().unwrap().get("i").unwrap().value.number_value().unwrap());
    assert_eq!(0, events.lock().unwrap().get("j").unwrap().value.number_value().unwrap());
}

#[test]
fn simple_for_loop_with_increment_in_the_for_loop() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile_script(r#"
    .@j = 100;
    .@i = 0;
    for(;.@i < 100;) {
        .@i += 1;
		.@j -= 1;
    }
    vm_dump_locals();
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(100, events.lock().unwrap().get("i").unwrap().value.number_value().unwrap());
    assert_eq!(0, events.lock().unwrap().get("j").unwrap().value.number_value().unwrap());
}

#[test]
fn nested_simple_for_loop() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile_script(r#"
    .@k = 0;
    for(.@i = 0; .@i < 10; .@i += 1) {
        for(.@j = 10; .@j > 0; .@j -= 1) {
          .@k += 1;
        }
    }
    vm_dump_locals();
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(10, events.lock().unwrap().get("i").unwrap().value.number_value().unwrap());
    assert_eq!(0, events.lock().unwrap().get("j").unwrap().value.number_value().unwrap());
    assert_eq!(100, events.lock().unwrap().get("k").unwrap().value.number_value().unwrap());
}

// #[test]
// fn return_should_stop_for_loop() {
//
// }

#[test]
fn break_should_stop_for_loop() {
// Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile_script(r#"
    .@j = 100;
    .@i = 0;
    for(;; .@i += 1) {
        if (.@i >= 100) {
         break;
        }
        .@j -= 1;
    }
    vm_dump_locals();
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(100, events.lock().unwrap().get("i").unwrap().value.number_value().unwrap());
    assert_eq!(0, events.lock().unwrap().get("j").unwrap().value.number_value().unwrap());
}

#[test]
fn break_should_stop_for_loop2() {
// Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile_script(r#"
    .@j = 100;
    .@i = 0;
    for(;; .@i += 1) {
        if (.@i >= 100) {
         break;
        }

		.@j -= 1;
		if (.@j < 50) {
         break;
        }

    }
    vm_dump_locals();
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(50, events.lock().unwrap().get("i").unwrap().value.number_value().unwrap());
    assert_eq!(49, events.lock().unwrap().get("j").unwrap().value.number_value().unwrap());
}

#[test]
fn break_should_stop_nested_for_loop2() {
// Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile_script(r#"
    .@i = 0;
    .@c = 0;
    for(;; .@i += 1) {
        .@j = 0;
        if (.@i > 10) {
         break;
        }
        for(;;) {
            .@c += 1;
            .@j += 1;
            if (.@j > 9) {
             break;
            }
        }

    }
    vm_dump_locals();
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(110, events.lock().unwrap().get("c").unwrap().value.number_value().unwrap());
}

#[test]
fn simple_do_while_loop() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile_script(r#"
    .@j = 100;
    .@i = 0;
    do {
		.@i += 1;
		.@j -= 1;
    } while(.@j > 0);
    vm_dump_locals();
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(100, events.lock().unwrap().get("i").unwrap().value.number_value().unwrap());
    assert_eq!(0, events.lock().unwrap().get("j").unwrap().value.number_value().unwrap());
}

#[test]
fn simple_do_while_loop_2() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile_script(r#"
    .@j = 0;
    .@i = 0;
    do {
		.@i += 1;
		.@j -= 1;
    } while(.@j > 0);
    vm_dump_locals();
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(1, events.lock().unwrap().get("i").unwrap().value.number_value().unwrap());
    assert_eq!(-1, events.lock().unwrap().get("j").unwrap().value.number_value().unwrap());
}
#[test]
fn break_should_stop_while_and_do_loops() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile_script(r#"
    .@i = 0;
    while (1) {
        if (.@i == 3) break;
        .@i += 1;
    }
    .@j = 0;
    do {
        if (.@j == 5) break;
        .@j += 1;
    } while (1);
    vm_dump_locals();
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(3, events.lock().unwrap().get("i").unwrap().value.number_value().unwrap());
    assert_eq!(5, events.lock().unwrap().get("j").unwrap().value.number_value().unwrap());
}

#[test]
fn continue_should_go_to_the_next_pass() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile_script(r#"
    .@for_sum = 0;
    for (.@i = 1; .@i <= 4; .@i++) {
        if (.@i == 2) continue;
        .@for_sum += .@i;
    }
    .@j = 0;
    .@while_sum = 0;
    while (.@j < 4) {
        .@j += 1;
        if (.@j == 2) continue;
        .@while_sum += .@j;
    }
    .@k = 0;
    .@do_sum = 0;
    do {
        .@k += 1;
        if (.@k == 2) continue;
        .@do_sum += .@k;
    } while (.@k < 4);
    vm_dump_locals();
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(5, events.lock().unwrap().get("i").unwrap().value.number_value().unwrap());
    assert_eq!(8, events.lock().unwrap().get("for_sum").unwrap().value.number_value().unwrap());
    assert_eq!(4, events.lock().unwrap().get("j").unwrap().value.number_value().unwrap());
    assert_eq!(8, events.lock().unwrap().get("while_sum").unwrap().value.number_value().unwrap());
    assert_eq!(4, events.lock().unwrap().get("k").unwrap().value.number_value().unwrap());
    assert_eq!(8, events.lock().unwrap().get("do_sum").unwrap().value.number_value().unwrap());
}

#[test]
fn do_condition_uses_a_variable_first_set_in_the_body() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile_script(r#"
    .@passes = 0;
    .@sum = 0;
    do {
        .@pass = .@passes + 1;
        .@passes += 1;
        if (.@pass == 2) continue;
        .@sum += .@pass;
    } while (.@pass < 3);
    vm_dump_locals();
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(3, events.lock().unwrap().get("passes").unwrap().value.number_value().unwrap());
    assert_eq!(4, events.lock().unwrap().get("sum").unwrap().value.number_value().unwrap());
}

#[test]
fn break_and_continue_apply_to_the_closest_block() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile_script(r#"
    .@while_passes = 0;
    for (.@i = 0; .@i < 3; .@i++) {
        .@j = 0;
        while (1) {
            .@j += 1;
            if (.@j == 2) break;
        }
        .@while_passes += .@j;
    }
    .@switch_passes = 0;
    .@after_switch = 0;
    for (.@k = 0; .@k < 3; .@k++) {
        switch (.@k) {
        case 1:
            continue;
        default:
            .@switch_passes += 1;
            break;
        }
        .@after_switch += 1;
    }
    vm_dump_locals();
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(3, events.lock().unwrap().get("i").unwrap().value.number_value().unwrap());
    assert_eq!(6, events.lock().unwrap().get("while_passes").unwrap().value.number_value().unwrap());
    assert_eq!(3, events.lock().unwrap().get("k").unwrap().value.number_value().unwrap());
    assert_eq!(2, events.lock().unwrap().get("switch_passes").unwrap().value.number_value().unwrap());
    assert_eq!(2, events.lock().unwrap().get("after_switch").unwrap().value.number_value().unwrap());
}

#[test]
fn loop_as_first_statement() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile_script(r#"
    while (passes < 3) {
        passes += 1;
    }
    vm_dump_var("passes", passes);
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    vm_hook.global_variable_store.lock().unwrap().push(GlobalVariableEntry {
        name: "passes".to_string(),
        value: Value::Number(Some(0)),
        scope: "char_permanent".to_string(),
        index: None
    });
    // When
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(3, events.lock().unwrap().get("passes").unwrap().value.number_value().unwrap());
}

#[test]
fn break_or_continue_without_loop_is_an_error() {
    // Given
    let break_script = r#"
    if (1) break;
    "#;
    let continue_script = r#"
    .@a = 1;
    switch (.@a) {
    case 1:
        continue;
    }
    "#;
    // When
    let break_result = compile_script(break_script, compiler::DebugFlag::None.value());
    let continue_result = compile_script(continue_script, compiler::DebugFlag::None.value());
    // Then
    let break_errors = break_result.err().unwrap();
    assert_eq!(1, break_errors.len());
    assert!(matches!(break_errors[0].error_type, CompilationErrorType::Generic));
    let continue_errors = continue_result.err().unwrap();
    assert_eq!(1, continue_errors.len());
    assert!(matches!(continue_errors[0].error_type, CompilationErrorType::Generic));
}

#[test]
fn empty_statement_and_for_header_with_comma() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile_script(r#"
    .@k = 0;;
    for (.@i = 0; .@i < 4; .@i++);
    for (.@j = 0, .@j < 3; .@j++) .@k++;
    vm_dump_locals();
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    // When
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(4, events.lock().unwrap().get("i").unwrap().value.number_value().unwrap());
    assert_eq!(3, events.lock().unwrap().get("k").unwrap().value.number_value().unwrap());
}
