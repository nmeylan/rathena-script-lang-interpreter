use std::hash::{Hash, Hasher};
use std::sync::{Arc, RwLock};
use crate::lang::error::TemporaryRuntimeError;
use crate::lang::value::{Scope, ValueType};

#[derive(Debug)]
pub struct Array {
    pub(crate) reference: u64,
    pub(crate) values: RwLock<Vec<Option<u64>>>,
    pub(crate) value_type: ValueType,
    pub(crate) name: String,
    pub(crate) scope: Scope,
}

impl Clone for Array {
    fn clone(&self) -> Self {
        Self {
            reference: self.reference,
            values: RwLock::new(self.values.read().unwrap().clone()),
            value_type: self.value_type.clone(),
            name: self.name.clone(),
            scope: self.scope.clone()
        }
    }
}

impl Array {
    pub fn new(reference: u64, value_type: ValueType, scope: Scope, name: String) -> Self {
        Self {
            reference,
            values: RwLock::new(vec![]),
            value_type,
            name,
            scope
        }
    }

    pub fn is_scope_global(&self) -> bool {
        self.scope.is_global()
    }

    pub fn value_type(&self) -> ValueType {
        self.value_type.clone()
    }

    pub fn assign<F>(&self, index: usize, constant_pool_reference: Option<u64>, callback: Option<F>)
    where F: Fn(Self)
    {
        let mut values = self.values.write().unwrap();
        if index >= values.len() {
            values.resize(index + 1, None);
        }
        values[index] = constant_pool_reference;
        drop(values);
        if let Some(callback) = callback {
            callback(self.clone());
        }
    }

    pub fn get(&self, index: usize) -> Result<Option<u64>, TemporaryRuntimeError> {
        let values = self.values.read().unwrap();
        if index >= values.len() {
            return Err(TemporaryRuntimeError::new_string(format!("Array index out of bounds: index {}, length {}", index, values.len())));
        }
        Ok(values[index])
    }

    // The callback receives the start index and the length before the removal
    pub fn remove<F>(&self, index: usize, count: usize, callback: Option<F>)
        where F: Fn(Self, usize, usize)
    {
        let mut values = self.values.write().unwrap();
        let len = values.len();
        let end = index.saturating_add(count).min(len);
        let index = index.min(end);
        values.drain(index..end);
        drop(values);
        if let Some(callback) = callback {
            callback(self.clone(), index, len);
        }
    }

    pub fn index_of(&self, reference: u64) -> isize {
        self.values.read().unwrap().iter().position(|entry_ref| entry_ref.is_some() && entry_ref.unwrap() == reference)
            .map_or(-1, |index| index as isize)
    }

    pub fn copyarray<R, F>(&self, source_array: Arc<Array>, destination_array_start_index: usize, source_array_index: usize, count: usize, remove_callback: Option<R>, callback: Option<F>) -> Result<(), TemporaryRuntimeError>
        where R: Fn(Self, usize, usize), F: Fn(Self)
    {
        if count > 0 {
            source_array.get(source_array_index)?; // error when the start index is after the end
        }
        // Values are read before any is written: the source can be the same array
        let source_values = source_array.values.read().unwrap().iter().skip(source_array_index).take(count).copied().collect::<Vec<Option<u64>>>();
        let mut values = self.values.write().unwrap();
        let len = values.len();
        // As in rAthena, an element never set is copied too: the destination element loses its value
        let end = destination_array_start_index.saturating_add(count).min(len.max(destination_array_start_index + source_values.len()));
        values.resize(len.max(end), None);
        let mut is_value_removed = false;
        for index in destination_array_start_index..end {
            let value = source_values.get(index - destination_array_start_index).copied().flatten();
            is_value_removed |= values[index].is_some() && value.is_none();
            values[index] = value;
        }
        while values.last().is_some_and(|value| value.is_none()) {
            values.pop();
        }
        drop(values);
        if is_value_removed && let Some(remove_callback) = remove_callback {
            remove_callback(self.clone(), destination_array_start_index, len);
        }
        if let Some(callback) = callback {
            callback(self.clone());
        }
        Ok(())
    }

    pub fn len(&self) -> usize {
        self.values.read().unwrap().len()
    }

    pub fn is_empty(&self) -> bool {
        self.values.read().unwrap().is_empty()
    }

    pub fn assign_multiple<F>(&self, start_index: usize, size: usize, value_reference: u64, callback: Option<F>)
        where F: Fn(Self)
    {
        for i in start_index..(start_index + size) {
            self.assign::<F>(i, Some(value_reference), None);
        }
        if let Some(callback) = callback {
            callback(self.clone());
        }
    }
}


impl Hash for Array {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.reference.hash(state);
    }
}