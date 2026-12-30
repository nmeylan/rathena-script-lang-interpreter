use std::collections::HashMap;
use std::default::Default;
use std::path::Path;

use crate::lang::value::Value;
use crate::lang::chunk::ClassFile;
use crate::lang::compiler::Compiler;
use crate::lang::error::CompilationError;
use crate::util::file::read_script_file;
use crate::util::script_file::{declarations, DeclarationKind, Location, UniqueNames};

/// State of an npc when the server starts, e.g: script(CLOAKED)
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ScriptState {
    Enabled,
    Cloaked,
    Hidden,
    Disabled,
}

pub struct Script {
    pub name: String,
    pub x_pos: usize,
    pub y_pos: usize,
    pub dir: usize,
    pub map: String,
    pub sprite: String,
    pub x_size: usize,
    pub y_size: usize,
    pub class_name: String,
    pub constructor_args: Vec<Value>,
    pub class_reference: u64,
    pub state: ScriptState,
}

pub fn compile(paths: Vec<String>, native_function_list_file_path: &str, debug_flag: u64) -> (Vec<Script>, Vec<ClassFile>, HashMap<String, Vec<CompilationError>>) {
    let mut compiler = Compiler::new(Default::default(), Default::default(), native_function_list_file_path, debug_flag);
    let mut scripts = visit(&paths);
    for path in paths.iter() {
        compiler.compile_file_and_keep_state(Path::new(path));
    }
    compiler.file_name = String::from("server_internal");
    compiler.compile_content_and_keep_state(r#"-	script	ErrorScript	-1,{ mes "^FF0000 This NPC has a compilation error.", "Check server logs for error details.^000000"; close;}"#.to_string());
    let (mut class_files, errors) = compiler.end_compilation();
    let classes_in_error = errors.iter().map(|(k, _)| k.clone()).collect::<Vec<String>>();
    classes_in_error.iter().for_each(|k| println!("in error -> {}", k));
    class_files = class_files.drain(..).filter(|class| !classes_in_error.contains(&class.name)).collect::<Vec<ClassFile>>();
    class_files[0].functions.borrow_mut().retain(|function| !classes_in_error.contains(&function.name)); // global functions
    class_files.iter_mut().for_each(|class_file| class_file.set_reference());
    let mut class_references = HashMap::<String, u64>::new();
    class_files.iter().for_each(|class| { class_references.insert(class.name.clone(), class.reference); });
    scripts.iter_mut().for_each(|script| {
        if class_references.get(&script.class_name).is_some() {
            script.class_reference = *class_references.get(&script.class_name).unwrap();
        } else {
            script.class_name = String::from("ErrorScript");
            script.class_reference = *class_references.get(&String::from("ErrorScript")).unwrap();
        }
    });
    (scripts, class_files, errors)
}

/// Gives a Script for each script, duplicate and shop on a map. The files are given all at once: a duplicate has the state of its source, which can be in another file.
pub fn visit(paths: &[String]) -> Vec<Script> {
    let mut unique_names = UniqueNames::default();
    let mut states = HashMap::<String, ScriptState>::new(); // class name -> state
    let mut scripts = Vec::<Script>::new();
    for path in paths.iter() {
        let file_content = read_script_file(Path::new(path));
        for declaration in declarations(&file_content) {
            let (location, name, sprite, class_name, constructor_args) = match declaration.kind {
                DeclarationKind::Script { location, state, name, sprite, .. } => {
                    let class_name = unique_names.add(name, location.as_ref());
                    let state = script_state(state).unwrap_or_else(|| {
                        println!("Invalid npc state \"{}\" in file \"{}\" at line \"l{}\", defaulting to visible", state, path, declaration.line);
                        ScriptState::Enabled
                    });
                    states.insert(class_name.clone(), state);
                    (location, name, sprite, class_name, vec![])
                }
                DeclarationKind::Duplicate { location, source, name, sprite } => (location, name, sprite, source.to_string(), vec![]),
                DeclarationKind::Shop { location, name, sprite, items } => (location, name, sprite, String::from("ShopTemplate"), shop_arguments(items)),
                _ => continue,
            };
            let Some(Location { map, x, y, dir }) = location else {
                continue;
            };
            scripts.push(Script {
                name: name.to_string(),
                x_pos: x,
                y_pos: y,
                dir,
                map: map.to_string(),
                sprite: sprite.to_string(),
                x_size: 0,
                y_size: 0,
                class_name,
                constructor_args,
                class_reference: 0,
                state: ScriptState::Enabled,
            });
        }
    }
    scripts.iter_mut().for_each(|script| script.state = states.get(&script.class_name).copied().unwrap_or(ScriptState::Enabled));
    scripts
}

/// None for an unknown state. `state` is the text after "script", e.g. "(CLOAKED)"
fn script_state(state: &str) -> Option<ScriptState> {
    if state.is_empty() {
        return Some(ScriptState::Enabled);
    }
    let state_name = state.strip_prefix('(')?.strip_suffix(')')?;
    if state_name.eq_ignore_ascii_case("CLOAKED") {
        Some(ScriptState::Cloaked)
    } else if state_name.eq_ignore_ascii_case("HIDDEN") {
        Some(ScriptState::Hidden)
    } else if state_name.eq_ignore_ascii_case("DISABLED") {
        Some(ScriptState::Disabled)
    } else {
        None
    }
}

/// Discount (-1 when absent), then each item and its price. `items` is e.g. "yes,501:-1,502:50"
fn shop_arguments(items: &str) -> Vec<Value> {
    let mut entries = items.split(',').peekable();
    let discount = match entries.next_if(|entry| !entry.contains(':')) {
        Some(discount) if discount.trim().eq_ignore_ascii_case("yes") => 1,
        Some(discount) if discount.trim().eq_ignore_ascii_case("no") => 0,
        Some(discount) => discount.trim().parse::<i32>().unwrap_or(-1),
        None => -1,
    };
    let mut arguments = vec![Value::new_number(discount)];
    for entry in entries {
        // A comment can follow the last price
        let Some((item, price)) = entry.split_once(':') else { break; };
        let price_end = price.char_indices().find(|(index, c)| !(c.is_ascii_digit() || (*index == 0 && *c == '-'))).map_or(price.len(), |(index, _)| index);
        let (Ok(item), Ok(price)) = (item.trim().parse::<i32>(), price[..price_end].parse::<i32>()) else { break; };
        arguments.push(Value::new_number(item));
        arguments.push(Value::new_number(price));
    }
    arguments
}
