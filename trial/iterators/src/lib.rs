#![no_std]

extern crate alloc;

use alloc::vec::Vec;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Entry {
    pub name: usize,
    pub body: usize,
}

#[must_use]
pub fn body_after_modify(name: usize, body: usize, modified: usize, new_body: usize) -> usize {
    if name == modified {
        new_body
    } else {
        body
    }
}

#[must_use]
pub fn stays_after_remove(name: usize, removed: usize) -> bool {
    name != removed
}

#[must_use]
pub fn name_after_rename(name: usize, from: usize, to: usize) -> usize {
    if name == from {
        to
    } else {
        name
    }
}

#[must_use]
pub fn position(entries: &[Entry], name: usize) -> Option<usize> {
    entries.iter().position(|entry| entry.name == name)
}

#[must_use]
pub fn added(entries: &[Entry], entry: Entry) -> Vec<Entry> {
    let mut result = entries.to_vec();
    result.push(entry);
    result
}

#[must_use]
pub fn modified(entries: &[Entry], name: usize, body: usize) -> Vec<Entry> {
    entries
        .iter()
        .map(|entry| Entry {
            name: entry.name,
            body: body_after_modify(entry.name, entry.body, name, body),
        })
        .collect()
}

#[must_use]
pub fn removed(entries: &[Entry], name: usize) -> Vec<Entry> {
    entries
        .iter()
        .copied()
        .filter(|entry| stays_after_remove(entry.name, name))
        .collect()
}

#[must_use]
pub fn renamed(entries: &[Entry], from: usize, to: usize) -> Vec<Entry> {
    entries
        .iter()
        .map(|entry| Entry {
            name: name_after_rename(entry.name, from, to),
            body: entry.body,
        })
        .collect()
}
