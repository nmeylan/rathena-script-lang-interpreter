mod common;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use rathena_script_lang_interpreter::lang::compiler;
use rathena_script_lang_interpreter::lang::vm::{DebugFlag, Vm};
use crate::common::{compile_script, Event, VmHook};


#[test]
fn bit_and() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    .@a = 1 & 255;
    .@b = 16 & 128;
    .@c = 16 & 255;
    .@d = 16 & 255 & 128;
    vm_dump_var("a", .@a);
    vm_dump_var("b", .@b);
    vm_dump_var("c", .@c);
    vm_dump_var("d", .@d);
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(1, events.lock().unwrap().get("a").unwrap().value.number_value().unwrap().clone());
    assert_eq!(0, events.lock().unwrap().get("b").unwrap().value.number_value().unwrap().clone());
    assert_eq!(16, events.lock().unwrap().get("c").unwrap().value.number_value().unwrap().clone());
    assert_eq!(0, events.lock().unwrap().get("d").unwrap().value.number_value().unwrap().clone());
}
#[test]
fn bit_or() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    .@a = 1 | 255;
    .@b = 16 | 128;
    .@c = 16 | 255;
    .@d = 16 | 32 | 128 ;
    vm_dump_var("a", .@a);
    vm_dump_var("b", .@b);
    vm_dump_var("c", .@c);
    vm_dump_var("d", .@d);
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(255, events.lock().unwrap().get("a").unwrap().value.number_value().unwrap().clone());
    assert_eq!(144, events.lock().unwrap().get("b").unwrap().value.number_value().unwrap().clone());
    assert_eq!(255, events.lock().unwrap().get("c").unwrap().value.number_value().unwrap().clone());
    assert_eq!(176, events.lock().unwrap().get("d").unwrap().value.number_value().unwrap().clone());
}

#[test]
fn bitwise_not() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    .@a = ~2;
    .@b = ~16;
    .@c = ~769;
    vm_dump_var("a", .@a & 1);
    vm_dump_var("b", .@b & 16);
    vm_dump_var("c", .@b & 32);
    vm_dump_var("d", .@c & 32);
    vm_dump_var("e", .@c & 512);
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(1, events.lock().unwrap().get("a").unwrap().value.number_value().unwrap().clone());
    assert_eq!(0, events.lock().unwrap().get("b").unwrap().value.number_value().unwrap().clone());
    assert_eq!(32, events.lock().unwrap().get("c").unwrap().value.number_value().unwrap().clone());
    assert_eq!(32, events.lock().unwrap().get("d").unwrap().value.number_value().unwrap().clone());
    assert_eq!(0, events.lock().unwrap().get("e").unwrap().value.number_value().unwrap().clone());
}

#[test]
fn operators_of_equal_precedence_are_grouped_from_the_left() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    vm_dump_var("a", 10 - 3 - 2);
    vm_dump_var("b", 10 - 3 + 2);
    vm_dump_var("c", 100 / 10 / 5);
    vm_dump_var("d", 100 / 10 * 5);
    vm_dump_var("e", 2 * 7 % 4);
    vm_dump_var("f", 256 >> 2 << 1);
    vm_dump_var("g", 20 - 2 * 3 - 4 / 2 - 1);
    vm_dump_var("h", 10 - (3 - 2));
    vm_dump_var("i", 10 - 3 - 2 == 5 ? 100 / 10 / 5 : 0);
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(5, events.lock().unwrap().get("a").unwrap().value.number_value().unwrap().clone());
    assert_eq!(9, events.lock().unwrap().get("b").unwrap().value.number_value().unwrap().clone());
    assert_eq!(2, events.lock().unwrap().get("c").unwrap().value.number_value().unwrap().clone());
    assert_eq!(50, events.lock().unwrap().get("d").unwrap().value.number_value().unwrap().clone());
    assert_eq!(2, events.lock().unwrap().get("e").unwrap().value.number_value().unwrap().clone());
    assert_eq!(128, events.lock().unwrap().get("f").unwrap().value.number_value().unwrap().clone());
    assert_eq!(11, events.lock().unwrap().get("g").unwrap().value.number_value().unwrap().clone());
    assert_eq!(9, events.lock().unwrap().get("h").unwrap().value.number_value().unwrap().clone());
    assert_eq!(2, events.lock().unwrap().get("i").unwrap().value.number_value().unwrap().clone());
}

#[test]
fn string_concatenation_is_grouped_from_the_left() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    vm_dump_var("a", 10 - 3 + "x");
    vm_dump_var("b", "x" + 1 + 2);
    vm_dump_var("c", "a" + 5 * 3 + "x");
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!("7x", events.lock().unwrap().get("a").unwrap().value.string_value().unwrap().clone());
    assert_eq!("x12", events.lock().unwrap().get("b").unwrap().value.string_value().unwrap().clone());
    assert_eq!("a15x", events.lock().unwrap().get("c").unwrap().value.string_value().unwrap().clone());
}

#[test]
fn subtraction_from_string_concatenation_is_an_error() {
    // Given
    let script = r#".@a$ = "x" + 5 - 3;"#;
    // When
    let result = compile_script(script, compiler::DebugFlag::None.value());
    // Then
    let errors = result.err().unwrap();
    assert_eq!(1, errors.len());
    assert!(errors[0].message().starts_with("Subtraction operator \"-\" is not allowed for String\n"));
}

#[test]
fn bit_xor() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    vm_dump_var("a", 5 ^ 3);
    vm_dump_var("b", 6 ^ 3 ^ 1);
    vm_dump_var("c", 1 | 6 ^ 3 & 2);
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(6, events.lock().unwrap().get("a").unwrap().value.number_value().unwrap().clone());
    assert_eq!(4, events.lock().unwrap().get("b").unwrap().value.number_value().unwrap().clone());
    assert_eq!(5, events.lock().unwrap().get("c").unwrap().value.number_value().unwrap().clone());
}

#[test]
fn bit_xor_with_string_is_an_error() {
    // Given
    let script = r#".@a = 1 ^ "x";"#;
    // When
    let result = compile_script(script, compiler::DebugFlag::None.value());
    // Then
    let errors = result.err().unwrap();
    assert!(errors[0].message().starts_with("Xor operator \"^\" is not allowed for String\n"));
}

#[test]
fn division_by_zero_is_a_runtime_error() {
    for operator in ["/", "%"] {
        // Given
        let script = compile_script(&format!(r#"
    .@zero = 0;
    .@a = 10 {} .@zero;
    "#, operator), compiler::DebugFlag::None.value()).unwrap();
        let vm = crate::common::setup_vm(DebugFlag::None.value());
        // When
        let vm_hook = VmHook::new( Box::new(|_| {}));
        Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
        let runtime_error = Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).err().unwrap();
        // Then
        assert_eq!(format!("Division by zero\n_MainScript 4:13.\nl4\t    .@a = 10 {} .@zero;\n\t             ^\n\n", operator), runtime_error.message());
    }
}

#[test]
fn compound_assignments_use_the_current_value() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    .@a = 7;
    .b = 7;
    'c = 7;
    $d = 7;
    setarray .@e[0], 5, 7;
    setarray @f[0], 5, 7;
    .@g = 7;
    .@h = 7;
    .@a *= 3;
    .b /= 2;
    'c %= 4;
    $d <<= 2;
    .@e[1] >>= 1;
    @f[1] &= 12;
    .@g ^= 12;
    .@h |= 8;
    vm_dump_var("a", .@a);
    vm_dump_var("b", .b);
    vm_dump_var("c", 'c);
    vm_dump_var("d", $d);
    vm_dump_var("e", .@e[1]);
    vm_dump_var("f", @f[1]);
    vm_dump_var("g", .@g);
    vm_dump_var("h", .@h);
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(21, events.lock().unwrap().get("a").unwrap().value.number_value().unwrap().clone());
    assert_eq!(3, events.lock().unwrap().get("b").unwrap().value.number_value().unwrap().clone());
    assert_eq!(3, events.lock().unwrap().get("c").unwrap().value.number_value().unwrap().clone());
    assert_eq!(28, events.lock().unwrap().get("d").unwrap().value.number_value().unwrap().clone());
    assert_eq!(3, events.lock().unwrap().get("e").unwrap().value.number_value().unwrap().clone());
    assert_eq!(4, events.lock().unwrap().get("f").unwrap().value.number_value().unwrap().clone());
    assert_eq!(11, events.lock().unwrap().get("g").unwrap().value.number_value().unwrap().clone());
    assert_eq!(15, events.lock().unwrap().get("h").unwrap().value.number_value().unwrap().clone());
}

#[test]
fn compound_assignment_on_a_string_variable_is_an_error() {
    // Given
    let script = r#".@a$ = "a"; .@a$ *= "x";"#;
    // When
    let result = compile_script(script, compiler::DebugFlag::None.value());
    // Then
    let errors = result.err().unwrap();
    assert_eq!(1, errors.len());
    assert!(errors[0].message().starts_with("Operator \"*=\" is not allowed for String\n"));
}

#[test]
fn decrement_subtracts_one_from_the_variable() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    .@a = 5;
    $b = 5;
    'c = 5;
    .@d = 5;
    .@returned_a = .@a--;
    $b--;
    'c--;
    .@returned_d = --.@d;
    vm_dump_var("a", .@a);
    vm_dump_var("b", $b);
    vm_dump_var("c", 'c);
    vm_dump_var("d", .@d);
    vm_dump_var("returned_a", .@returned_a);
    vm_dump_var("returned_d", .@returned_d);
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(4, events.lock().unwrap().get("a").unwrap().value.number_value().unwrap().clone());
    assert_eq!(4, events.lock().unwrap().get("b").unwrap().value.number_value().unwrap().clone());
    assert_eq!(4, events.lock().unwrap().get("c").unwrap().value.number_value().unwrap().clone());
    assert_eq!(4, events.lock().unwrap().get("d").unwrap().value.number_value().unwrap().clone());
    assert_eq!(5, events.lock().unwrap().get("returned_a").unwrap().value.number_value().unwrap().clone());
    assert_eq!(4, events.lock().unwrap().get("returned_d").unwrap().value.number_value().unwrap().clone());
}

#[test]
fn logical_operators_accept_every_number_other_than_zero_as_true() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    vm_dump_var("a", 3 || 0);
    vm_dump_var("b", 0 || 2);
    vm_dump_var("c", -3 && 1);
    vm_dump_var("d", 0 || 0);
    vm_dump_var("e", 2 && 0);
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
    assert_eq!(1, events.lock().unwrap().get("c").unwrap().value.number_value().unwrap().clone());
    assert_eq!(0, events.lock().unwrap().get("d").unwrap().value.number_value().unwrap().clone());
    assert_eq!(0, events.lock().unwrap().get("e").unwrap().value.number_value().unwrap().clone());
}

#[test]
fn unary_minus_negates_its_operand() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    function dump_arguments {
        vm_dump_var("e", getarg(0));
        vm_dump_var("f", getarg(1));
    }
    .@b = 5;
    vm_dump_var("a", -.@b);
    vm_dump_var("b", 10 + -.@b * 2);
    vm_dump_var("c", -(.@b - 2) - 1);
    vm_dump_var("d", -pow(.@b, 2));
    dump_arguments -.@b, -.@b;
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(-5, events.lock().unwrap().get("a").unwrap().value.number_value().unwrap().clone());
    assert_eq!(0, events.lock().unwrap().get("b").unwrap().value.number_value().unwrap().clone());
    assert_eq!(-4, events.lock().unwrap().get("c").unwrap().value.number_value().unwrap().clone());
    assert_eq!(-25, events.lock().unwrap().get("d").unwrap().value.number_value().unwrap().clone());
    assert_eq!(-5, events.lock().unwrap().get("e").unwrap().value.number_value().unwrap().clone());
    assert_eq!(-5, events.lock().unwrap().get("f").unwrap().value.number_value().unwrap().clone());
}

#[test]
fn hexadecimal_number() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let script = compile_script(r#"
    vm_dump_var("a", 0xFF0000);
    vm_dump_var("b", -0x10);
    vm_dump_var("c", -2147483648);
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), script, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(16711680, events.lock().unwrap().get("a").unwrap().value.number_value().unwrap().clone());
    assert_eq!(-16, events.lock().unwrap().get("b").unwrap().value.number_value().unwrap().clone());
    assert_eq!(-2147483648, events.lock().unwrap().get("c").unwrap().value.number_value().unwrap().clone());
}

#[test]
fn number_over_32_bits_is_an_error() {
    // Given
    let script = r#".@a = 0xFFFFFFFF;"#;
    // When
    let result = compile_script(script, compiler::DebugFlag::None.value());
    // Then
    let errors = result.err().unwrap();
    assert_eq!(1, errors.len());
    assert!(errors[0].message().starts_with("Number \"0xFFFFFFFF\" does not fit in 32 bits.\n"), "{}", errors[0].message());
}
