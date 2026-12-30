
use std::collections::HashMap;

use std::sync::{Arc, Mutex};
use rathena_script_lang_interpreter::lang::compiler;


use rathena_script_lang_interpreter::lang::vm::{DebugFlag, Vm};
use crate::common::{compile, compile_script, Event, VmHook};

mod common;

#[test]
fn simple_label() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile_script(r#"
    .@a$ = "hello world";
    ItDoesNothing:
        .@b$ = "variable in label 1";
    ItDoesNothing1:
        .@c$ = "variable in label 2";
        vm_dump_locals();
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(String::from("hello world"), events.lock().unwrap().get("a").unwrap().value.string_value().unwrap().clone());
    assert_eq!(String::from("variable in label 1"), events.lock().unwrap().get("b").unwrap().value.string_value().unwrap().clone());
    assert_eq!(String::from("variable in label 2"), events.lock().unwrap().get("c").unwrap().value.string_value().unwrap().clone());
}


#[test]
fn simple_label_with_goto() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile_script(r#"
    .@a$ = "hello world";
    goto AssignC;
    Skipped:
        .@b$ = "variable in label 1";
    AssignC:
        .@c$ = "variable in label 2";
    AssignD:
        .@d$ = "variable in label 3";
    vm_dump_locals();

    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(String::from("hello world"), events.lock().unwrap().get("a").unwrap().value.string_value().unwrap().clone());
    assert_eq!(true, events.lock().unwrap().get("b").is_none());
    assert_eq!(String::from("variable in label 2"), events.lock().unwrap().get("c").unwrap().value.string_value().unwrap().clone());
    assert_eq!(String::from("variable in label 3"), events.lock().unwrap().get("d").unwrap().value.string_value().unwrap().clone());
}

#[test]
fn label_with_goto_inside() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile_script(r#"
    .@a$ = "hello world";
    goto Second;
    First:
        .@b$ = "variable in label 1";
        goto End;
    Second:
        .@c$ = "variable in label 2";
        goto First;
    Third:
        .@d$ = "variable in label 3";
    End:
    vm_dump_locals();
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(String::from("variable in label 1"), events.lock().unwrap().get("b").unwrap().value.string_value().unwrap().clone());
    assert_eq!(String::from("variable in label 2"), events.lock().unwrap().get("c").unwrap().value.string_value().unwrap().clone());
    assert_eq!(true, events.lock().unwrap().get("d").is_none());
}


#[test]
fn label_with_goto_in_a_function() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile_script(r#"
    goto Second;
    First:
        .@b$ = "variable in label 1";
        goto_end();
    Second:
        .@c$ = "variable in label 2";
        goto First;
    Third:
        .@d$ = "variable in label 3";
        goto First; // Hopefully this is never reach or we would have infinite loop
    End:
        .@endd$ = "the end";

    vm_dump_locals();
    function goto_end {
        goto End;
    }
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(String::from("variable in label 1"), events.lock().unwrap().get("b").unwrap().value.string_value().unwrap().clone());
    assert_eq!(String::from("variable in label 2"), events.lock().unwrap().get("c").unwrap().value.string_value().unwrap().clone());
    assert_eq!(true, events.lock().unwrap().get("d").is_none());
    assert_eq!(String::from("the end"), events.lock().unwrap().get("endd").unwrap().value.string_value().unwrap().clone());
}

#[test]
fn label_with_goto_in_a_nested_function() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile_script(r#"
    goto Second;
    First:
        .@b$ = "variable in label 1";
        my_func();
    Second:
        .@c$ = "variable in label 2";
        goto First;
    Third:
        .@d$ = "variable in label 3";
        goto First; // Hopefully this is never reach or we would have infinite loop
    End:
        .@endd$ = "the end";

    vm_dump_locals();
    function goto_end {
        goto End;
    }
    function my_func {
        goto_end();
    }
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(String::from("variable in label 1"), events.lock().unwrap().get("b").unwrap().value.string_value().unwrap().clone());
    assert_eq!(String::from("variable in label 2"), events.lock().unwrap().get("c").unwrap().value.string_value().unwrap().clone());
    assert_eq!(true, events.lock().unwrap().get("d").is_none());
    assert_eq!(String::from("the end"), events.lock().unwrap().get("endd").unwrap().value.string_value().unwrap().clone());
}

#[test]
fn callsub_with_return() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile_script(r#"
    callsub L_Style, 1, 2;
    vm_dump_var("a", 0);
    callsub L_Style, 2, 2;
    vm_dump_var("b", 0);

    L_Style:
        .@a = getarg(0);
        .@b = getarg(1);
         .@c = 1;
        for (.@i = 0; .@i < 2; .@i +=1) {
            .@c += .@i;
        }
        vm_dump_var("c", .@c);
        if (.@a < .@b) {
            return;
        } else
            end;
        end;
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(0, events.lock().unwrap().get("a").unwrap().value.number_value().unwrap().clone());
    assert_eq!(true, events.lock().unwrap().get("b").is_none());
    assert_eq!(2, events.lock().unwrap().get("c").unwrap().value.number_value().unwrap().clone());
}
#[test]
fn hook_label_after_one_op_code_is_run() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile(r#"
    - script My class -1, {
        end;
        OnInit:
            vm_dump_var("init", 1);
            end;
    }
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm, classes, Box::new(&vm_hook));
    // Then
    assert_eq!(1, events.lock().unwrap().get("init").unwrap().value.number_value().unwrap().clone());
}

#[test]
fn hook_label_ending_with_an_if_without_end() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile(r#"
    - script My class -1, {
        vm_dump_var("main", 1);
        end;
        OnInit:
            .@a = 1;
            if (.@a == 1)
                vm_dump_var("init", 1);
    }
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm, classes, Box::new(&vm_hook));
    // Then
    assert_eq!(1, events.lock().unwrap().get("init").unwrap().value.number_value().unwrap().clone());
    assert_eq!(true, events.lock().unwrap().get("main").is_none());
}

#[test]
fn goto_inside_a_hook_label() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile(r#"
    - script My class -1, {
        end;
        L_Above:
            vm_dump_var("above", 1);
            end;
        OnInit:
            .@i = 0;
        L_Loop:
            .@i++;
            if (.@i < 3) goto L_Loop;
            vm_dump_var("i", .@i);
            goto L_Above;
    }
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm, classes, Box::new(&vm_hook));
    // Then
    assert_eq!(3, events.lock().unwrap().get("i").unwrap().value.number_value().unwrap().clone());
    assert_eq!(1, events.lock().unwrap().get("above").unwrap().value.number_value().unwrap().clone());
}

#[test]
fn goto_inside_a_callsub_label() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile_script(r#"
    callsub L_Sub, 5;
    vm_dump_var("back", 1);
    end;
    L_Sub:
        .@n = 0;
        goto L_Forward;
    L_Backward:
        vm_dump_var("arg", getarg(0));
        vm_dump_var("n", .@n);
        return;
    L_Forward:
        .@n = 1;
        goto L_Backward;
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(5, events.lock().unwrap().get("arg").unwrap().value.number_value().unwrap().clone());
    assert_eq!(1, events.lock().unwrap().get("n").unwrap().value.number_value().unwrap().clone());
    assert_eq!(1, events.lock().unwrap().get("back").unwrap().value.number_value().unwrap().clone());
}

#[test]
fn switch_default_inside_a_callsub_label() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile_script(r#"
    callsub L_Sub, 7;
    vm_dump_var("back", 1);
    end;
    L_Sub:
        switch (getarg(0)) {
        case 1:
            vm_dump_var("one", 1);
            end;
        default:
            vm_dump_var("default", 1);
        }
        return;
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    Vm::execute_main_script(vm, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(1, events.lock().unwrap().get("default").unwrap().value.number_value().unwrap().clone());
    assert_eq!(true, events.lock().unwrap().get("one").is_none());
    assert_eq!(1, events.lock().unwrap().get("back").unwrap().value.number_value().unwrap().clone());
}

#[test]
fn goto_to_a_label_at_the_start_of_the_script() {
    // Given
    let passes = Arc::new(Mutex::new(Vec::<i32>::new()));
    let classes = compile(r#"
    - script My class -1, {
        L_Start:
            .n += 1;
            vm_dump_var("n", .n);
            if (.n == 1) goto L_Start;
            if (.n == 2) go_start();
            end;
        function go_start {
            goto L_Start;
        }
        OnInit:
            .n = 0;
            end;
    }
    "#, compiler::DebugFlag::None.value()).unwrap();
    let passes_clone = passes.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { passes_clone.lock().unwrap().push(e.value.number_value().unwrap()); }));
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    let (class_reference, instance_reference) = Vm::create_instance(vm.clone(), "Myclass".to_string(), Box::new(&vm_hook), vec![]).unwrap();
    Vm::run_main_function(vm, class_reference, instance_reference, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(vec![1, 2, 3], *passes.lock().unwrap());
}

#[test]
fn goto_in_a_function_called_by_a_hook_label_is_a_runtime_error() {
    // Given
    let classes = compile(r#"
    - script My class -1, {
        end;
        L_Target:
            end;
        function go {
            goto L_Target;
        }
        OnInstanceInit:
            go();
            end;
    }
    "#, compiler::DebugFlag::None.value()).unwrap();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    let vm_hook = VmHook::new( Box::new(|_e| {}));
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    // When
    let result = Vm::create_instance(vm, "Myclass".to_string(), Box::new(&vm_hook), vec![]);
    // Then
    assert!(result.unwrap_err().message.contains("\"goto\" can't leave a function called from \"_OnInstanceInit\""));
}

#[test]
fn labels_inside_global_functions() {
    // Given
    let events = Arc::new(Mutex::new(Vec::<(String, i32)>::new()));
    let classes = compile(r#"
    function script F_A {
        callsub S_Dump, 1;
        return;
        S_Dump:
            vm_dump_var("A", getarg(0));
            return;
    }
    function script F_B {
        .@i = 0;
        L_Loop:
            .@i += 1;
            if (.@i < 3) goto L_Loop;
        callsub S_Dump, .@i;
        return;
        S_Dump:
            vm_dump_var("B", getarg(0));
            return;
    }
    - script My class -1, {
        F_A();
        F_B();
    }
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().push((e.name.clone(), e.value.number_value().unwrap())); }));
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    let (class_reference, instance_reference) = Vm::create_instance(vm.clone(), "Myclass".to_string(), Box::new(&vm_hook), vec![]).unwrap();
    Vm::run_main_function(vm, class_reference, instance_reference, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(vec![("A".to_string(), 1), ("B".to_string(), 3)], *events.lock().unwrap());
}

#[test]
fn goto_can_not_leave_a_function_written_in_a_global_function() {
    // When
    let result = compile(r#"
    function script F_A {
        go_end();
        L_End:
            return;
        function go_end {
            goto L_End;
        }
    }
    "#, compiler::DebugFlag::None.value());
    // Then
    let errors = result.unwrap_err();
    assert_eq!(1, errors.len());
    assert_eq!("Undefined label \"L_End\"", errors[0].message);
}
