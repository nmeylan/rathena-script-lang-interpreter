
use std::collections::HashMap;

use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicI32};
use std::sync::atomic::Ordering::Relaxed;
use rathena_script_lang_interpreter::lang::compiler;
use rathena_script_lang_interpreter::lang::thread::ThreadConstant;
use rathena_script_lang_interpreter::lang::value::Value;


use rathena_script_lang_interpreter::lang::vm::{DebugFlag, Vm};
use crate::common::{compile_script, Event, VmHook};

mod common;

#[test]
fn menu_test() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    menu "A", A, "B", B, "C", -, "D", D, "E:F", E;
    vm_dump_var("selected_menu", "C");
    end;
    A:
        vm_dump_var("selected_menu", "A");
        end;
    B:
        vm_dump_var("selected_menu", "B");
        end;
    D:
        vm_dump_var("selected_menu", "D");
        end;
    E:
        vm_dump_var("selected_menu", "E");
        end;
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let i = AtomicI32::new(1);
    // each time we will call the script, "menu" will select next option, start with 1 then 2, etc...
    let vm_hook = VmHook::new_with_custom_handler(
        Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }),
        Box::new(move |native_name, thread| {
            if native_name.eq("menu") {
                let i1 = i.load(Relaxed);
                thread.push_constant_on_stack(Value::new_number(i1));
                i.store(i1 + 1, Relaxed);
                return false;
            }
            true
        }),
    );
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    // Then
    Vm::execute_main_script(vm.clone(), Box::new(&vm_hook), vec![]).unwrap();
    assert_eq!(String::from("A"), events.lock().unwrap().get("selected_menu").unwrap().value.string_value().unwrap().clone());
    Vm::execute_main_script(vm.clone(), Box::new(&vm_hook), vec![]).unwrap();
    assert_eq!(String::from("B"), events.lock().unwrap().get("selected_menu").unwrap().value.string_value().unwrap().clone());
    Vm::execute_main_script(vm.clone(), Box::new(&vm_hook), vec![]).unwrap();
    assert_eq!(String::from("C"), events.lock().unwrap().get("selected_menu").unwrap().value.string_value().unwrap().clone());
    Vm::execute_main_script(vm.clone(), Box::new(&vm_hook), vec![]).unwrap();
    assert_eq!(String::from("D"), events.lock().unwrap().get("selected_menu").unwrap().value.string_value().unwrap().clone());
    Vm::execute_main_script(vm.clone(), Box::new(&vm_hook), vec![]).unwrap();
    assert_eq!(String::from("E"), events.lock().unwrap().get("selected_menu").unwrap().value.string_value().unwrap().clone());
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    assert_eq!(String::from("E"), events.lock().unwrap().get("selected_menu").unwrap().value.string_value().unwrap().clone());
}


#[test]
fn implode_test() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    setarray .@a$[1], "Hello", "World", "this", "is implode function";
    vm_dump_var("a", implode(.@a$, " "));
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(String::from("Hello World this is implode function"), events.lock().unwrap().get("a").unwrap().value.string_value().unwrap().clone());
}
#[test]
fn input_variable_is_read_by_its_exact_name() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    input .@a;
    .@a$ = "x";
    vm_dump_var("number", .@a);
    vm_dump_var("string", .@a$);
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(10, events.lock().unwrap().get("number").unwrap().value.number_value().unwrap());
    assert_eq!(String::from("x"), events.lock().unwrap().get("string").unwrap().value.string_value().unwrap().clone());
}
#[test]
fn input_stores_the_answer_in_an_array_element() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    setarray .@a[2], 4, 4, 4;
    setarray .@a$[2], "x", "x", "x";
    setarray .n[2], 4, 4, 4;
    setarray .n$[2], "x", "x", "x";
    setarray 'i[2], 4, 4, 4;
    setarray 'i$[2], "x", "x", "x";
    setarray $s[2], 4, 4, 4;
    setarray $t$[2], "x", "x", "x";
    input .@a[3];
    input (.@a$[3]);
    input .n[3];
    input (.n$[3]);
    input 'i[3];
    input 'i$[3];
    input @c[3];
    input (@d$[3]);
    input $s[3];
    input $t$[3];
    vm_dump_var("local", .@a[2] + " " + .@a[3] + " " + .@a[4]);
    vm_dump_var("local_string", .@a$[2] + " " + .@a$[3] + " " + .@a$[4]);
    vm_dump_var("npc", .n[2] + " " + .n[3] + " " + .n[4]);
    vm_dump_var("npc_string", .n$[2] + " " + .n$[3] + " " + .n$[4]);
    vm_dump_var("instance", 'i[2] + " " + 'i[3] + " " + 'i[4]);
    vm_dump_var("instance_string", 'i$[2] + " " + 'i$[3] + " " + 'i$[4]);
    vm_dump_var("char_temporary", "" + @c[3]);
    vm_dump_var("char_temporary_string", @d$[3] + "");
    vm_dump_var("server", $s[2] + " " + $s[3] + " " + $s[4]);
    vm_dump_var("server_string", $t$[2] + " " + $t$[3] + " " + $t$[4]);
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    let value = |name: &str| events.lock().unwrap().get(name).unwrap().value.clone();
    assert_eq!(String::from("4 10 4"), value("local").string_value().unwrap().clone());
    assert_eq!(String::from("x Hello world from input x"), value("local_string").string_value().unwrap().clone());
    assert_eq!(String::from("4 10 4"), value("npc").string_value().unwrap().clone());
    assert_eq!(String::from("x Hello world from input x"), value("npc_string").string_value().unwrap().clone());
    assert_eq!(String::from("4 10 4"), value("instance").string_value().unwrap().clone());
    assert_eq!(String::from("x Hello world from input x"), value("instance_string").string_value().unwrap().clone());
    assert_eq!(String::from("10"), value("char_temporary").string_value().unwrap().clone());
    assert_eq!(String::from("Hello world from input"), value("char_temporary_string").string_value().unwrap().clone());
    assert_eq!(String::from("4 10 4"), value("server").string_value().unwrap().clone());
    assert_eq!(String::from("x Hello world from input x"), value("server_string").string_value().unwrap().clone());
    let store = vm_hook.global_variable_store.lock().unwrap();
    assert!(store.iter().any(|entry| entry.name == "c" && entry.scope == "char_temporary" && entry.index == Some(3) && entry.value == Value::new_number(10)));
    assert!(store.iter().any(|entry| entry.name == "d$" && entry.scope == "char_temporary" && entry.index == Some(3) && entry.value == Value::new_string("Hello world from input".to_string())));
}
#[test]
fn explode_writes_parts_in_array() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    explode(.@a$, "1:2::3:", ":");
    vm_dump_var("first", implode(.@a$, "|"));
    vm_dump_var("first_size", getarraysize(.@a$));
    explode(.@a$, "x:y", ":");
    vm_dump_var("shorter", implode(.@a$, "|"));
    vm_dump_var("shorter_size", getarraysize(.@a$));
    explode(.@b$, "a:b", "");
    vm_dump_var("empty_delimiter", .@b$[0]);
    vm_dump_var("empty_delimiter_size", getarraysize(.@b$));
    explode(.@c$, "a::b", "::");
    vm_dump_var("long_delimiter", implode(.@c$, "|"));
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    for (name, expected) in [("first", "1|2||3|"), ("shorter", "x|y||3|"), ("empty_delimiter", "a:b"), ("long_delimiter", "a||b")] {
        assert_eq!(expected, events.lock().unwrap().get(name).unwrap().value.string_value().unwrap(), "{}", name);
    }
    for (name, expected) in [("first_size", 5), ("shorter_size", 5), ("empty_delimiter_size", 1)] {
        assert_eq!(expected, events.lock().unwrap().get(name).unwrap().value.number_value().unwrap(), "{}", name);
    }
}
#[test]
fn explode_writes_in_each_variable_scope() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    .@weapon$ = "1101:4";
    explode(.@weapon$, .@weapon$, ":");
    vm_dump_var("weapon", .@weapon$[1]);
    .@module = 1;
    explode(.@module$, "a:local", ":");
    vm_dump_var("local", .@module$[1]);
    vm_dump_var("local_number", .@module);
    .x = 2;
    explode(.x$, "a:npc", ":");
    vm_dump_var("npc", .x$[1]);
    vm_dump_var("npc_number", .x);
    'y = 3;
    explode('y$, "a:instance", ":");
    vm_dump_var("instance", 'y$[1]);
    vm_dump_var("instance_number", 'y);
    explode($z$, "a:b:c", ":");
    deletearray($z$[0], getarraysize($z$));
    explode($z$, "d:e", ":");
    vm_dump_var("global_first", $z$[0]);
    vm_dump_var("global_second", $z$[1]);
    vm_dump_var("global_size", getarraysize($z$));
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    for (name, expected) in [("weapon", "4"), ("local", "local"), ("npc", "npc"), ("instance", "instance"), ("global_first", "d"), ("global_second", "e")] {
        assert_eq!(expected, events.lock().unwrap().get(name).unwrap().value.string_value().unwrap(), "{}", name);
    }
    for (name, expected) in [("local_number", 1), ("npc_number", 2), ("instance_number", 3), ("global_size", 2)] {
        assert_eq!(expected, events.lock().unwrap().get(name).unwrap().value.number_value().unwrap(), "{}", name);
    }
}
#[test]
fn explode_output_with_index_is_a_compile_error() {
    // Given
    let script = r#"explode(.@a$[0], "a:b", ":");"#;
    // When
    let errors = compile_script(script, compiler::DebugFlag::None.value()).err().unwrap();
    // Then
    assert_eq!("explode writes to \".@a$[0]\", expected a variable name without index.", errors[0].message);
}
#[test]
fn sscanf_writes_matched_values_in_outputs() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    vm_dump_var("match", sscanf("rate 50% -7 Poring Red", "rate %d%% %d %s", .@rate, .level, .@name$));
    vm_dump_var("match_rate", .@rate);
    vm_dump_var("match_level", .level);
    vm_dump_var("match_name", .@name$);
    vm_dump_var("no_match", sscanf("Ant Hell", "wp%d", .@id));
    vm_dump_var("no_match_id", .@id);
    .@kept = 8;
    vm_dump_var("second_fails", sscanf("4 abc", "%d %d", .@first, .@kept));
    vm_dump_var("second_fails_first", .@first);
    vm_dump_var("second_fails_kept", .@kept);
    vm_dump_var("empty", sscanf("", "%d", .@none));
    vm_dump_var("empty_none", .@none);
    vm_dump_var("few_variables", sscanf("1 2", "%d %d", .@only));
    vm_dump_var("few_variables_only", .@only);
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!("Poring", events.lock().unwrap().get("match_name").unwrap().value.string_value().unwrap());
    for (name, expected) in [("match", 3), ("match_rate", 50), ("match_level", -7), ("no_match", -1), ("no_match_id", 0),
        ("second_fails", -1), ("second_fails_first", 4), ("second_fails_kept", 8), ("empty", -1), ("empty_none", 0), ("few_variables", -1), ("few_variables_only", 1)] {
        assert_eq!(expected, events.lock().unwrap().get(name).unwrap().value.number_value().unwrap(), "{}", name);
    }
}
#[test]
fn sscanf_as_a_statement_in_a_function() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    vm_dump_var("result", 1000 + my_func("a1", 20));
    function my_func {
        sscanf(getarg(0), "a%d", .@one);
        sscanf("b2", "b%d", .@two);
        sscanf("c", "d%d", .@zero);
        setarray .@values[0], 100, 200;
        return .@values[1] + getarg(1) + .@one + .@two + .@zero;
    }
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(1223, events.lock().unwrap().get("result").unwrap().value.number_value().unwrap());
}
#[test]
fn sscanf_with_wrong_format_or_output_type_is_a_runtime_error() {
    for (call, expected) in [
        (r#"sscanf("12", "%x", .@num);"#, r#"sscanf only supports %d, %s and %% in format "%x""#),
        (r#"sscanf("12", "%d", .@num$);"#, "tried to assign a Number to a variable declared as String"),
    ] {
        // Given
        let script = compile_script(call, compiler::DebugFlag::None.value()).unwrap();
        let vm = crate::common::setup_vm(DebugFlag::None.value());
        let vm_hook = VmHook::new(Box::new(|_| {}));
        Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
        // When
        let runtime_error = Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).err().unwrap();
        // Then
        assert_eq!(expected, runtime_error.message);
    }
}
#[test]
fn native_handler_can_be_reused_with_different_thread_constants() {
    // Given
    let received = Arc::new(Mutex::new(vec![]));
    let received_clone = received.clone();
    let script = compile_script(r#"vm_dump_var("a", 1);"#, compiler::DebugFlag::None.value()).unwrap();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    let vm_hook = VmHook::new_with_custom_handler(
        Box::new(|_| {}),
        Box::new(move |_, thread| {
            received_clone.lock().unwrap().push((thread.get_constant(0), thread.get_constant_reference::<String>(1).cloned(), thread.get_constant_reference::<u32>(1).copied()));
            false
        }),
    );
    Vm::bootstrap_without_init(vm.clone(), script);
    // When
    for (number, reference) in [(1, "first".to_string()), (2, "second".to_string())] {
        Vm::repl_on_registered_class(vm.clone(), "_MainScript", Box::new(&vm_hook), vec![ThreadConstant::Number(number), ThreadConstant::Reference(&reference)]).unwrap();
    }
    Vm::repl_on_registered_class(vm.clone(), "_MainScript", Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(*received.lock().unwrap(), vec![(1, Some("first".to_string()), None), (2, Some("second".to_string()), None), (0, None, None)]);
}

#[test]
fn native_without_parentheses_is_called() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let events_clone = events.clone();
    let script = compile_script(r#"
    .@a = 1;
    switch (.@a) {
        case 1:
            getargcount;
            vm_dump_locals;
            break;
    }
    vm_dump_var("after", 2);
    "#, compiler::DebugFlag::None.value()).unwrap();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    let vm_hook = VmHook::new(Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    // When
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(1, events.lock().unwrap().get("a").unwrap().value.number_value().unwrap().clone());
    assert_eq!(2, events.lock().unwrap().get("after").unwrap().value.number_value().unwrap().clone());
}

#[test]
fn name_without_parentheses_is_only_a_call_for_a_native() {
    // Given
    let native_needing_arguments = "mes;";
    let not_natives = r#"
    Zeny;
    my_func;
    unknown_func;
    function my_func {
        return;
    }
    "#;
    // When
    let native_result = compile_script(native_needing_arguments, compiler::DebugFlag::None.value());
    let not_natives_result = compile_script(not_natives, compiler::DebugFlag::None.value());
    // Then
    assert_eq!(true, native_result.err().unwrap()[0].message().starts_with("Wrong arguments: mes accept at least 1 argument(s)"));
    assert_eq!(true, not_natives_result.is_ok());
}
