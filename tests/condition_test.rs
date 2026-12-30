
use std::collections::HashMap;

use std::sync::{Arc, Mutex};
use rathena_script_lang_interpreter::lang::compiler;
use rathena_script_lang_interpreter::lang::value::Value;


use rathena_script_lang_interpreter::lang::vm::{DebugFlag, Vm};
use crate::common::{compile_script, Event, GlobalVariableEntry, VmHook};

mod common;

#[test]
fn simple_condition() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile_script(r#"
    if(1) {
        .@a$ = "i am true";
    } else {
        .@d$ = "i am false";
    }
    .@c$ = "i am not part of condition";
    if(0) {
        .@b$ = "i am false";
    } else {
        .@e$ = "i am true";
    }
    if(0) {
        .@f$ = "i am false";
    } else if (0) {
        .@g$ = "i am false";
    } else {
        .@h$ = "i am true";
    }
    if(true)
        .@i$ = "i am true";

    if(0)
        .@j$ = "i am false";

    if(0) {
        .@k$ = "i am false";
    } else if (1) {
        .@l$ = "i am true";
    } else {
        .@m$ = "i am false";
    }
    if(!0) {
        .@o$ = "i am true";
    }
    if(9) {
        .@p$ = "i am true";
    }
    if(!9) {
        .@q$ = "i am false";
    }
    if(!0) {
        .@r$ = "i am true";
    }
    if(1 && 2) {
        .@s$ = "i am true";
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
    assert_eq!(String::from("i am true"), events.lock().unwrap().get("a").unwrap().value.string_value().unwrap().clone());
    assert_eq!(false, events.lock().unwrap().get("b").is_some());
    assert_eq!(String::from("i am not part of condition"), events.lock().unwrap().get("c").unwrap().value.string_value().unwrap().clone());
    assert_eq!(false, events.lock().unwrap().get("d").is_some());
    assert_eq!(String::from("i am true"), events.lock().unwrap().get("e").unwrap().value.string_value().unwrap().clone());
    assert_eq!(false, events.lock().unwrap().get("f").is_some());
    assert_eq!(false, events.lock().unwrap().get("g").is_some());
    assert_eq!(String::from("i am true"), events.lock().unwrap().get("h").unwrap().value.string_value().unwrap().clone());
    assert_eq!(String::from("i am true"), events.lock().unwrap().get("i").unwrap().value.string_value().unwrap().clone());
    assert_eq!(false, events.lock().unwrap().get("k").is_some());
    assert_eq!(true, events.lock().unwrap().get("l").is_some());
    assert_eq!(false, events.lock().unwrap().get("m").is_some());
    assert_eq!(String::from("i am true"), events.lock().unwrap().get("o").unwrap().value.string_value().unwrap().clone());
    assert_eq!(String::from("i am true"), events.lock().unwrap().get("p").unwrap().value.string_value().unwrap().clone());
    assert_eq!(false, events.lock().unwrap().get("q").is_some());
    assert_eq!(String::from("i am true"), events.lock().unwrap().get("r").unwrap().value.string_value().unwrap().clone());
    assert_eq!(String::from("i am true"), events.lock().unwrap().get("s").unwrap().value.string_value().unwrap().clone());
}

#[test]
fn condition_with_expressions() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile_script(r#"
    if((1 == 1 || 1) && 1) {
        .@a$ = "i am true";
    }
    .@c$ = "i am not part of condition";
    if((1 == 1 || 1) && 0) {
        .@b$ = "i am false";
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
    assert_eq!(String::from("i am true"), events.lock().unwrap().get("a").unwrap().value.string_value().unwrap().clone());
    assert_eq!(false, events.lock().unwrap().get("b").is_some());
    assert_eq!(String::from("i am not part of condition"), events.lock().unwrap().get("c").unwrap().value.string_value().unwrap().clone());
}
#[test]
fn condition_with_function() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile_script(r#"
    function check_false {
        return 0;
    }
    function check_true {
        return 1;
    }
    if(check_true()) {
        .@a$ = "i am true";
    }
    if(!check_false()) {
        .@b$ = "i am true";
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
    assert_eq!(String::from("i am true"), events.lock().unwrap().get("a").unwrap().value.string_value().unwrap().clone());
    assert_eq!(String::from("i am true"), events.lock().unwrap().get("b").unwrap().value.string_value().unwrap().clone());
}

#[test]
fn ternary_condition() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile_script(r#"
    .@a$ = 1 == 2 ? "hello" : "world";
    .@b$ = 1 == 1 ? "hello" : "world";
    vm_dump_locals();
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(String::from("world"), events.lock().unwrap().get("a").unwrap().value.string_value().unwrap().clone());
    assert_eq!(String::from("hello"), events.lock().unwrap().get("b").unwrap().value.string_value().unwrap().clone());
}

#[test]
fn conditional_statements() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile_script(r#"
    .@a = 1 == 1;
    .@b = 1 == 2;
    .@c = "1" == "1";
    .@d = "1" == "2";
    .@e = 0 == 1 && 1 == 1;
    .@f = (0 == 1 && 1 == 1) || 1 == 1;
    .@g = 0 == 1 && (1 == 1 || 1 == 1);
    .@h = 1000;
    .@i = .@h > 999 && .@h < 10000;
    .@j = .@h > 1000 && .@h < 10000;
    .@k = .@h >= 1000 && .@h < 10000;
    .@l = .@h > 999 && .@h <= 1000;
    .@m = .@h > 999 && .@h < 1000;
    .@o = 1 != 2;
    vm_dump_locals();
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(1, events.lock().unwrap().get("a").unwrap().value.number_value().unwrap().clone());
    assert_eq!(0, events.lock().unwrap().get("b").unwrap().value.number_value().unwrap().clone());
    assert_eq!(1, events.lock().unwrap().get("c").unwrap().value.number_value().unwrap().clone());
    assert_eq!(0, events.lock().unwrap().get("d").unwrap().value.number_value().unwrap().clone());
    assert_eq!(0, events.lock().unwrap().get("e").unwrap().value.number_value().unwrap().clone());
    assert_eq!(1, events.lock().unwrap().get("f").unwrap().value.number_value().unwrap().clone());
    assert_eq!(0, events.lock().unwrap().get("g").unwrap().value.number_value().unwrap().clone());
    assert_eq!(1, events.lock().unwrap().get("i").unwrap().value.number_value().unwrap().clone());
    assert_eq!(0, events.lock().unwrap().get("j").unwrap().value.number_value().unwrap().clone());
    assert_eq!(1, events.lock().unwrap().get("k").unwrap().value.number_value().unwrap().clone());
    assert_eq!(0, events.lock().unwrap().get("m").unwrap().value.number_value().unwrap().clone());
    assert_eq!(1, events.lock().unwrap().get("o").unwrap().value.number_value().unwrap().clone());
}


#[test]
fn switch_statement() {
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    function num_to_str {
        .@a = getarg(0);
        switch (.@a) {
            case 1:
                return "one";
            case 2:
                .@res$ = "two";
                break;
            case 3:
                .@res$ = "three";
            case 4:
                .@res$ = "four";
                break;
            default:
                .@res$ = "greater than 4";
                break;
        }
        return .@res$;
    }
    .@a$ = num_to_str(1);
    .@b$ = num_to_str(2);
    .@c$ = num_to_str(3);
    .@d$ = num_to_str(4);
    .@e$ = num_to_str(5);
    vm_dump_locals();
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!("one", events.lock().unwrap().get("a").unwrap().value.string_value().unwrap().clone());
    assert_eq!("two", events.lock().unwrap().get("b").unwrap().value.string_value().unwrap().clone());
    assert_eq!("four", events.lock().unwrap().get("c").unwrap().value.string_value().unwrap().clone()); // no break in case 3:
    assert_eq!("four", events.lock().unwrap().get("d").unwrap().value.string_value().unwrap().clone());
    assert_eq!("greater than 4", events.lock().unwrap().get("e").unwrap().value.string_value().unwrap().clone());
}

#[test]
fn switch_statement_with_expression_in_case() {
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    function num_to_str {
        .@a = getarg(0);
        switch (.@a) {
            case 1:
                return "one";
            case 1 + 1:
                .@res$ = "two";
                break;
            case (1 * 1) + 2:
                .@res$ = "three";
            case 4:
                .@res$ = "four";
                break;
            default:
                .@res$ = "greater than 4";
                break;
        }
        return .@res$;
    }
    .@a$ = num_to_str(1);
    .@b$ = num_to_str(2);
    .@c$ = num_to_str(3);
    .@d$ = num_to_str(4);
    .@e$ = num_to_str(5);
    vm_dump_locals();
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!("one", events.lock().unwrap().get("a").unwrap().value.string_value().unwrap().clone());
    assert_eq!("two", events.lock().unwrap().get("b").unwrap().value.string_value().unwrap().clone());
    assert_eq!("four", events.lock().unwrap().get("c").unwrap().value.string_value().unwrap().clone()); // no break in case 3:
    assert_eq!("four", events.lock().unwrap().get("d").unwrap().value.string_value().unwrap().clone());
    assert_eq!("greater than 4", events.lock().unwrap().get("e").unwrap().value.string_value().unwrap().clone());
}


#[test]
fn switch_statement_with_constant() {
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    function class_name {
        .@a = getarg(0);
        switch (.@a) {
            case Novice:
                return "novice";
            case Archer:
                println(.@a);
                .@res$ = "archer";
                break;
            default:
                .@res$ = "dont know";
                break;
        }
        return .@res$;
    }
    .@a$ = class_name(1);
    .@b$ = class_name(2);
    .@c$ = class_name(3);
    vm_dump_locals();
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    vm_hook.global_variable_store.lock().unwrap().push(GlobalVariableEntry {
        name: "Novice".to_string(),
        value: Value::Number(Some(1)),
        scope: "char_permanent".to_string(),
        index: None
    });
    vm_hook.global_variable_store.lock().unwrap().push(GlobalVariableEntry {
        name: "Archer".to_string(),
        value: Value::Number(Some(2)),
        scope: "char_permanent".to_string(),
        index: None
    });
    // When
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!("novice", events.lock().unwrap().get("a").unwrap().value.string_value().unwrap().clone());
    assert_eq!("archer", events.lock().unwrap().get("b").unwrap().value.string_value().unwrap().clone());
    assert_eq!("dont know", events.lock().unwrap().get("c").unwrap().value.string_value().unwrap().clone());
}

#[test]
fn nested_switch_statement() {
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    function num_to_str {
        .@a = getarg(0);
        .@b$ = getarg(1, "default");
        switch (.@a) {
            case 1:
                return "one";
            case 2:

                switch(.@b$) {
                    case "toto":
                        return "return";
                    case "tutu":
                        .@i = 0;
                        for (;;) {
                            .@i += 1;
                            if (.@i > 2) break;
                        }
                        .@res$ = "break";
                        break;
                }
                break;
            case 3:
                .@res$ = "three";
            case 4:
                .@res$ = "four";
                break;
            default:
                .@res$ = "greater than 4";
                break;
        }
        return .@res$;
    }
    .@a$ = num_to_str(1);
    .@b1$ = num_to_str(2, "toto");
    .@b2$ = num_to_str(2, "tutu");
    .@c$ = num_to_str(3);
    .@d$ = num_to_str(4);
    .@e$ = num_to_str(5);
    vm_dump_locals();
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!("one", events.lock().unwrap().get("a").unwrap().value.string_value().unwrap().clone());
    assert_eq!("return", events.lock().unwrap().get("b1").unwrap().value.string_value().unwrap().clone());
    assert_eq!("break", events.lock().unwrap().get("b2").unwrap().value.string_value().unwrap().clone());
    assert_eq!("four", events.lock().unwrap().get("c").unwrap().value.string_value().unwrap().clone());
    assert_eq!("four", events.lock().unwrap().get("d").unwrap().value.string_value().unwrap().clone());
    assert_eq!("greater than 4", events.lock().unwrap().get("e").unwrap().value.string_value().unwrap().clone());
}
#[test]
fn switch_without_matching_case_runs_no_case() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile_script(r#"
    .@a = 3;
    .@b$ = "after switch not reached";
    switch (.@a) {
    case 1:
        .@c$ = "case 1";
        break;
    case 2:
        .@c$ = "case 2";
        end;
    }
    .@b$ = "after switch";
    vm_dump_locals();
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(String::from("after switch"), events.lock().unwrap().get("b").unwrap().value.string_value().unwrap().clone());
    assert!(events.lock().unwrap().get("c").is_none());
}

#[test]
fn condition_with_several_parentheses() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile_script(r#"
    .@a = 1;
    .@b = 0;
    .@c = 1;
    if (.@a) && (.@b) .@and$ = "both"; else .@and$ = "no";
    if (.@b) && (.@b) || (.@c) .@or$ = "yes"; else .@or$ = "no";
    if (.@a) + 2 * 3 == 7 .@plus$ = "seven"; else .@plus$ = "no";
    .@i = 0;
    while (.@i) < 3 && (.@a) .@i++;
    .@j = 0;
    do .@j++; while (.@j) < 2 || (.@b);
    vm_dump_locals();
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(String::from("no"), events.lock().unwrap().get("and").unwrap().value.string_value().unwrap().clone());
    assert_eq!(String::from("yes"), events.lock().unwrap().get("or").unwrap().value.string_value().unwrap().clone());
    assert_eq!(String::from("seven"), events.lock().unwrap().get("plus").unwrap().value.string_value().unwrap().clone());
    assert_eq!(3, events.lock().unwrap().get("i").unwrap().value.number_value().unwrap());
    assert_eq!(2, events.lock().unwrap().get("j").unwrap().value.number_value().unwrap());
}

#[test]
fn condition_without_parenthesis_is_an_error() {
    // Given
    let script = r#"
    if 1 == 1 end;
    "#;
    // When
    let result = compile_script(script, compiler::DebugFlag::None.value());
    // Then
    let errors = result.err().unwrap();
    assert_eq!(1, errors.len());
    assert_eq!(r#"Expected "(" before the condition."#, errors[0].message);
}

#[test]
fn ternary_in_command_argument_and_glued_to_colon() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile_script(r#"
    .@a = 1;
    .max = 5;
    setd (.@a)?".x":".y", 7;
    .@b = (.@a)?.max:.@a;
    vm_dump_var("x", .x);
    vm_dump_locals();
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(7, events.lock().unwrap().get("x").unwrap().value.number_value().unwrap());
    assert_eq!(5, events.lock().unwrap().get("b").unwrap().value.number_value().unwrap());
}

#[test]
fn switch_statements_before_first_case() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile_script(r#"
    function one {
        return 1;
    }
    .@a = 2;
    switch (.@a) {
        .@a++;
        one();
    case 2:
        .@number$ = "case 2";
        break;
    case 3:
        .@number$ = "case 3";
        break;
    }
    .@s$ = "b";
    switch (.@s$) {
        .@s$ = "a";
        .@before$ = "before";
    case "a":
        .@string$ = "case a";
        break;
    case "b":
        .@string$ = "case b";
        break;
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
    assert_eq!(3, events.lock().unwrap().get("a").unwrap().value.number_value().unwrap());
    assert_eq!(String::from("case 2"), events.lock().unwrap().get("number").unwrap().value.string_value().unwrap().clone());
    assert_eq!(String::from("before"), events.lock().unwrap().get("before").unwrap().value.string_value().unwrap().clone());
    assert_eq!(String::from("case b"), events.lock().unwrap().get("string").unwrap().value.string_value().unwrap().clone());
}

#[test]
fn switch_with_only_default_and_empty_last_default() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile_script(r#"
    .@a = 1;
    switch (.@a) {
    default:
        .@b$ = "default";
    }
    switch (.@a) {
    case 2:
        .@c$ = "case 2";
        break;
    default:
    }
    .@d$ = "after switch";
    vm_dump_locals();
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(String::from("default"), events.lock().unwrap().get("b").unwrap().value.string_value().unwrap().clone());
    assert!(events.lock().unwrap().get("c").is_none());
    assert_eq!(String::from("after switch"), events.lock().unwrap().get("d").unwrap().value.string_value().unwrap().clone());
}

#[test]
fn switch_with_default_before_the_cases() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile_script(r#"
    function run_switch {
        .@r$ = "";
        switch (getarg(0)) {
        default:
            .@r$ = .@r$ + "default ";
        case 2:
            .@r$ = .@r$ + "case 2";
            break;
        case 3:
            .@r$ = .@r$ + "case 3";
            break;
        }
        return .@r$;
    }
    .@one$ = run_switch(1);
    .@two$ = run_switch(2);
    .@three$ = run_switch(3);
    vm_dump_locals();
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(String::from("default case 2"), events.lock().unwrap().get("one").unwrap().value.string_value().unwrap().clone());
    assert_eq!(String::from("case 2"), events.lock().unwrap().get("two").unwrap().value.string_value().unwrap().clone());
    assert_eq!(String::from("case 3"), events.lock().unwrap().get("three").unwrap().value.string_value().unwrap().clone());
}
