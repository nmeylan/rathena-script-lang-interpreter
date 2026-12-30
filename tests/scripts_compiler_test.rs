use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use rathena_script_lang_interpreter::lang::vm::{DebugFlag, Vm};
use rathena_script_lang_interpreter::util::scripts_compiler;
use crate::common::{Event, VmHook};

mod common;

fn write_script_file(name: &str, content: &[u8]) -> PathBuf {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    fs::write(&path, content).unwrap();
    path
}

#[test]
fn file_that_is_not_utf8_is_read_as_korean() {
    // Given
    let events = Arc::new(Mutex::new(HashMap::<String, Event>::new()));
    let mut content = b"prontera,150,150,4\tscript\tKorean\t111,{\n    vm_dump_var(\"a\", \"".to_vec();
    content.extend_from_slice(&[0xBE, 0xC8, 0xB3, 0xE7]);
    content.extend_from_slice(b"\");\n}\n");
    let path = write_script_file("not_utf8.txt", &content);
    let (scripts, classes, errors) = scripts_compiler::compile(vec![path.to_str().unwrap().to_string()], "native_functions_list.txt", 0);
    assert!(errors.is_empty(), "{:?}", errors);
    let events_clone = events.clone();
    let vm = crate::common::setup_vm(DebugFlag::None.value());
    // When
    let vm_hook = VmHook::new( Box::new(move |e| { events_clone.lock().unwrap().insert(e.name.clone(), e); }));
    Vm::bootstrap(vm.clone(), classes, Box::new(&vm_hook));
    let (class_reference, instance_reference) = Vm::create_instance(vm.clone(), scripts[0].class_name.clone(), Box::new(&vm_hook), vec![]).unwrap();
    Vm::run_main_function(vm, class_reference, instance_reference, Box::new(&vm_hook), vec![]).unwrap();
    // Then
    assert_eq!(String::from("안녕"), events.lock().unwrap().get("a").unwrap().value.string_value().unwrap().clone());
}

#[test]
fn global_function_in_error_does_not_reject_the_others() {
    // Given
    let path = write_script_file("global_function_in_error.txt", br#"function	script	F_Good	{
    return 1;
}
function	script	F_Bad	{
    return .@undefined;
}
"#);
    // When
    let (_, classes, errors) = scripts_compiler::compile(vec![path.to_str().unwrap().to_string()], "native_functions_list.txt", 0);
    // Then
    assert_eq!(vec!["F_Bad"], errors.keys().collect::<Vec<&String>>());
    let global_class = classes.iter().find(|class| class.name == "_Global").unwrap();
    assert_eq!(vec!["F_Good".to_string()], global_class.functions().iter().map(|function| function.name.clone()).collect::<Vec<String>>());
}
