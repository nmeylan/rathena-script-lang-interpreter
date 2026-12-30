use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use rathena_script_lang_interpreter::lang::error::CompilationErrorType;
use rathena_script_lang_interpreter::lang::vm::{DebugFlag, Vm};
use rathena_script_lang_interpreter::util::scripts_compiler;
use rathena_script_lang_interpreter::util::scripts_compiler::ScriptState;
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

#[test]
fn npc_is_identified_by_its_unique_name() {
    // Given
    let path = write_script_file("unique_name.txt", br#"prontera,150,150,4	script	Eden's Chief::chief	4_M_01,{
    mes "}"; // }
    /* } */
    close;
}
prontera,151,150,4	script	MVP Summoner	-1, {
    close;
}
cmd_fild01-1,10,20,2	duplicate(chief)	Chief copy	8W_SOLDIER
prontera,150,160,0	warp	prtwarp	1,1,prt_fild01,10,10
"#);
    // When
    let (scripts, classes, errors) = scripts_compiler::compile(vec![path.to_str().unwrap().to_string()], "native_functions_list.txt", 0);
    // Then
    assert!(errors.is_empty(), "{:?}", errors);
    assert_eq!(vec!["_Global", "chief", "MVP Summoner", "ErrorScript"], classes.iter().map(|class| class.name.as_str()).collect::<Vec<&str>>());
    let fields = scripts.iter().map(|script| (script.name.as_str(), script.class_name.as_str(), script.map.as_str(), script.x_pos, script.y_pos, script.dir, script.sprite.as_str()))
        .collect::<Vec<(&str, &str, &str, usize, usize, usize, &str)>>();
    assert_eq!(vec![("Eden's Chief::chief", "chief", "prontera", 150, 150, 4, "4_M_01"),
                    ("MVP Summoner", "MVP Summoner", "prontera", 151, 150, 4, "-1"),
                    ("Chief copy", "chief", "cmd_fild01-1", 10, 20, 2, "8W_SOLDIER")], fields);
}

#[test]
fn syntax_error_rejects_only_its_npc() {
    // Given
    let path = write_script_file("syntax_error_in_npc.txt", br#"prontera,1,1,4	script	First	111,{
    close;
}
prontera,2,2,4	script	Broken	111,{ mes 1 1;
    mes "a";
prontera,3,3,4	script	Last	111,{
    close;
}
"#);
    // When
    let (scripts, classes, errors) = scripts_compiler::compile(vec![path.to_str().unwrap().to_string()], "native_functions_list.txt", 0);
    // Then
    assert_eq!(vec!["Broken"], errors.keys().collect::<Vec<&String>>());
    let broken_errors = errors.get("Broken").unwrap();
    assert!(broken_errors.iter().all(|error| matches!(error.error_type, CompilationErrorType::Syntax)), "{:?}", broken_errors);
    // On the header line, and at the end of the body
    assert_eq!(vec![(4, 41), (6, 0)], broken_errors.iter().map(|error| (error.details.start_line, error.details.start_column)).collect::<Vec<(usize, usize)>>(), "{:?}", broken_errors);
    assert_eq!(vec!["_Global", "First", "Last", "ErrorScript"], classes.iter().map(|class| class.name.as_str()).collect::<Vec<&str>>());
    assert_eq!(vec!["First", "ErrorScript", "Last"], scripts.iter().map(|script| script.class_name.as_str()).collect::<Vec<&str>>());
}

#[test]
fn unknown_line_is_an_error_of_the_file() {
    // Given
    let path = write_script_file("unknown_line.txt", br#"prontera,1,1,4 script Spaces 111,{
    close;
}
prontera,2,2,4	script	Good	111,{
    close;
}
-	shop	BadDiscount	83,abc,501:10
prontera,3,3,4	shop	BadItem	83,abc:1,501:10
prontera,4,4,4	shop	NoItem	83,yes
prontera,5,5,4	shop	SpaceInDiscount	83, yes,501:10
prontera,6,6,4	shop	GoodShop	83,yes,501:10
"#);
    let file_name = path.to_str().unwrap().to_string();
    // When
    let (scripts, classes, errors) = scripts_compiler::compile(vec![file_name.clone()], "native_functions_list.txt", 0);
    // Then
    assert_eq!(vec![&file_name], errors.keys().collect::<Vec<&String>>());
    let file_errors = errors.get(&file_name).unwrap();
    assert!(file_errors.iter().all(|error| matches!(error.error_type, CompilationErrorType::Syntax)), "{:?}", file_errors);
    assert_eq!(vec![1, 7, 8, 9, 10], file_errors.iter().map(|error| error.details.start_line).collect::<Vec<usize>>());
    assert!(classes.iter().any(|class| class.name == "Good"));
    assert_eq!(vec!["Good", "GoodShop"], scripts.iter().map(|script| script.name.as_str()).collect::<Vec<&str>>());
}

#[test]
fn shop_gives_its_items_as_arguments() {
    // Given
    let path = write_script_file("shop.txt", b"prontera,1,1,4\tshop\tTool Dealer\t83,501:-1,502:50\t//Temp shop\n");
    // When
    let scripts = scripts_compiler::visit(&[path.to_str().unwrap().to_string()]);
    // Then
    assert_eq!(1, scripts.len());
    assert_eq!("ShopTemplate", scripts[0].class_name);
    assert_eq!(vec![-1, 501, -1, 502, 50], scripts[0].constructor_args.iter().map(|arg| arg.number_value().unwrap()).collect::<Vec<i32>>());
}

#[test]
fn second_npc_with_the_same_name_is_renamed() {
    // Given
    let first_path = write_script_file("same_name_1.txt", br#"prontera,1,1,4	script	Guide	111,{ close; }
-	script	Guide	-1,{ end; }
geffen,4,5,4	script	Guide	111,{ mes .@undefined$; close; }
geffen,7,8,4	script		111,{ close; }
"#);
    let second_path = write_script_file("same_name_2.txt", br#"morocc,1,1,4	script	Guide	111,{ close; }
morocc,2,2,4	duplicate(Guide)	Guide copy	111
"#);
    // When
    let (scripts, classes, errors) = scripts_compiler::compile(vec![first_path.to_str().unwrap().to_string(), second_path.to_str().unwrap().to_string()], "native_functions_list.txt", 0);
    // Then
    assert_eq!(vec!["1_geffen_4_5"], errors.keys().collect::<Vec<&String>>());
    assert_eq!(vec!["_Global", "Guide", "1_-1_0_0", "0_geffen_7_8", "1_morocc_1_1", "ErrorScript"], classes.iter().map(|class| class.name.as_str()).collect::<Vec<&str>>());
    assert_eq!(vec!["Guide", "ErrorScript", "0_geffen_7_8", "1_morocc_1_1", "Guide"], scripts.iter().map(|script| script.class_name.as_str()).collect::<Vec<&str>>());
    for script in scripts.iter() {
        assert_eq!(classes.iter().find(|class| class.name == script.class_name).unwrap().reference, script.class_reference);
    }
}

#[test]
fn script_has_the_state_of_its_header() {
    // Given
    let path = write_script_file("script_state.txt", br#"prontera,1,1,4	duplicate(Cloaked)	Cloaked copy	111
prontera,2,2,4	script(CLOAKED)	Cloaked	111,{ close; }
prontera,3,3,4	script(hidden)	Hidden	111,{ close; }
prontera,4,4,4	script(DISABLED)	Disabled	111,{ close; }
prontera,5,5,4	script(UNKNOWN)	Unknown	111,{ close; }
prontera,6,6,4	script	Enabled	111,{ close; }
"#);
    // When
    let (scripts, _, errors) = scripts_compiler::compile(vec![path.to_str().unwrap().to_string()], "native_functions_list.txt", 0);
    // Then
    assert!(errors.is_empty(), "{:?}", errors);
    assert_eq!(vec![ScriptState::Cloaked, ScriptState::Cloaked, ScriptState::Hidden, ScriptState::Disabled, ScriptState::Enabled, ScriptState::Enabled],
               scripts.iter().map(|script| script.state).collect::<Vec<ScriptState>>());
}
