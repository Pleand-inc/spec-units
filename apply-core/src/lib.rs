#![no_std]

extern crate alloc;

use alloc::vec::Vec;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Entry {
    pub name: usize,
    pub body: usize,
}

#[must_use]
pub fn is_modified(name: usize, modified: usize) -> bool {
    name == modified
}

#[must_use]
pub fn body_after_modify(is_modified: bool, body: usize, new_body: usize) -> usize {
    if is_modified {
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
            body: body_after_modify(is_modified(entry.name, name), entry.body, body),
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
    fn the_rule_of_modify_gives_the_new_body_for_true_and_the_body_for_false() {
        assert_eq!(body_after_modify(true, 20, 21), 21);
        assert_eq!(body_after_modify(false, 20, 21), 20);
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
