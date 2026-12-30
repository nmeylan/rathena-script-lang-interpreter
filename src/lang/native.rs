use std::borrow::Borrow;
use std::mem;
use std::sync::Arc;

use crate::lang::array::Array;
use crate::lang::call_frame::CallFrame;
use crate::lang::class::{Class, Instance};
use crate::lang::error::RuntimeError;
use crate::lang::stack::StackEntry;
use crate::lang::stack::StackEntry::ConstantPoolReference;
use crate::lang::thread::Thread;
use crate::lang::value::{Constant, Native, Scope, Value, Variable};
use crate::lang::vm::{Hashcode, NativeMethodHandler, Vm};

pub(crate) fn handle_native_method(thread: &Thread, native: &Native, class: &Class, instance: &mut Option<Arc<Instance>>, call_frame: &mut CallFrame, arguments: Vec<Value>, arguments_ref: Vec<Option<u64>>, native_method_handler: &&dyn NativeMethodHandler) -> Result<(), RuntimeError> {
    match native.name.as_str() {
        "getargcount" => {
            thread.push_constant_on_stack(Value::new_number(call_frame.arguments_count as i32))
        }
        "getarg" => {
            getarg(thread, call_frame, &arguments)?
        }
        "getarraysize" => {
            getarraysize(thread, &arguments)?
        }
        "implode" => {
            implode(thread, &arguments)?
        }
        "cleararray" => {
            cleararray(thread, call_frame, native_method_handler, &arguments, &class)?
        }
        "setarray" => {
            setarray(thread, call_frame, native_method_handler, &arguments, &arguments_ref, &class)?
        }
        "getelementofarray" => {
            getelementofarray(thread, &arguments)?
        }
        "deletearray" => {
            deletearray(thread, call_frame, native_method_handler, &arguments, &class)?
        }
        "inarray" => {
            inarray(thread, &arguments, arguments_ref)?
        }
        "countinarray" => {
            countinarray(thread, &arguments, &arguments_ref)?
        }
        "copyarray" => {
            copyarray(thread, class, instance, call_frame, native_method_handler, arguments)?
        }
        "setd" => {
            setd(thread, class, instance, call_frame, &arguments, arguments_ref, native_method_handler)?
        }
        "getd" => {
            getd(thread, class, instance, call_frame, arguments, native_method_handler)?
        }
        "getvariableofnpc" => {
            getvariableofnpc(thread, instance, call_frame, arguments)?
        },
        // stdlib
        "pow" => {
            let value = arguments[0].number_value().map_err(|err|
                thread.new_runtime_from_temporary(err, "Pow first argument should be a number"))?;
            let exponent = arguments[1].number_value().map_err(|err|
                thread.new_runtime_from_temporary(err, "Pow second argument should be a number"))?;
            let res = value.pow(exponent as u32);
            thread.push_constant_on_stack(Value::new_number(res));
        }
        "rand" if arguments.len() == 1 => {
            // rand(range) gives a number from 0 to range - 1. As in rAthena, a range below 2 is an error that ends the script
            let range = number_argument(thread, native, &arguments, 0)?;
            if range < 2 {
                return Err(thread.new_runtime_error(format!("rand range should be at least 2, but was {}", range)));
            }
            thread.push_constant_on_stack(Value::new_number(fastrand::i32(0..range)));
        }
        "rand" => {
            let min = arguments[0].number_value().map_err(|err|
                thread.new_runtime_from_temporary(err, "rand first argument should be a number"))?;
            let max = arguments[1].number_value().map_err(|err|
                thread.new_runtime_from_temporary(err, "rand first argument should be a number"))?;
            // As in rAthena, both bounds are included and can be swapped, and equal bounds are an error that ends the script
            if min == max {
                return Err(thread.new_runtime_error(format!("rand minimum and maximum should be different, but both were {}", min)));
            }
            thread.push_constant_on_stack(Value::new_number(fastrand::i32(min.min(max)..=min.max(max))));
        }
        "min" => {
            let arg1 = arguments[0].number_value().map_err(|err|
                thread.new_runtime_from_temporary(err, "rand first argument should be a number"))?;
            let arg2 = arguments[1].number_value().map_err(|err|
                thread.new_runtime_from_temporary(err, "rand first argument should be a number"))?;
            thread.push_constant_on_stack(Value::new_number(arg1.min(arg2)));
        }
        "max" => {
            let arg1 = arguments[0].number_value().map_err(|err|
                thread.new_runtime_from_temporary(err, "rand first argument should be a number"))?;
            let arg2 = arguments[1].number_value().map_err(|err|
                thread.new_runtime_from_temporary(err, "rand first argument should be a number"))?;
            thread.push_constant_on_stack(Value::new_number(arg1.max(arg2)));
        }
        "getstrlen" => {
            let string = string_argument(thread, native, &arguments, 0)?;
            thread.push_constant_on_stack(Value::new_number(string.chars().count() as i32));
        }
        "charat" => {
            let string = string_argument(thread, native, &arguments, 0)?;
            let index = number_argument(thread, native, &arguments, 1)?;
            // A negative index becomes larger than any string length
            let char = string.chars().nth(index as usize);
            thread.push_constant_on_stack(Value::new_string(char.map_or(String::new(), |char| char.to_string())));
        }
        "charisalpha" => {
            let string = string_argument(thread, native, &arguments, 0)?;
            let index = number_argument(thread, native, &arguments, 1)?;
            // A negative index becomes larger than any string length
            let res = string.chars().nth(index as usize).is_some_and(|char| char.is_ascii_alphabetic());
            thread.push_constant_on_stack(Value::new_number(res as i32));
        }
        "strtoupper" => {
            let string = string_argument(thread, native, &arguments, 0)?;
            thread.push_constant_on_stack(Value::new_string(string.to_ascii_uppercase()));
        }
        "strtolower" => {
            let string = string_argument(thread, native, &arguments, 0)?;
            thread.push_constant_on_stack(Value::new_string(string.to_ascii_lowercase()));
        }
        "substr" => {
            let string = string_argument(thread, native, &arguments, 0)?;
            let start = number_argument(thread, native, &arguments, 1)?;
            let end = number_argument(thread, native, &arguments, 2)?;
            let res = if start >= 0 && start <= end && (end as usize) < string.chars().count() {
                string.chars().skip(start as usize).take((end - start) as usize + 1).collect()
            } else {
                String::new()
            };
            thread.push_constant_on_stack(Value::new_string(res));
        }
        "insertchar" => {
            let string = string_argument(thread, native, &arguments, 0)?;
            let char = string_argument(thread, native, &arguments, 1)?.chars().next();
            // A negative index becomes larger than any string length, so the char goes at the end
            let index = number_argument(thread, native, &arguments, 2)? as usize;
            let res = string.chars().take(index).chain(char).chain(string.chars().skip(index)).collect();
            thread.push_constant_on_stack(Value::new_string(res));
        }
        "delchar" => {
            let string = string_argument(thread, native, &arguments, 0)?;
            // A negative index becomes larger than any string length, so no char is deleted
            let index = number_argument(thread, native, &arguments, 1)? as usize;
            let res = string.chars().enumerate().filter(|(i, _)| *i != index).map(|(_, char)| char).collect();
            thread.push_constant_on_stack(Value::new_string(res));
        }
        "compare" => {
            let string = string_argument(thread, native, &arguments, 0)?.to_ascii_lowercase();
            let search = string_argument(thread, native, &arguments, 1)?.to_ascii_lowercase();
            thread.push_constant_on_stack(Value::new_number(string.contains(&search) as i32));
        }
        "atoi" => {
            let string = string_argument(thread, native, &arguments, 0)?;
            let value = parse_integer(&string, 10).map_or(0, |(value, _)| value);
            // Like the (int) cast of C: "4294967297" gives 1
            thread.push_constant_on_stack(Value::new_number(value as i32));
        }
        "strtol" => {
            let string = string_argument(thread, native, &arguments, 0)?;
            let base = number_argument(thread, native, &arguments, 1)?;
            let value = parse_integer(&string, base).map_or(0, |(value, _)| value);
            thread.push_constant_on_stack(Value::new_number(value.clamp(i32::MIN as i64, i32::MAX as i64) as i32));
        }
        "strpos" => {
            strpos(thread, native, &arguments)?
        }
        "replacestr" => {
            replacestr(thread, native, &arguments)?
        }
        "countstr" => {
            let string = string_argument(thread, native, &arguments, 0)?;
            let matches = find_matches(thread, native, &arguments, &string, 2)?;
            thread.push_constant_on_stack(Value::new_number(matches.len() as i32));
        }
        "explode" => {
            explode(thread, native, class, instance, call_frame, native_method_handler, &arguments)?
        }
        "sscanf" => {
            sscanf(thread, native, class, instance, call_frame, native_method_handler, &arguments)?
        }
        _ => {
            return Err(RuntimeError::new_string(thread.current_source_line.clone(), thread.stack_traces.clone(), format!("Native function {} is not handled yet!", native.name)));
        }
    }
    Ok(())
}

const ARGUMENT_POSITIONS: [&str; 5] = ["first", "second", "third", "fourth", "fifth"];

fn string_argument(thread: &Thread, native: &Native, arguments: &[Value], index: usize) -> Result<String, RuntimeError> {
    let argument = &arguments[index];
    // A number is converted to text, as in rAthena
    if let Ok(number) = argument.number_value() {
        return Ok(number.to_string());
    }
    argument.string_value().cloned().map_err(|err|
        thread.new_runtime_from_temporary(err, format!("{} {} argument should be a string", native.name, ARGUMENT_POSITIONS[index]).as_str()))
}

fn number_argument(thread: &Thread, native: &Native, arguments: &[Value], index: usize) -> Result<i32, RuntimeError> {
    arguments[index].number_value().map_err(|err|
        thread.new_runtime_from_temporary(err, format!("{} {} argument should be a number", native.name, ARGUMENT_POSITIONS[index]).as_str()))
}

// Same rules as C strtol. Returns the value, limited to i64, and the number of bytes read. None when there is no number or when base is invalid
fn parse_integer(string: &str, base: i32) -> Option<(i64, usize)> {
    let bytes = string.as_bytes();
    let mut index = bytes.iter().take_while(|byte| matches!(byte, b' ' | b'\t'..=b'\r')).count();
    let is_negative = bytes.get(index) == Some(&b'-');
    if matches!(bytes.get(index), Some(b'+' | b'-')) {
        index += 1;
    }
    let has_hexadecimal_prefix = matches!(bytes.get(index..index + 3), Some([b'0', b'x' | b'X', digit]) if digit.is_ascii_hexdigit());
    let base = match base {
        0 | 16 if has_hexadecimal_prefix => {
            index += 2;
            16
        }
        0 if bytes.get(index) == Some(&b'0') => 8,
        0 => 10,
        2..=36 => base as u32,
        _ => return None
    };
    let digits_start = index;
    let mut value: i64 = 0;
    while let Some(digit) = bytes.get(index).and_then(|byte| (*byte as char).to_digit(base)) {
        value = value.saturating_mul(base as i64);
        value = if is_negative { value.saturating_sub(digit as i64) } else { value.saturating_add(digit as i64) };
        index += 1;
    }
    if index == digits_start {
        return None;
    }
    Some((value, index))
}

fn strpos(thread: &Thread, native: &Native, arguments: &[Value]) -> Result<(), RuntimeError> {
    let string = string_argument(thread, native, arguments, 0)?;
    let search = string_argument(thread, native, arguments, 1)?;
    let offset = if arguments.len() > 2 { number_argument(thread, native, arguments, 2)? } else { 0 };
    // Positions count characters. A negative offset becomes larger than any string length
    let position = string.char_indices().nth(offset as usize)
        .filter(|_| !search.is_empty())
        .and_then(|(start, _)| string[start..].find(&search).map(|index| string[..start + index].chars().count() as i32));
    thread.push_constant_on_stack(Value::new_number(position.unwrap_or(-1)));
    Ok(())
}

fn replacestr(thread: &Thread, native: &Native, arguments: &[Value]) -> Result<(), RuntimeError> {
    let string = string_argument(thread, native, arguments, 0)?;
    let search_len = string_argument(thread, native, arguments, 1)?.len();
    let replacement = string_argument(thread, native, arguments, 2)?;
    let count = if arguments.len() > 4 { number_argument(thread, native, arguments, 4)? } else { -1 };
    if count == 0 {
        return Err(thread.new_runtime_error(format!("{} fifth argument should not be 0", native.name)));
    }
    let matches = find_matches(thread, native, arguments, &string, 3)?;
    let mut res = String::new();
    let mut index = 0;
    // A negative count becomes larger than any number of matches
    for match_index in matches.into_iter().take(count as usize) {
        res.push_str(&string[index..match_index]);
        res.push_str(&replacement);
        index = match_index + search_len;
    }
    res.push_str(&string[index..]);
    thread.push_constant_on_stack(Value::new_string(res));
    Ok(())
}

// Byte index of each match of the second argument in string. The optional argument at use_case_index is 0 to ignore the letter case
fn find_matches(thread: &Thread, native: &Native, arguments: &[Value], string: &str, use_case_index: usize) -> Result<Vec<usize>, RuntimeError> {
    let search = string_argument(thread, native, arguments, 1)?;
    if search.is_empty() {
        return Err(thread.new_runtime_error(format!("{} second argument should not be empty", native.name)));
    }
    let ignore_case = arguments.len() > use_case_index && number_argument(thread, native, arguments, use_case_index)? == 0;
    let (string, search) = if ignore_case {
        // to_ascii_lowercase keeps the byte length, so the indexes are valid in the original string
        (string.to_ascii_lowercase(), search.to_ascii_lowercase())
    } else {
        (string.to_string(), search)
    };
    Ok(string.match_indices(&search).map(|(index, _)| index).collect())
}

fn explode(thread: &Thread, native: &Native, class: &Class, instance: &mut Option<Arc<Instance>>, call_frame: &mut CallFrame, native_method_handler: &&dyn NativeMethodHandler, arguments: &[Value]) -> Result<(), RuntimeError> {
    // The compiler replaced the first argument by the variable name
    let variable = Variable::from_string(&format!("{}[0]", arguments[0].string_value().unwrap()));
    if !variable.value_ref.is_string_array() {
        return Err(thread.new_runtime_error(format!("{} first argument should be a string array name", native.name)));
    }
    let string = string_argument(thread, native, arguments, 1)?;
    let delimiter = string_argument(thread, native, arguments, 2)?;
    let parts: Vec<&str> = match delimiter.chars().next() {
        Some(delimiter) => string.split(delimiter).collect(),
        None => vec![string.as_str()],
    };
    let owner_reference = match variable.scope {
        Scope::Instance => instance.as_ref().ok_or_else(|| thread.new_runtime_error("Can't store instance variable in a static(non-instance) context".to_string()))?.hash_code(),
        Scope::Npc => class.hash_code(),
        Scope::Local => call_frame.hash_code(),
        _ => thread.global_owner_reference(&variable),
    };
    let variable_reference = Vm::calculate_hash(&variable);
    thread.variable_assign_reference(class, instance, call_frame, native_method_handler, variable, owner_reference)?;
    // variable_assign_reference pushed the array reference, explode returns nothing
    thread.stack.pop().map_err(|err| thread.new_runtime_from_temporary(err.clone(), err.message.as_str()))?;
    let array = thread.vm.array_from_heap_reference(owner_reference, variable_reference).unwrap();
    for (index, part) in parts.iter().enumerate() {
        let part_reference = thread.vm.add_in_constant_pool(Value::new_string(part.to_string()));
        array.assign::<Box<dyn Fn(Array)>>(index, Some(part_reference), None);
    }
    let maybe_callback = thread.array_update_callback(call_frame, native_method_handler, array.clone(), &class);
    if let Some(callback) = maybe_callback {
        callback(array.as_ref().clone());
    }
    Ok(())
}

fn sscanf(thread: &Thread, native: &Native, class: &Class, instance: &mut Option<Arc<Instance>>, call_frame: &mut CallFrame, native_method_handler: &&dyn NativeMethodHandler, arguments: &[Value]) -> Result<(), RuntimeError> {
    let string = string_argument(thread, native, arguments, 0)?;
    let format = string_argument(thread, native, arguments, 1)?;
    // The compiler replaced the next arguments by the variable names
    let outputs = &arguments[2..];
    let (values, result) = scan(&string, &format, outputs.len()).map_err(|message| thread.new_runtime_error(message))?;
    let mut values = values.into_iter();
    for output in outputs {
        let variable = Variable::from_string(output.string_value().unwrap());
        let value = if let Some(value) = values.next() {
            value
        } else if variable.scope != Scope::Local || call_frame.get_local(Vm::calculate_hash(&variable)).is_some_and(|local| local.value_ref.is_set()) {
            continue;
        } else if variable.value_ref.is_string() {
            Value::new_string(String::new())
        } else {
            Value::new_number(0)
        };
        thread.push_constant_on_stack(value);
        let owner_reference = call_frame.hash_code(); // only used for arrays
        thread.variable_assign_reference(class, instance, call_frame, native_method_handler, variable, owner_reference)?;
    }
    thread.push_constant_on_stack(Value::new_number(result));
    Ok(())
}

// Returns the values converted before the first failure, and the result of sscanf: the number of values, or -1 when a conversion failed
fn scan(mut input: &str, format: &str, max_values: usize) -> Result<(Vec<Value>, i32), String> {
    let mut values = vec![];
    if input.is_empty() && !format.is_empty() {
        return Ok((values, -1));
    }
    let mut is_matching = true;
    let mut format_chars = format.chars();
    while let Some(format_char) = format_chars.next() {
        if format_char.is_ascii_whitespace() {
            input = input.trim_ascii_start();
            continue;
        }
        let conversion = if format_char == '%' {
            input = input.trim_ascii_start();
            format_chars.next()
        } else {
            Some('%')
        };
        let converted = match conversion {
            Some('%') => { // text of the format, or %%
                match input.strip_prefix(format_char) {
                    Some(rest) => input = rest,
                    None => is_matching = false, // makes the next conversion fail. After the last conversion it is ignored, like in C
                }
                continue;
            }
            Some('d') => parse_integer(input, 10).map(|(value, length)| (Value::new_number(value as i32), length)),
            Some('s') => {
                let length = input.find(|c: char| c.is_ascii_whitespace()).unwrap_or(input.len());
                (length > 0).then(|| (Value::new_string(input[..length].to_string()), length))
            }
            _ => return Err(format!("sscanf only supports %d, %s and %% in format \"{}\"", format)),
        };
        match converted {
            Some((value, length)) if is_matching && values.len() < max_values => {
                values.push(value);
                input = &input[length..];
            }
            _ => return Ok((values, -1)),
        }
    }
    let result = values.len() as i32;
    Ok((values, result))
}

fn getvariableofnpc(thread: &Thread, instance: &Option<Arc<Instance>>, call_frame: &mut CallFrame, arguments: Vec<Value>) -> Result<(), RuntimeError> {
    let variable_identifier = arguments[0].string_value().map_err(|err| thread.new_runtime_from_temporary(err, "getvariableofnpc first argument should be a variable"))?;
    let variable_from_string = Variable::from_string(variable_identifier);
    let variable_reference = Vm::calculate_hash(&variable_from_string);
    let class_name = arguments[1].string_value().map_err(|err| thread.new_runtime_from_temporary(err, "getvariableofnpc second argument should be NPC name"))?;
    if !thread.vm.contains_class(class_name) {
        return Err(thread.new_runtime_error(format!("getvariableofnpc can't find NPC {}", class_name)));
    }
    let class = thread.vm.get_class(class_name);
    let variable = class.get_variable(variable_reference);
    // A variable that no line of the NPC assigns gives "" or 0. Another scope than "." keeps its error
    if variable.is_none() && variable_from_string.scope != Scope::Npc {
        return Err(RuntimeError::new(thread.current_source_line.clone(), thread.stack_traces.clone(),
                                     format!("Variable {} is not declared in NPC {}", variable_identifier, class_name).as_str()));
    }
    if variable_from_string.value_ref.borrow().is_array() {
        if variable.is_none() {
            array_index_from_string(thread, variable_identifier)?;
            thread.push_constant_on_stack(variable_from_string.value_ref.value_type.default_constant().value());
        } else {
            load_array_index_value(thread, class.as_ref(), instance, call_frame, variable_identifier, &variable_from_string, variable_reference)?;
        }
    } else {
        thread.stack.push(ConstantPoolReference(thread.constant_ref_from_value_ref(&variable.unwrap_or(variable_from_string).value_ref)));
    }
    Ok(())
}

fn getd(thread: &Thread, class: &Class, instance: &Option<Arc<Instance>>, call_frame: &mut CallFrame, arguments: Vec<Value>, native_method_handler: &&dyn NativeMethodHandler) -> Result<(), RuntimeError> {
    let variable_identifier = arguments[0].string_value().map_err(|err| thread.new_runtime_from_temporary(err, "getd first argument should be an expression producing a variable name"))?;
    let variable_from_string = Variable::from_string(variable_identifier);
    let variable_reference = Vm::calculate_hash(&variable_from_string);
    let is_declared = match variable_from_string.scope {
        Scope::Instance => instance.as_ref().unwrap().variables.read().unwrap().contains_key(&variable_reference),
        Scope::Npc => class.get_variable(variable_reference).is_some(),
        Scope::Local => call_frame.get_local(variable_reference).is_some(),
        _ => true // the host gives the value
    };
    if !is_declared { // the compiler can't check this name: it reads as "" or 0
        if variable_from_string.value_ref.is_array() {
            array_index_from_string(thread, variable_identifier)?;
        }
        thread.push_constant_on_stack(variable_from_string.value_ref.value_type.default_constant().value());
        return Ok(());
    }
    if mem::discriminant(&variable_from_string.scope) == mem::discriminant(&Scope::Instance) {
        let instance = instance.as_ref().unwrap();
        thread.stack.push(StackEntry::VariableReference((variable_from_string.scope.clone(), instance.hash_code(), variable_reference)));
    } else if mem::discriminant(&variable_from_string.scope) == mem::discriminant(&Scope::Npc) {
        thread.stack.push(StackEntry::VariableReference((variable_from_string.scope.clone(), class.hash_code(), variable_reference)));
    } else if mem::discriminant(&variable_from_string.scope) == mem::discriminant(&Scope::Local) {
        thread.stack.push(StackEntry::VariableReference((variable_from_string.scope.clone(), call_frame.hash_code(), variable_reference)));
    } else {
        thread.load_global(class, &mut None, call_frame, native_method_handler, &variable_from_string)?
    };
    if variable_from_string.value_ref.borrow().is_array() {
        // pop HeapReference, we don't need it on stack as we already have all reference to be able to load array.
        // When variable is an array, stack has been pushed with a HeapReference when calling load_xxxxx_variable functions
        thread.stack.pop().map_err(|err| thread.new_runtime_from_temporary(err.clone(), err.message.as_str()))?;
        load_array_index_value(thread, class, instance, call_frame, variable_identifier, &variable_from_string, variable_reference)?;
    }
    Ok(())
}

fn load_array_index_value(thread: &Thread, class: &Class, instance: &Option<Arc<Instance>>, call_frame: &mut CallFrame, variable_identifier: &str, variable_from_string: &Variable, variable_reference: u64) -> Result<(), RuntimeError> {
    let owner_reference = if mem::discriminant(&variable_from_string.scope) == mem::discriminant(&Scope::Instance) {
        instance.as_ref().unwrap().hash_code()
    } else if mem::discriminant(&variable_from_string.scope) == mem::discriminant(&Scope::Npc) {
        class.hash_code()
    } else if mem::discriminant(&variable_from_string.scope) == mem::discriminant(&Scope::Local) {
        call_frame.hash_code()
    } else {
        thread.global_owner_reference(variable_from_string)
    };
    let index = array_index_from_string(thread, variable_identifier)?;
    thread.load_array_element(owner_reference, variable_reference, index, || match variable_from_string.scope {
        Scope::Instance => instance.as_ref().unwrap().variables.read().unwrap().get(&variable_reference).cloned(),
        Scope::Npc => class.get_variable(variable_reference),
        Scope::Local => call_frame.get_local(variable_reference).cloned(),
        _ => None
    })
}

fn setd(thread: &Thread, class: &Class, instance: &mut Option<Arc<Instance>>, call_frame: &mut CallFrame, arguments: &[Value], arguments_ref: Vec<Option<u64>>, native_method_handler: &&dyn NativeMethodHandler) -> Result<(), RuntimeError> {
    // setarray getd("name"), values... passes one more argument after its values: values are assigned from index 0
    let is_setarray = arguments.len() > 2;
    let (arguments, arguments_ref) = if is_setarray {
        (&arguments[..arguments.len() - 1], &arguments_ref[..arguments_ref.len() - 1])
    } else {
        (arguments, &arguments_ref[..])
    };
    let variable_identifier = arguments[0].string_value().map_err(|err| thread.new_runtime_from_temporary(err, "setd first argument should be an expression producing a variable name"))?;
    let variable_identifier = &if is_setarray && !variable_identifier.contains('[') {
        format!("{}[0]", variable_identifier)
    } else {
        variable_identifier.clone()
    };
    let variable_value = arguments_ref[1];
    let variable = Variable::from_string(variable_identifier);
    let variable_reference = Vm::calculate_hash(&variable);
    let owner_reference = if mem::discriminant(&variable.scope) == mem::discriminant(&Scope::Instance) {
        instance.as_ref().unwrap().hash_code()
    } else if mem::discriminant(&variable.scope) == mem::discriminant(&Scope::Npc) {
        class.hash_code()
    } else if variable.scope.is_global() {
        thread.global_owner_reference(&variable)
    } else {
        call_frame.hash_code()
    };
    // to simulate the behavior when we assign via "set" and "=", where right expression of assigment is a constant reference, just before assigning the variable.
    thread.stack.push(ConstantPoolReference(variable_value.unwrap()));
    thread.variable_assign_reference(class, instance, call_frame, native_method_handler, variable.clone(), owner_reference)?;
    // When it is an array, we simulate ArrayStore OpCode. ArrayStore OpCode contains index for assignment, here we need to retrieve from first argument of "setd"
    if variable.value_ref.borrow().is_array() {
        let array = thread.vm.array_from_heap_reference(owner_reference, variable_reference);
        let array_index = array_index_from_string(thread, variable_identifier)?;
        let array = array.unwrap();
        array.assign(array_index, Some(variable_value.unwrap()), thread.array_update_callback(call_frame, native_method_handler, array.clone(), &class));
        // pop the value and the HeapReference pushed for the assignment
        thread.stack.truncate(thread.stack.len() - 2);
        if arguments.len() > 2 {
            let array_element = Value::ArrayEntry(Some((owner_reference, variable_reference, None, array_index)));
            return setarray(thread, call_frame, native_method_handler, &[&[array_element], &arguments[2..]].concat(), &arguments_ref[1..], class);
        }
    }
    Ok(())
}

fn array_index_from_string(thread: &Thread, variable_identifier: &str) -> Result<usize, RuntimeError> {
    let opening_bracket_index = variable_identifier.chars().position(|c| c == '[').unwrap();
    let closing_bracket_index = variable_identifier.chars().position(|c| c == ']').unwrap();

    variable_identifier[opening_bracket_index + 1..closing_bracket_index].parse::<usize>()
        .map_err(|_| thread.new_runtime_error(format!("Array index of {} should be a number and not negative", variable_identifier)))
}

fn copyarray(thread: &Thread, class: &Class, instance: &mut Option<Arc<Instance>>, call_frame: &mut CallFrame, native_method_handler: &&dyn NativeMethodHandler, arguments: Vec<Value>) -> Result<(), RuntimeError> {
    // The source is the first argument, the destination is the one before the count
    let (source, destination, count) = (&arguments[0], &arguments[arguments.len() - 2], &arguments[arguments.len() - 1]);
    let (destination_owner_reference, destination_reference, destination_index) = if arguments.len() == 3 { // copyarray getd(name), ...
        let name = destination.string_value().map_err(|err| thread.new_runtime_from_temporary(err, "copyarray first argument should be an array element"))?;
        declare_array_from_name(thread, class, instance, call_frame, native_method_handler, name)?
    } else {
        let (destination_owner_reference, destination_reference, _, destination_index) = destination.array_entry_value().map_err(|err|
            thread.new_runtime_from_temporary(err, "copyarray first argument should be an array element"))?;
        (*destination_owner_reference, *destination_reference, *destination_index)
    };
    let (source_array_owner_reference, source_array_reference, _, source_array_index) = source.array_entry_value().map_err(|err|
        thread.new_runtime_from_temporary(err, "copyarray second argument should be an array element"))?;
    let count = count.number_value().map_err(|err| thread.new_runtime_from_temporary(err, "copyarray third argument should be  theamount of data to copy"))?;
    let destination_array = thread.vm.array_from_heap_reference(destination_owner_reference, destination_reference).unwrap();
    let source_array = thread.vm.array_from_heap_reference(*source_array_owner_reference, *source_array_reference).unwrap();
    if destination_array.value_type != source_array.value_type {
        return Err(RuntimeError::new_string(thread.current_source_line.clone(),
                                            thread.stack_traces.clone(),
                                            format!("copyarray - tried to assign an array of {} (second argument) to an array of {}",
                                                    source_array.value_type.display_type(), destination_array.value_type.display_type())));
    }
    destination_array.copyarray(source_array, destination_index, *source_array_index, count as usize,
                                thread.array_remove_items_callback(call_frame, native_method_handler, destination_array.clone(), &class),
                                thread.array_update_callback(call_frame, native_method_handler, destination_array.clone(), &class))
        .map_err(|err| RuntimeError::from_temporary(thread.current_source_line.clone(), thread.stack_traces.clone(), err))
}

// Creates the array of "copyarray getd(name)" when it does not exist. Gives its owner reference, its reference and the index of the name
fn declare_array_from_name(thread: &Thread, class: &Class, instance: &mut Option<Arc<Instance>>, call_frame: &mut CallFrame, native_method_handler: &&dyn NativeMethodHandler, name: &String) -> Result<(u64, u64, usize), RuntimeError> {
    let variable = Variable::from_string(name);
    if !variable.value_ref.borrow().is_array() {
        return Err(thread.new_runtime_error(format!("copyarray first argument should be an array element. \"{}\" has no index", name)));
    }
    let variable_reference = Vm::calculate_hash(&variable);
    let owner_reference = if mem::discriminant(&variable.scope) == mem::discriminant(&Scope::Instance) {
        instance.as_ref().unwrap().hash_code()
    } else if mem::discriminant(&variable.scope) == mem::discriminant(&Scope::Npc) {
        class.hash_code()
    } else if mem::discriminant(&variable.scope) == mem::discriminant(&Scope::Local) {
        call_frame.hash_code()
    } else {
        thread.global_owner_reference(&variable)
    };
    let stack_len = thread.stack.len();
    thread.variable_assign_reference(class, instance, call_frame, native_method_handler, variable.clone(), owner_reference)?;
    if variable.scope.is_global() {
        // Reads the values the host has
        thread.load_global(class, instance, call_frame, native_method_handler, &variable)?;
    }
    // pop the HeapReference pushed by the declaration and the load
    thread.stack.truncate(stack_len);
    Ok((owner_reference, variable_reference, array_index_from_string(thread, name)?))
}

fn inarray(thread: &Thread, arguments: &[Value], arguments_ref: Vec<Option<u64>>) -> Result<(), RuntimeError> {
    let (owner_reference, reference) = if arguments[0].is_reference() {
        arguments[0].reference_value().map_err(|err|
            thread.new_runtime_from_temporary(err, "inarray first argument should be array name"))?
    } else {
        let (owner_reference, reference, _, _) = arguments[0].array_entry_value().map_err(|err|
            thread.new_runtime_from_temporary(err, "inarray first argument should be array name"))?;
        (*owner_reference, *reference)
    };
    let reference_to_find = arguments_ref[1].unwrap();
    let index = thread.vm.array_from_heap_reference(owner_reference, reference)
        .map_or(-1, |array| array.index_of(reference_to_find));
    let index_constant_ref = thread.vm.add_in_constant_pool(Value::Number(Some(index as i32)));
    thread.stack.push(StackEntry::ConstantPoolReference(index_constant_ref));
    Ok(())
}

fn countinarray(thread: &Thread, arguments: &[Value], arguments_ref: &[Option<u64>]) -> Result<(), RuntimeError> {
    let (first_is_string, first_values, first_index) = countinarray_values(thread, &arguments[0], arguments_ref[0]);
    let (second_is_string, second_values, second_index) = countinarray_values(thread, &arguments[1], arguments_ref[1]);
    let mut count = 0;
    if !first_values.is_empty() && !second_values.is_empty() {
        // A negative index becomes larger than any array size
        if first_index >= first_values.len() || second_index >= second_values.len() {
            return Err(thread.new_runtime_error("countinarray start index should be lower than array size".to_string()));
        }
        if first_is_string != second_is_string {
            return Err(thread.new_runtime_error("countinarray arguments should be both strings or both numbers".to_string()));
        }
        for value in &first_values[first_index..] {
            count += second_values[second_index..].iter().filter(|other| *other == value).count();
        }
    }
    thread.push_constant_on_stack(Value::new_number(count as i32));
    Ok(())
}

// Type, constant references and start index of an argument: a whole array, an array element (rest of the array from its index) or a single value
fn countinarray_values(thread: &Thread, argument: &Value, argument_ref: Option<u64>) -> (bool, Vec<u64>, usize) {
    let (owner_reference, reference, index) = match argument {
        Value::Reference(Some((owner_reference, reference))) => (*owner_reference, *reference, 0),
        Value::ArrayEntry(Some((owner_reference, reference, _, index))) => (*owner_reference, *reference, *index),
        _ => return (argument.is_string(), vec![argument_ref.unwrap()], 0)
    };
    // An array whose filling code never ran is not in the heap: it is empty
    let Ok(array) = thread.vm.array_from_heap_reference(owner_reference, reference) else {
        return (false, vec![], 0);
    };
    let is_string = array.value_type.match_value(&Value::new_empty_string());
    // An array element without value reads as "" or 0
    let default_reference = Vm::calculate_hash(&if is_string { Constant::String(String::new()) } else { Constant::Number(0) });
    let values = array.values.read().unwrap().iter().map(|value| value.unwrap_or(default_reference)).collect();
    (is_string, values, index)
}

fn deletearray(thread: &Thread, call_frame: &mut CallFrame, native_method_handler: &&dyn NativeMethodHandler, arguments: &[Value], class: &Class) -> Result<(), RuntimeError> {
    let (owner_reference, reference, _, index) = arguments[0].array_entry_value().map_err(|err|
        thread.new_runtime_from_temporary(err, "deletearray first argument should be array name"))?;
    let size = arguments[1].number_value().map_err(|err| thread.new_runtime_from_temporary(err, "deletearray second argument should be number of element to delete"))? as usize;
    let array = thread.vm.array_from_heap_reference(*owner_reference, *reference).unwrap();
    array.remove(*index, size, thread.array_remove_items_callback(call_frame, native_method_handler, array.clone(), &class));
    if let Some(callback) = thread.array_update_callback(call_frame, native_method_handler, array.clone(), &class) {
        callback(array.as_ref().clone());
    }
    Ok(())
}

fn getelementofarray(thread: &Thread, arguments: &[Value]) -> Result<(), RuntimeError> {
    let (owner_reference, reference) = arguments[0].reference_value().map_err(|err|
        thread.new_runtime_from_temporary(err, "getelementofarray first argument should be array name"))?;
    let index = arguments[1].number_value().map_err(|err| thread.new_runtime_from_temporary(err, "getelementofarray second argument should be array index"))? as usize;
    let array = thread.vm.array_from_heap_reference(owner_reference, reference)
        .map_err(|err| thread.new_runtime_from_temporary(err, "getelementofarray first argument is an array that was never filled"))?;
    let reference = array.get(index).map_err(|err| RuntimeError::from_temporary(thread.current_source_line.clone(), thread.stack_traces.clone(), err))?
        .unwrap_or_else(|| thread.vm.add_in_constant_pool(array.value_type.default_constant().value()));
    thread.stack.push(StackEntry::ConstantPoolReference(reference));
    Ok(())
}

fn setarray(thread: &Thread, call_frame: &mut CallFrame, native_method_handler: &&dyn NativeMethodHandler, arguments: &[Value], arguments_ref: &[Option<u64>], class: &Class) -> Result<(), RuntimeError> {
    let (owner_reference, reference, _, index) = arguments[0].array_entry_value().map_err(|err|
        thread.new_runtime_from_temporary(err, "setarray first argument should be array name"))?;
    let array = thread.vm.array_from_heap_reference(*owner_reference, *reference).unwrap();
    // first parameters of setarray is already assigned to index, and thus is not part of arguments.
    // so we assign arguments starting at index + 1;
    let mut index = index + 1; // setarray .@a[0], assignment, arguments.
    for (i, array_reference) in arguments_ref.iter().enumerate() { // arguments are in reverse order
        if i == 0 {
            continue;
        }
        if array_reference.is_some() {
            if !array.value_type.match_value(&arguments[i]) {
                return Err(RuntimeError::new_string(thread.current_source_line.clone(), thread.stack_traces.clone(),
                                                    format!("setarray - tried to assign {} ({}th arguments) to an array of {}",
                                                            arguments[i].display_type(), i + 2, array.value_type.display_type())));
            }
            array.assign::<Box<dyn Fn(Array)>>(index, Some(array_reference.unwrap()), None);
            index += 1;
        }
    }
    let maybe_callback = thread.array_update_callback(call_frame, native_method_handler, array.clone(), &class);
    if let Some(callback) = maybe_callback {
        callback(array.as_ref().clone());
    }
    Ok(())
}

fn cleararray(thread: &Thread, call_frame: &mut CallFrame, native_method_handler: &&dyn NativeMethodHandler, arguments: &[Value], class: &Class) -> Result<(), RuntimeError> {
    let (owner_reference, reference, _, index) = arguments[0].array_entry_value().map_err(|err|
        thread.new_runtime_from_temporary(err, "cleararray first argument should be array name"))?;
    let value = arguments[1].clone();
    let size = arguments[2].number_value().map_err(|err| thread.new_runtime_from_temporary(err, "cleararray third argument should be number of values to set"))?;
    let array = thread.vm.array_from_heap_reference(*owner_reference, *reference).unwrap();
    if !array.value_type.match_value(&value) {
        return Err(RuntimeError::new_string(thread.current_source_line.clone(),
                                            thread.stack_traces.clone(),
                                            format!("cleararray - tried to assign {} (second argument) to an array of {}",
                                                    value.display_type(), array.value_type.display_type())));
    }
    let value_reference = thread.vm.add_in_constant_pool(value);
    array.assign_multiple(*index, size as usize, value_reference, thread.array_update_callback(call_frame, native_method_handler, array.clone(), &class));
    Ok(())
}

fn getarraysize(thread: &Thread, arguments: &[Value]) -> Result<(), RuntimeError> {
    let (owner_reference, reference) = arguments[0].reference_value().map_err(|err|
        thread.new_runtime_from_temporary(err, "getarraysize first argument should be array name"))?;
    let array = thread.vm.array_from_heap_reference(owner_reference, reference)
        .map_err(|err| thread.new_runtime_from_temporary(err, "getarraysize first argument is an array that was never filled"))?;
    let len = array.len();
    let reference = thread.vm.add_in_constant_pool(Value::Number(Some(len as i32)));
    thread.stack.push(StackEntry::ConstantPoolReference(reference));
    Ok(())
}

fn implode(thread: &Thread, arguments: &[Value]) -> Result<(), RuntimeError> {
    let (owner_reference, reference) = arguments[0].reference_value().map_err(|err|
        thread.new_runtime_from_temporary(err, "implode first argument should be array name"))?;
    let array = thread.vm.array_from_heap_reference(owner_reference, reference)
        .map_err(|err| thread.new_runtime_from_temporary(err, "implode first argument is an array that was never filled"))?;
    let array_values_guard = array.values.read().unwrap();
    let joined_values = array_values_guard.iter().enumerate()
        .map(|(index, _)| array_values_guard.get(index).unwrap()).filter(|v| v.is_some())
        .map(|constant_ref| thread.vm.get_from_constant_pool(constant_ref.unwrap()).unwrap().value().string_value().unwrap().clone())
        .collect::<Vec<String>>()
        .join(arguments[1].string_value().map_err(|_| thread.new_runtime_error(String::from("implode second argument should be a string")))?);
    let reference = thread.vm.add_in_constant_pool(Value::new_string(joined_values));
    thread.stack.push(StackEntry::ConstantPoolReference(reference));
    Ok(())
}

fn getarg(thread: &Thread, call_frame: &CallFrame, arguments: &Vec<Value>) -> Result<(), RuntimeError> {
    let index = arguments[0].number_value().map_err(|err| thread.new_runtime_from_temporary(err, "getarg first argument should be number of argument"))? as usize;
    if arguments.len() == 1 && index >= call_frame.arguments_count {
        return Err(RuntimeError::new_string(thread.current_source_line.clone(), thread.stack_traces.clone(), format!("Can't call getarg({}) which is greater than number of arguments provided: {}. Maximum allow index is {}. Consider calling getarg with a default value: getarg({}, DEFAULT_VALUE)", index, call_frame.arguments_count, call_frame.arguments_count as isize - 1, index)));
    } else if arguments.len() == 2 && index >= call_frame.arguments_count {
        let value = arguments[1].clone();
        let reference = thread.vm.add_in_constant_pool(value);
        thread.stack.push(StackEntry::ConstantPoolReference(reference));
    } else if arguments.len() > 2 {
        return Err(RuntimeError::new_string(thread.current_source_line.clone(), thread.stack_traces.clone(), String::from("Can't call getarg with more than 2 arguments")));
    } else {
        let stack_entry = thread.stack.peek(call_frame.stack_pointer + index).map_err(|err| thread.new_runtime_from_temporary(err.clone(), err.message.as_str()))?;
        thread.stack.push(stack_entry);
    }
    Ok(())
}