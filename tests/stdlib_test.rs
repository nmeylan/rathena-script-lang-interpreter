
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

#[test]
fn number_parsing_natives() {
    // Given
    let script = r#"
    .@quest$ = "quest_7";
    vm_dump_var("atoi", atoi("  -12abc"));
    vm_dump_var("atoi_plus", atoi("+5"));
    vm_dump_var("atoi_no_number", atoi("abc"));
    vm_dump_var("atoi_overflow", atoi("2147483648"));
    vm_dump_var("atoi_nested", atoi(charat(.@quest$, 6)));
    vm_dump_var("strtol_base_16", strtol("11", 16));
    vm_dump_var("strtol_hexadecimal_prefix", strtol("0x11", 0));
    vm_dump_var("strtol_octal_prefix", strtol("011", 0));
    vm_dump_var("strtol_overflow", strtol("4294967297", 10));
    vm_dump_var("strtol_base_37", strtol("1", 37));
    vm_dump_var("strtol_base_1", strtol("1", 1));
    vm_dump_var("strtol_base_negative", strtol("1", -1));
    "#;
    // When
    let values = run_script(script).unwrap();
    // Then
    assert_eq!(Value::new_number(-12), values["atoi"]);
    assert_eq!(Value::new_number(5), values["atoi_plus"]);
    assert_eq!(Value::new_number(0), values["atoi_no_number"]);
    assert_eq!(Value::new_number(-2147483648), values["atoi_overflow"]);
    assert_eq!(Value::new_number(7), values["atoi_nested"]);
    assert_eq!(Value::new_number(17), values["strtol_base_16"]);
    assert_eq!(Value::new_number(17), values["strtol_hexadecimal_prefix"]);
    assert_eq!(Value::new_number(9), values["strtol_octal_prefix"]);
    assert_eq!(Value::new_number(2147483647), values["strtol_overflow"]);
    assert_eq!(Value::new_number(0), values["strtol_base_37"]);
    assert_eq!(Value::new_number(0), values["strtol_base_1"]);
    assert_eq!(Value::new_number(0), values["strtol_base_negative"]);
}

#[test]
fn string_search_natives() {
    // Given
    let script = r#"
    vm_dump_var("strpos", strpos("foobarfoo", "foo"));
    vm_dump_var("strpos_offset", strpos("foobarfoo", "foo", 1));
    vm_dump_var("strpos_accent", strpos("éàfoo", "foo", 1));
    vm_dump_var("strpos_not_found", strpos("foobarfoo", "baz"));
    vm_dump_var("strpos_case", strpos("foobarfoo", "FOO"));
    vm_dump_var("strpos_negative_offset", strpos("foobarfoo", "foo", -1));
    vm_dump_var("strpos_empty", strpos("foobarfoo", ""));
    vm_dump_var("replacestr", replacestr("ep18_17", "ep18_", ""));
    vm_dump_var("replacestr_case", replacestr("Donkey", "don", "mon"));
    vm_dump_var("replacestr_ignore_case", replacestr("Donkey", "don", "mon", 0));
    vm_dump_var("replacestr_count", replacestr("test test test", "test", "yay", 0, 2));
    vm_dump_var("replacestr_negative_count", replacestr("test test test", "test", "yay", 0, -1));
    vm_dump_var("countstr", countstr("aaaa", "aa"));
    vm_dump_var("countstr_case", countstr("Aaaa", "aa"));
    vm_dump_var("countstr_ignore_case", countstr("Aaaa", "aa", 0));
    "#;
    // When
    let values = run_script(script).unwrap();
    // Then
    assert_eq!(Value::new_number(0), values["strpos"]);
    assert_eq!(Value::new_number(6), values["strpos_offset"]);
    assert_eq!(Value::new_number(2), values["strpos_accent"]);
    assert_eq!(Value::new_number(-1), values["strpos_not_found"]);
    assert_eq!(Value::new_number(-1), values["strpos_case"]);
    assert_eq!(Value::new_number(-1), values["strpos_negative_offset"]);
    assert_eq!(Value::new_number(-1), values["strpos_empty"]);
    assert_eq!(Value::new_string("17".to_string()), values["replacestr"]);
    assert_eq!(Value::new_string("Donkey".to_string()), values["replacestr_case"]);
    assert_eq!(Value::new_string("monkey".to_string()), values["replacestr_ignore_case"]);
    assert_eq!(Value::new_string("yay yay test".to_string()), values["replacestr_count"]);
    assert_eq!(Value::new_string("yay yay yay".to_string()), values["replacestr_negative_count"]);
    assert_eq!(Value::new_number(2), values["countstr"]);
    assert_eq!(Value::new_number(1), values["countstr_case"]);
    assert_eq!(Value::new_number(2), values["countstr_ignore_case"]);
}

#[test]
fn string_search_natives_with_empty_search_or_zero_count() {
    // Given
    let replacestr_empty_search = r#"
    vm_dump_var("text", replacestr("test", "", "yay"));
    "#;
    let countstr_empty_search = r#"
    vm_dump_var("count", countstr("test", ""));
    "#;
    let replacestr_zero_count = r#"
    vm_dump_var("text", replacestr("test", "test", "yay", 1, 0));
    "#;
    // When
    let replacestr_empty_search_error = run_script(replacestr_empty_search).err().unwrap();
    let countstr_empty_search_error = run_script(countstr_empty_search).err().unwrap();
    let replacestr_zero_count_error = run_script(replacestr_zero_count).err().unwrap();
    // Then
    assert_eq!("replacestr second argument should not be empty", replacestr_empty_search_error.message);
    assert_eq!("countstr second argument should not be empty", countstr_empty_search_error.message);
    assert_eq!("replacestr fifth argument should not be 0", replacestr_zero_count_error.message);
}

#[test]
fn countinarray() {
    // Given
    let script = r#"
    setarray .@card[0], 0, 4001, 4002, 4001;
    .@enchant_id = 4001;
    setarray .@a[0], 1, 1, 2;
    setarray .@b[0], 1, 1, 2;
    setarray .@names$[0], "x", "y", "x";
    setarray $global[0], 4001, 5, 4001;
    .@partly_filled[3] = 7;
    .@partly_filled_names$[2] = "x";
    .@empty[0] = 1;
    deletearray .@empty[0], 1;
    vm_dump_var("from_index_0", countinarray(.@card[0], .@enchant_id));
    vm_dump_var("from_index_2", countinarray(.@card[2], .@enchant_id));
    vm_dump_var("whole_arrays", countinarray(.@a, .@b));
    vm_dump_var("from_index_2_both", countinarray(.@a[2], .@b[2]));
    vm_dump_var("scalar_first", countinarray(.@enchant_id, .@card));
    vm_dump_var("scalars", countinarray(.@enchant_id, 4001));
    vm_dump_var("getd", countinarray(.@card, getd(".@enchant_id")));
    vm_dump_var("strings", countinarray(.@names$, "x"));
    vm_dump_var("zero", countinarray(.@card, 0));
    vm_dump_var("global", countinarray($global[0], .@enchant_id));
    vm_dump_var("number_without_value", countinarray(.@partly_filled[0], 0));
    vm_dump_var("string_without_value", countinarray(.@partly_filled_names$[0], ""));
    vm_dump_var("empty", countinarray(.@empty, 1));
    vm_dump_var("empty_before_other_checks", countinarray(.@empty[5], "x"));
    "#;
    // When
    let values = run_script(script).unwrap();
    // Then
    assert_eq!(Value::new_number(2), values["from_index_0"]);
    assert_eq!(Value::new_number(1), values["from_index_2"]);
    assert_eq!(Value::new_number(5), values["whole_arrays"]);
    assert_eq!(Value::new_number(1), values["from_index_2_both"]);
    assert_eq!(Value::new_number(2), values["scalar_first"]);
    assert_eq!(Value::new_number(1), values["scalars"]);
    assert_eq!(Value::new_number(2), values["getd"]);
    assert_eq!(Value::new_number(2), values["strings"]);
    assert_eq!(Value::new_number(1), values["zero"]);
    assert_eq!(Value::new_number(2), values["global"]);
    assert_eq!(Value::new_number(3), values["number_without_value"]);
    assert_eq!(Value::new_number(2), values["string_without_value"]);
    assert_eq!(Value::new_number(0), values["empty"]);
    assert_eq!(Value::new_number(0), values["empty_before_other_checks"]);
}

#[test]
fn countinarray_with_wrong_index_or_type() {
    // Given
    let index_after_end = r#"
    setarray .@a[0], 1, 2;
    vm_dump_var("count", countinarray(.@a[2], 1));
    "#;
    let negative_index = r#"
    setarray .@a[0], 1, 2;
    .@index = -1;
    vm_dump_var("count", countinarray(1, .@a[.@index]));
    "#;
    let different_types = r#"
    setarray .@a[0], 1, 2;
    vm_dump_var("count", countinarray(.@a, "1"));
    "#;
    // When
    let index_after_end_error = run_script(index_after_end).err().unwrap();
    let negative_index_error = run_script(negative_index).err().unwrap();
    let different_types_error = run_script(different_types).err().unwrap();
    // Then
    assert_eq!("countinarray start index should be lower than array size", index_after_end_error.message);
    assert_eq!("countinarray start index should be lower than array size", negative_index_error.message);
    assert_eq!("countinarray arguments should be both strings or both numbers", different_types_error.message);
}

#[test]
fn search_in_array_never_filled() {
    // Given
    let without_other_array = r#"
    if (0) {
        setarray .@a[0], 1;
    }
    vm_dump_var("array_first", countinarray(.@a, 1));
    vm_dump_var("array_second", countinarray(1, .@a));
    vm_dump_var("inarray", inarray(.@a, 1));
    "#;
    let with_other_array = r#"
    setarray .@filled[0], 1, 2;
    if (0) {
        setarray .@a[0], 1;
    }
    vm_dump_var("array_first", countinarray(.@a, .@filled));
    vm_dump_var("array_second", countinarray(.@filled, .@a));
    vm_dump_var("inarray", inarray(.@a, 1));
    "#;
    for script in [without_other_array, with_other_array] {
        // When
        let values = run_script(script).unwrap();
        // Then
        assert_eq!(Value::new_number(0), values["array_first"]);
        assert_eq!(Value::new_number(0), values["array_second"]);
        assert_eq!(Value::new_number(-1), values["inarray"]);
    }
}

#[test]
fn rand_with_one_argument() {
    // Given
    let script = r#"
    .@zero = 0;
    .@one = 0;
    .@two = 0;
    .@other = 0;
    for (.@i = 0; .@i < 1000; .@i++) {
        .@r = rand(3);
        if (.@r == 0) .@zero++;
        else if (.@r == 1) .@one++;
        else if (.@r == 2) .@two++;
        else .@other++;
    }
    vm_dump_var("zero", .@zero);
    vm_dump_var("one", .@one);
    vm_dump_var("two", .@two);
    vm_dump_var("other", .@other);
    "#;
    // When
    let values = run_script(script).unwrap();
    // Then
    assert_eq!(Value::new_number(0), values["other"]);
    for name in ["zero", "one", "two"] {
        assert!(values[name].number_value().unwrap() > 0, "{} never appears", name);
    }
}

#[test]
fn rand_with_range_below_two_is_a_runtime_error() {
    for range in [1, 0, -5] {
        // Given
        let script = format!(r#"
        .@range = {};
        vm_dump_var("r", rand(.@range));
        "#, range);
        // When
        let runtime_error = run_script(&script).err().unwrap();
        // Then
        assert_eq!(format!("rand range should be at least 2, but was {}", range), runtime_error.message);
    }
}

#[test]
fn rand_includes_both_bounds() {
    // Given
    let script = r#"
    .@smallest = 100;
    .@largest = -100;
    for (.@i = 0; .@i < 1000; .@i++) {
        .@a = rand(5, 7);
        .@b = rand(7, 5);
        if (.@a < .@smallest) .@smallest = .@a;
        if (.@b < .@smallest) .@smallest = .@b;
        if (.@a > .@largest) .@largest = .@a;
        if (.@b > .@largest) .@largest = .@b;
    }
    vm_dump_var("smallest", .@smallest);
    vm_dump_var("largest", .@largest);
    "#;
    // When
    let values = run_script(script).unwrap();
    // Then
    assert_eq!(Value::new_number(5), values["smallest"]);
    assert_eq!(Value::new_number(7), values["largest"]);
}

#[test]
fn rand_with_equal_bounds_is_a_runtime_error() {
    // Given
    let script = r#"
    vm_dump_var("r", rand(4, 4));
    "#;
    // When
    let runtime_error = run_script(script).err().unwrap();
    // Then
    assert_eq!("rand minimum and maximum should be different, but both were 4", runtime_error.message);
}
