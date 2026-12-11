#![no_std]

extern crate alloc;

use alloc::vec::Vec;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Entry {
    pub name: usize,
    pub body: usize,
}

pub fn body_after_modify(name: usize, body: usize, modified: usize, new_body: usize) -> usize {
    if name == modified {
        new_body
    } else {
        body
    }
}

pub fn stays_after_remove(name: usize, removed: usize) -> bool {
    name != removed
}

pub fn name_after_rename(name: usize, from: usize, to: usize) -> usize {
    if name == from {
        to
    } else {
        name
    }
}

pub fn position(entries: &[Entry], name: usize) -> Option<usize> {
    let mut index = 0;
    while index < entries.len() {
        if entries[index].name == name {
            return Some(index);
        }
        index += 1;
    }
    None
}

pub fn added(entries: &[Entry], entry: Entry) -> Vec<Entry> {
    let mut result = Vec::new();
    let mut index = 0;
    while index < entries.len() {
        result.push(entries[index]);
        index += 1;
    }
    result.push(entry);
    result
}

pub fn modified(entries: &[Entry], name: usize, body: usize) -> Vec<Entry> {
    let mut result = Vec::new();
    let mut index = 0;
    while index < entries.len() {
        let entry = entries[index];
        result.push(Entry {
            name: entry.name,
            body: body_after_modify(entry.name, entry.body, name, body),
        });
        index += 1;
    }
    result
}

pub fn removed(entries: &[Entry], name: usize) -> Vec<Entry> {
    let mut result = Vec::new();
    let mut index = 0;
    while index < entries.len() {
        let entry = entries[index];
        if stays_after_remove(entry.name, name) {
            result.push(entry);
        }
        index += 1;
    }
    result
}

pub fn renamed(entries: &[Entry], from: usize, to: usize) -> Vec<Entry> {
    let mut result = Vec::new();
    let mut index = 0;
    while index < entries.len() {
        let entry = entries[index];
        result.push(Entry {
            name: name_after_rename(entry.name, from, to),
            body: entry.body,
        });
        index += 1;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    fn entries() -> Vec<Entry> {
        vec![
            Entry { name: 1, body: 10 },
            Entry { name: 2, body: 20 },
            Entry { name: 3, body: 30 },
        ]
    }

    #[test]
    fn position_gives_the_place_of_a_name_and_none_for_a_name_that_is_absent() {
        assert_eq!(position(&entries(), 2), Some(1));
        assert_eq!(position(&entries(), 4), None);
        assert_eq!(position(&[], 1), None);
    }

    #[test]
    fn adding_keeps_every_entry_and_puts_the_new_one_last() {
        let result = added(&entries(), Entry { name: 4, body: 40 });
        assert_eq!(&result[..3], &entries()[..]);
        assert_eq!(result[3], Entry { name: 4, body: 40 });
        assert_eq!(result.len(), 4);
    }

    #[test]
    fn modifying_changes_the_body_of_the_named_entry_alone() {
        let result = modified(&entries(), 2, 21);
        assert_eq!(
            result,
            vec![
                Entry { name: 1, body: 10 },
                Entry { name: 2, body: 21 },
                Entry { name: 3, body: 30 },
            ]
        );
    }

    #[test]
    fn removing_takes_out_the_named_entry_alone_and_keeps_the_order() {
        let result = removed(&entries(), 2);
        assert_eq!(
            result,
            vec![Entry { name: 1, body: 10 }, Entry { name: 3, body: 30 }]
        );
    }

    #[test]
    fn renaming_changes_the_name_of_the_named_entry_and_nothing_else() {
        let result = renamed(&entries(), 2, 5);
        assert_eq!(
            result,
            vec![
                Entry { name: 1, body: 10 },
                Entry { name: 5, body: 20 },
                Entry { name: 3, body: 30 },
            ]
        );
    }

    #[test]
    fn a_name_that_is_absent_changes_nothing() {
        assert_eq!(modified(&entries(), 9, 90), entries());
        assert_eq!(removed(&entries(), 9), entries());
        assert_eq!(renamed(&entries(), 9, 8), entries());
    }
}
