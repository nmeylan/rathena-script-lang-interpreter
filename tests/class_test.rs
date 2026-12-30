
use std::collections::HashMap;

use std::sync::{Arc, Mutex};
use rathena_script_lang_interpreter::lang::class::Instance;
use rathena_script_lang_interpreter::lang::compiler;
use rathena_script_lang_interpreter::lang::value::Value;


use rathena_script_lang_interpreter::lang::vm::{DebugFlag, Vm};
use crate::common::{compile, Event, VmHook};

mod common;

#[test]
fn simple_class_test() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile(r#"
    - script My class -1, {
        .@a$ = global_func_hello();
        my_func(.@a$);
        function my_func {
            .@a$ = getarg(0) + " world";
            vm_dump_var("a", .@a$);
        }
    }

    function global_func_hello {
        return "hello";
    }
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    let (class_reference, instance_reference) = Vm::create_instance(vm.clone(), "Myclass".to_string(), Box::new(&vm_hook), vec![]).unwrap();
    Vm::run_main_function(vm, class_reference, instance_reference, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(String::from("hello world"), events.lock().unwrap().get("a").unwrap().value.string_value().unwrap().clone());
}

#[test]
fn instance_variable_test() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile(r#"
    - script My class -1, {
        'counter = 0;
        function inc1 {
            'counter = 'counter + 1;
        }
        function inc2 {
            'counter = 'counter + 2;
        }
        inc1();
        inc2();
        vm_dump_var("counter", 'counter);
    }
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let i = Arc::new(Mutex::new(0));
    let vm_hook = VmHook::new(Box::new(move |e| {
        let i1 = *i.lock().unwrap();
        *i.lock().unwrap() = i1 + 1;
        events_clone.lock().unwrap().insert(format!("{}{}", e.name, *i.lock().unwrap()), e);
    }));
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    let (class_reference, instance_reference) = Vm::create_instance(vm.clone(), "Myclass".to_string(), Box::new(&vm_hook), vec![]).unwrap();
    Vm::run_main_function(vm.clone(), class_reference, instance_reference, Box::new(&vm_hook), vec![]).unwrap();
    let (class_reference, instance_reference) = Vm::create_instance(vm.clone(), "Myclass".to_string(), Box::new(&vm_hook), vec![]).unwrap();
    Vm::run_main_function(vm, class_reference, instance_reference, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(3, events.lock().unwrap().get("counter1").unwrap().value.number_value().unwrap().clone());
    assert_eq!(3, events.lock().unwrap().get("counter2").unwrap().value.number_value().unwrap().clone());
}

#[test]
fn static_variable_test() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile(r#"
    - script My class -1, {
        .counter = 0;
        function inc1 {
            .counter = .counter + 1;
        }
        function inc2 {
            .counter = .counter + 2;
        }
        inc1();
        inc2();
        vm_dump_var("counter", .counter);
    }
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let i = Arc::new(Mutex::new(0));
    let vm_hook = VmHook::new(Box::new(move |e| {
        let i1 = *i.lock().unwrap();
        *i.lock().unwrap() = i1 + 1;
        events_clone.lock().unwrap().insert(format!("{}{}", e.name, *i.lock().unwrap()), e);
    }));
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    let (class_reference, instance_reference) = Vm::create_instance(vm.clone(), "Myclass".to_string(), Box::new(&vm_hook), vec![]).unwrap();
    Vm::run_main_function(vm.clone(), class_reference, instance_reference, Box::new(&vm_hook), vec![]).unwrap();
    let (class_reference, instance_reference) = Vm::create_instance(vm.clone(), "Myclass".to_string(), Box::new(&vm_hook), vec![]).unwrap();
    Vm::run_main_function(vm, class_reference, instance_reference, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(3, events.lock().unwrap().get("counter1").unwrap().value.number_value().unwrap().clone());
    assert_eq!(3, events.lock().unwrap().get("counter2").unwrap().value.number_value().unwrap().clone());
}

#[test]
fn on_init_hook_test() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile(r#"
    - script My class -1, {
        inc();
        function inc {
            .counter = .counter + 1;
            .array[0] += 1;
            .hello$ = .hello$ + .hello$;
            vm_dump_var("counter", .counter);
            vm_dump_var("hello_str", .hello$);
            .@a = .array[0];
            vm_dump_var("array_index0_", .@a);
        }
        end;
        OnInit:
            .@zero = 0;
            setarray(.array[0], 1, 2, 3, 4);
            .@hello$ = "hello";
            .counter = .@zero;
            .hello$ = .@hello$;
            end;
    }
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let i: Arc<Mutex<HashMap<String, usize>>> = Arc::new(Mutex::new(HashMap::new()));
    let vm_hook = VmHook::new(Box::new(move |e| {
        let i1 = *i.lock().unwrap().get(&e.name).unwrap_or(&0_usize);
        i.lock().unwrap().insert(e.name.clone(), i1 + 1);
        events_clone.lock().unwrap().insert(format!("{}{}", e.name, i1 + 1), e);
    }));
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    let (class_reference, instance_reference) = Vm::create_instance(vm.clone(), "Myclass".to_string(), Box::new(&vm_hook), vec![]).unwrap();
    Vm::run_main_function(vm.clone(), class_reference, instance_reference, Box::new(&vm_hook), vec![]).unwrap();
    let (class_reference, instance_reference) = Vm::create_instance(vm.clone(), "Myclass".to_string(), Box::new(&vm_hook), vec![]).unwrap();
    Vm::run_main_function(vm, class_reference, instance_reference, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(1, events.lock().unwrap().get("counter1").unwrap().value.number_value().unwrap().clone());
    assert_eq!(2, events.lock().unwrap().get("counter2").unwrap().value.number_value().unwrap().clone());
    assert_eq!(2, events.lock().unwrap().get("array_index0_1").unwrap().value.number_value().unwrap().clone());
    assert_eq!(3, events.lock().unwrap().get("array_index0_2").unwrap().value.number_value().unwrap().clone());
    assert_eq!(String::from("hellohello"), events.lock().unwrap().get("hello_str1").unwrap().value.string_value().unwrap().clone());
    assert_eq!(String::from("hellohellohellohello"), events.lock().unwrap().get("hello_str2").unwrap().value.string_value().unwrap().clone());
}

#[test]
fn on_instance_init_hook_test() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile(r#"
    - script My class -1, {
        inc();
        end;
        function inc {
            'counter = 'counter + 1;
            'hello$ = 'hello$ + 'hello$;
            'array_counter = 'array[0] + 1;
            vm_dump_var("counter", 'counter);
            vm_dump_var("hello_str", 'hello$);
            vm_dump_var("array_counter", 'array_counter);
            vm_dump_var("array_index3_", 'array[3]);
        }
        OnInstanceInit:
            .@zero = 0;
            setarray('array[0], 1, 2, 3, 4);
            .@hello$ = "hello";
            'counter = .@zero;
            'hello$ = .@hello$;
            end;
    }
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let i: Arc<Mutex<HashMap<String, usize>>> = Arc::new(Mutex::new(HashMap::new()));
    let vm_hook = VmHook::new(Box::new(move |e| {
        let i1 = *i.lock().unwrap().get(&e.name).unwrap_or(&0_usize);
        i.lock().unwrap().insert(e.name.clone(), i1 + 1);
        events_clone.lock().unwrap().insert(format!("{}{}", e.name, i1 + 1), e);
    }));
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    let (class_reference, instance_reference) = Vm::create_instance(vm.clone(), "Myclass".to_string(), Box::new(&vm_hook), vec![]).unwrap();
    Vm::run_main_function(vm.clone(), class_reference, instance_reference, Box::new(&vm_hook), vec![]).unwrap();
    let (class_reference, instance_reference) = Vm::create_instance(vm.clone(), "Myclass".to_string(), Box::new(&vm_hook), vec![]).unwrap();
    Vm::run_main_function(vm, class_reference, instance_reference, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(1, events.lock().unwrap().get("counter1").unwrap().value.number_value().unwrap().clone());
    assert_eq!(1, events.lock().unwrap().get("counter2").unwrap().value.number_value().unwrap().clone());
    assert_eq!(2, events.lock().unwrap().get("array_counter1").unwrap().value.number_value().unwrap().clone());
    assert_eq!(2, events.lock().unwrap().get("array_counter2").unwrap().value.number_value().unwrap().clone());
    assert_eq!(4, events.lock().unwrap().get("array_index3_1").unwrap().value.number_value().unwrap().clone());
    assert_eq!(4, events.lock().unwrap().get("array_index3_2").unwrap().value.number_value().unwrap().clone());
    assert_eq!(String::from("hellohello"), events.lock().unwrap().get("hello_str1").unwrap().value.string_value().unwrap().clone());
    assert_eq!(String::from("hellohello"), events.lock().unwrap().get("hello_str2").unwrap().value.string_value().unwrap().clone());
}


#[test]
fn create_instance_with_arguments() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile(r#"
    - script My class -1, {
        OnInstanceInit:
            'hello$ = getarg(0);
            println('hello$);
            vm_dump_var("hello_str", 'hello$);
            end;
    }
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    let (_class_reference, _instance_reference) = Vm::create_instance(vm, "Myclass".to_string(), Box::new(&vm_hook), vec![Value::new_string("Hello".to_string())]).unwrap();
    assert_eq!(String::from("Hello"), events.lock().unwrap().get("hello_str").unwrap().value.string_value().unwrap().clone());
}

#[test]
fn setd_instance_variable() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile(r#"
    - script My class -1, {
        inc();
        end;
        function inc {
            setd "'counter", 'counter + 1;
            vm_dump_var("counter", 'counter);
            vm_dump_var("counter_getd", getd("'cou"+"nter"));
            vm_dump_var("my_array", getd("'my_array[" + 1 + "]$"));
        }
        OnInstanceInit:
            setd "'counter", 0;
            setd("'my_array[" + 1 + "]$", "hello_world array");
            end;
    }
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let i: Arc<Mutex<HashMap<String, usize>>> = Arc::new(Mutex::new(HashMap::new()));
    let vm_hook = VmHook::new(Box::new(move |e| {
        let i1 = *i.lock().unwrap().get(&e.name).unwrap_or(&0_usize);
        i.lock().unwrap().insert(e.name.clone(), i1 + 1);
        events_clone.lock().unwrap().insert(format!("{}{}", e.name, i1 + 1), e);
    }));
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    let (class_reference, instance_reference) = Vm::create_instance(vm.clone(), "Myclass".to_string(), Box::new(&vm_hook), vec![]).unwrap();
    Vm::run_main_function(vm.clone(), class_reference, instance_reference, Box::new(&vm_hook), vec![]).unwrap();
    let (class_reference, instance_reference) = Vm::create_instance(vm.clone(), "Myclass".to_string(), Box::new(&vm_hook), vec![]).unwrap();
    Vm::run_main_function(vm, class_reference, instance_reference, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(1, events.lock().unwrap().get("counter1").unwrap().value.number_value().unwrap().clone());
    assert_eq!(1, events.lock().unwrap().get("counter2").unwrap().value.number_value().unwrap().clone());
    assert_eq!(1, events.lock().unwrap().get("counter_getd1").unwrap().value.number_value().unwrap().clone());
    assert_eq!(1, events.lock().unwrap().get("counter_getd2").unwrap().value.number_value().unwrap().clone());
    assert_eq!(String::from("hello_world array"), events.lock().unwrap().get("my_array1").unwrap().value.string_value().unwrap().clone());
}

#[test]
fn setd_static_variable() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile(r#"
    - script My class -1, {
        inc();
        end;
        function inc {
            setd ".counter", .counter + 1;
            vm_dump_var("counter", .counter);
            vm_dump_var("counter_getd", getd(".co"+"unter"));
            vm_dump_var("my_array", getd(".my_array[" + 1 + "]$"));
        }
        OnInit:
            setd ".counter", 0;
            setd(".my_array[" + 1 + "]$", "hello_world array");
            end;
    }
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let i: Arc<Mutex<HashMap<String, usize>>> = Arc::new(Mutex::new(HashMap::new()));
    let vm_hook = VmHook::new( Box::new(move |e| {
        let i1 = *i.lock().unwrap().get(&e.name).unwrap_or(&0_usize);
        i.lock().unwrap().insert(e.name.clone(), i1 + 1);
        events_clone.lock().unwrap().insert(format!("{}{}", e.name, i1 + 1), e);
    }));
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    let (class_reference, instance_reference) = Vm::create_instance(vm.clone(), "Myclass".to_string(), Box::new(&vm_hook), vec![]).unwrap();
    Vm::run_main_function(vm.clone(), class_reference, instance_reference, Box::new(&vm_hook), vec![]).unwrap();
    let (class_reference, instance_reference) = Vm::create_instance(vm.clone(), "Myclass".to_string(), Box::new(&vm_hook), vec![]).unwrap();
    Vm::run_main_function(vm, class_reference, instance_reference, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(1, events.lock().unwrap().get("counter1").unwrap().value.number_value().unwrap().clone());
    assert_eq!(2, events.lock().unwrap().get("counter2").unwrap().value.number_value().unwrap().clone());
    assert_eq!(1, events.lock().unwrap().get("counter_getd1").unwrap().value.number_value().unwrap().clone());
    assert_eq!(2, events.lock().unwrap().get("counter_getd2").unwrap().value.number_value().unwrap().clone());
    assert_eq!(String::from("hello_world array"), events.lock().unwrap().get("my_array1").unwrap().value.string_value().unwrap().clone());
}


#[test]
fn getvariableofnpc_when_npc_exist() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile(r#"
    - script My NPC1 -1, {
        OnInit:
            .value = 1;
            setarray .array$[0], "hello", "world";
            end;
    }

    - script My NPC2 -1, {
        vm_dump_var("npc_1_value", getvariableofnpc(.value, "MyNPC1"));
        // vm_dump_var("npc_1_value_getd", getvariableofnpc(getd(".value"), "MyNPC1");
        vm_dump_var("array1", getvariableofnpc(.array$[0], "MyNPC1"));
        vm_dump_var("array2", getvariableofnpc(.array$[1], "MyNPC1"));
    }
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    let (class_reference, instance_reference) = Vm::create_instance(vm.clone(), "MyNPC2".to_string(), Box::new(&vm_hook), vec![]).unwrap();
    Vm::run_main_function(vm, class_reference, instance_reference, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(1, events.lock().unwrap().get("npc_1_value").unwrap().value.number_value().unwrap().clone());
    // assert_eq!(1, events.lock().unwrap().get("npc_1_value_getd").unwrap().value.number_value().unwrap().clone());
    assert_eq!(String::from("hello"), events.lock().unwrap().get("array1").unwrap().value.string_value().unwrap().clone());
    assert_eq!(String::from("world"), events.lock().unwrap().get("array2").unwrap().value.string_value().unwrap().clone());
}

#[test]
fn getvariableofnpc_of_an_unknown_npc_is_a_runtime_error() {
    // Given
    let classes = compile(r#"
    - script Reader -1, {
        vm_dump_var("value", getvariableofnpc(.value, "Unknown"));
    }
    "#, compiler::DebugFlag::None.value()).unwrap();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    let vm_hook = VmHook::new(Box::new(|_| {}));
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    let (class_reference, instance_reference) = Vm::create_instance(vm.clone(), "Reader".to_string(), Box::new(&vm_hook), vec![]).unwrap();
    // When
    let runtime_error = Vm::run_main_function(vm, class_reference, instance_reference, Box::new(&vm_hook), vec![]).err().unwrap();
    // Then
    assert_eq!("getvariableofnpc can't find NPC Unknown", runtime_error.message);
}

#[test]
fn second_class_with_the_same_name_is_an_error() {
    // Given
    let script = r#"
    - script Guide -1,{
        .@a = 1;
    }
    - script Guide -1,{
        .@b = 2;
    }
    - script Kafra -1,{
        vm_dump_var("c", .@c);
    }
    "#;
    // When
    let result = compile(script, compiler::DebugFlag::None.value());
    // Then
    let mut messages = result.err().unwrap().iter().map(|e| e.message.clone()).collect::<Vec<String>>();
    messages.sort();
    assert_eq!(vec!["Class Guide is already defined in file \"_MainScript\" at line \"l2\"".to_string(), "Variable \".@c\" is undefined.".to_string()], messages);
}

#[test]
fn runtime_error_in_on_init_does_not_stop_the_other_classes() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile(r#"
    - script A -1, {
        OnInit:
            .@x = 1 / 0;
            end;
    }
    - script B -1, {
        OnInit:
            vm_dump_var("b_init", 1);
            end;
    }
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    let vm_hook = VmHook::new(Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    // When
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    // Then
    assert_eq!(1, events.lock().unwrap().get("b_init").unwrap().value.number_value().unwrap().clone());
    assert!(vm.contains_class("A"));
}

#[test]
fn on_init_runs_after_all_classes_are_registered() {
    // Given
    let classes = compile(r#"
    - script A -1, {
        OnInit:
            println("a");
            end;
    }
    - script B -1, {
        OnInit:
            println("b");
            end;
    }
    "#, compiler::DebugFlag::None.value()).unwrap();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    let b_found_at_calls = Arc::new(Mutex::new(Vec::<bool>::new()));
    let b_found_at_calls_clone = b_found_at_calls.clone();
    let vm_hook = VmHook::new_with_custom_handler(
        Box::new(|_e| {}),
        Box::new(move |native_name, thread| {
            if native_name.eq("println") {
                b_found_at_calls_clone.lock().unwrap().push(thread.vm.contains_class("B"));
                return false;
            }
            true
        }),
    );
    // When
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    // Then
    assert_eq!(vec![true, true], *b_found_at_calls.lock().unwrap());
}

#[test]
fn getvariableofnpc_before_the_other_on_init_runs() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let classes = compile(r#"
    - script Reader -1, {
        OnInit:
            vm_dump_var("number", getvariableofnpc(.n, "Writer"));
            vm_dump_var("string", getvariableofnpc(.s$, "Writer"));
            vm_dump_var("element", getvariableofnpc(.a[1], "Writer"));
            end;
    }
    - script Writer -1, {
        OnInit:
            .n = 1;
            .s$ = "written";
            .a[1] = 2;
            end;
    }
    "#, compiler::DebugFlag::None.value()).unwrap();
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    let vm_hook = VmHook::new(Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    // When
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    // Then
    assert_eq!(0, events.lock().unwrap().get("number").unwrap().value.number_value().unwrap());
    assert_eq!(String::new(), events.lock().unwrap().get("string").unwrap().value.string_value().unwrap().clone());
    assert_eq!(0, events.lock().unwrap().get("element").unwrap().value.number_value().unwrap());
}

#[test]
fn first_instances_of_a_class_stored_by_two_threads() {
    // Given
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    let class_references: Vec<u64> = (1..=5000).map(|i| 1_000_000 + i).collect();
    let barrier = Arc::new(std::sync::Barrier::new(2));
    // When
    let threads: Vec<_> = [1u64, 2u64].into_iter().map(|instance_reference| {
        let vm = vm.clone();
        let barrier = barrier.clone();
        let class_references = class_references.clone();
        std::thread::spawn(move || {
            for class_reference in class_references {
                barrier.wait();
                vm.store_instance_on_heap(class_reference, instance_reference, Arc::new(Instance { reference: instance_reference, class_name: "Myclass".to_string(), variables: Default::default() }));
            }
        })
    }).collect();
    for thread in threads {
        thread.join().unwrap();
    }
    // Then
    for class_reference in class_references {
        assert!(vm.get_instance_from_heap(class_reference, 1).is_ok());
        assert!(vm.get_instance_from_heap(class_reference, 2).is_ok());
    }
}
