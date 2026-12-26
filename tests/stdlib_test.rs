
use std::collections::HashMap;

use std::sync::{Arc, Mutex};
use rathena_script_lang_interpreter::lang::compiler;
use rathena_script_lang_interpreter::lang::error::RuntimeError;
use rathena_script_lang_interpreter::lang::value::Value;


use rathena_script_lang_interpreter::lang::vm::{DebugFlag, Vm};
use crate::common::{compile_script, Event, VmHook};

mod common;

fn run_script(script: &str) -> Result<HashMap<String, Value>, RuntimeError> {
    let events = Arc::new(Mutex::new(HashMap::<String, Value>::new()));
    let classes = compile_script(script, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e.value); }));
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![])?;
    let values = events.lock().unwrap().clone();
    Ok(values)
}

#[test]
fn pow() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile_script(r#"
    .@two = 2;
    vm_dump_var("nine", pow(3, .@two));
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(9, events.lock().unwrap().get("nine").unwrap().value.number_value().unwrap());
}
#[test]
fn pow_with_wrong_type() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile_script(r#"
    .@two = 2;
    vm_dump_var("nine", pow("3", .@two));
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events;
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    let runtime_error = Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).err().unwrap();
    // Then
    assert_eq!(r#"Pow first argument should be a number. Value is string not a number.
_MainScript 4:24.
l4	    vm_dump_var("nine", pow("3", .@two));
	                        ^^^^^^^^^^^^^^^

0: _main
	at _MainScript(_MainScript:4)"#, runtime_error.to_string().trim());
}

#[test]
fn rand() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile_script(r#"
    vm_dump_var("randomv", rand(1, 9));
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(true, events.lock().unwrap().get("randomv").unwrap().value.number_value().is_ok());
}

#[test]
fn string_natives() {
    // Given
    let script = r#"
    .@n = 7;
    .@numbers[0] = 123;
    .@name$ = "Bush#mal12";
    vm_dump_var("getstrlen", getstrlen("aé9Z"));
    vm_dump_var("getstrlen_number", getstrlen(.@n));
    vm_dump_var("getstrlen_number_element", getstrlen(.@numbers[0]));
    vm_dump_var("charat", charat("abc", 1));
    vm_dump_var("charat_nested", charat(.@name$, getstrlen(.@name$) - 1));
    vm_dump_var("charisalpha", charisalpha("a1", 0));
    vm_dump_var("charisalpha_digit", charisalpha("a1", 1));
    vm_dump_var("charisalpha_accent", charisalpha("aé9Z", 1));
    vm_dump_var("strtoupper", strtoupper("aé9Z"));
    vm_dump_var("strtolower", strtolower("aé9Z"));
    vm_dump_var("substr", substr("foobar", 3, 5));
    vm_dump_var("substr_accent", substr("aé9Z", 1, 2));
    vm_dump_var("insertchar", insertchar("laughter", "sx", 0));
    vm_dump_var("insertchar_accent", insertchar("aé9Z", "x", 2));
    vm_dump_var("delchar", delchar("Diet", 3));
    vm_dump_var("delchar_accent", delchar("aé9Z", 1));
    vm_dump_var("compare", compare("Bloody Murderer", "blood"));
    vm_dump_var("compare_not_found", compare("Bloody Murderer", "knife"));
    "#;
    // When
    let values = run_script(script).unwrap();
    // Then
    assert_eq!(Value::new_number(4), values["getstrlen"]);
    assert_eq!(Value::new_number(1), values["getstrlen_number"]);
    assert_eq!(Value::new_number(3), values["getstrlen_number_element"]);
    assert_eq!(Value::new_string("b".to_string()), values["charat"]);
    assert_eq!(Value::new_string("2".to_string()), values["charat_nested"]);
    assert_eq!(Value::new_number(1), values["charisalpha"]);
    assert_eq!(Value::new_number(0), values["charisalpha_digit"]);
    assert_eq!(Value::new_number(0), values["charisalpha_accent"]);
    assert_eq!(Value::new_string("Aé9Z".to_string()), values["strtoupper"]);
    assert_eq!(Value::new_string("aé9z".to_string()), values["strtolower"]);
    assert_eq!(Value::new_string("bar".to_string()), values["substr"]);
    assert_eq!(Value::new_string("é9".to_string()), values["substr_accent"]);
    assert_eq!(Value::new_string("slaughter".to_string()), values["insertchar"]);
    assert_eq!(Value::new_string("aéx9Z".to_string()), values["insertchar_accent"]);
    assert_eq!(Value::new_string("Die".to_string()), values["delchar"]);
    assert_eq!(Value::new_string("a9Z".to_string()), values["delchar_accent"]);
    assert_eq!(Value::new_number(1), values["compare"]);
    assert_eq!(Value::new_number(0), values["compare_not_found"]);
}

#[test]
fn string_natives_with_missing_values_and_positions_out_of_range() {
    // Given
    let script = r#"
    .@strings$[0] = "a";
    .@numbers[0] = 5;
    vm_dump_var("strtolower_no_value", strtolower(.@strings$[1]));
    vm_dump_var("strtoupper_number_no_value", strtoupper(.@numbers[1]));
    vm_dump_var("charat_index_no_value", charat("abc", .@numbers[1]));
    vm_dump_var("getstrlen_empty", getstrlen(""));
    vm_dump_var("charat_after_end", charat("abc", 3));
    vm_dump_var("charat_negative", charat("abc", -1));
    vm_dump_var("charisalpha_after_end", charisalpha("a1", 2));
    vm_dump_var("charisalpha_negative", charisalpha("a1", -1));
    vm_dump_var("substr_after_end", substr("foobar", 3, 6));
    vm_dump_var("substr_negative", substr("foobar", -1, 2));
    vm_dump_var("substr_start_after_end", substr("foobar", 3, 2));
    vm_dump_var("insertchar_after_end", insertchar("laughter", "sx", 99));
    vm_dump_var("insertchar_negative", insertchar("laughter", "sx", -1));
    vm_dump_var("insertchar_empty", insertchar("laughter", "", 3));
    vm_dump_var("delchar_after_end", delchar("Diet", 4));
    vm_dump_var("delchar_negative", delchar("Diet", -1));
    vm_dump_var("compare_empty", compare("Bloody Murderer", ""));
    "#;
    // When
    let values = run_script(script).unwrap();
    // Then
    assert_eq!(Value::new_string("".to_string()), values["strtolower_no_value"]);
    assert_eq!(Value::new_string("0".to_string()), values["strtoupper_number_no_value"]);
    assert_eq!(Value::new_string("a".to_string()), values["charat_index_no_value"]);
    assert_eq!(Value::new_number(0), values["getstrlen_empty"]);
    assert_eq!(Value::new_string("".to_string()), values["charat_after_end"]);
    assert_eq!(Value::new_string("".to_string()), values["charat_negative"]);
    assert_eq!(Value::new_number(0), values["charisalpha_after_end"]);
    assert_eq!(Value::new_number(0), values["charisalpha_negative"]);
    assert_eq!(Value::new_string("".to_string()), values["substr_after_end"]);
    assert_eq!(Value::new_string("".to_string()), values["substr_negative"]);
    assert_eq!(Value::new_string("".to_string()), values["substr_start_after_end"]);
    assert_eq!(Value::new_string("laughters".to_string()), values["insertchar_after_end"]);
    assert_eq!(Value::new_string("laughters".to_string()), values["insertchar_negative"]);
    assert_eq!(Value::new_string("laughter".to_string()), values["insertchar_empty"]);
    assert_eq!(Value::new_string("Diet".to_string()), values["delchar_after_end"]);
    assert_eq!(Value::new_string("Diet".to_string()), values["delchar_negative"]);
    assert_eq!(Value::new_number(1), values["compare_empty"]);
}

#[test]
fn string_natives_with_wrong_type() {
    // Given
    let array_as_string = r#"
    .@a$[0] = "a";
    vm_dump_var("length", getstrlen(.@a$));
    "#;
    let string_as_number = r#"
    vm_dump_var("char", charat("abc", "1"));
    "#;
    // When
    let array_as_string_error = run_script(array_as_string).err().unwrap();
    let string_as_number_error = run_script(string_as_number).err().unwrap();
    // Then
    assert_eq!("getstrlen first argument should be a string. Value is a reference not a string.", array_as_string_error.message);
    assert_eq!("charat second argument should be a number. Value is string not a number.", string_as_number_error.message);
}