//! Queue helpers for weakly-owned browser exports.

use std::{cell::RefCell, rc::Weak};

pub(crate) fn remove<T>(queue: &mut Vec<Weak<RefCell<T>>>, view: &Weak<RefCell<T>>) {
    queue.retain(|queued| !queued.ptr_eq(view));
}

#[cfg(test)]
mod tests {
    use super::remove;
    use std::{cell::RefCell, rc::Rc};

    #[test]
    fn removes_a_queued_view_while_a_strong_reference_keeps_it_alive() {
        let view = Rc::new(RefCell::new(()));
        let weak = Rc::downgrade(&view);
        let mut queue = vec![weak.clone()];
        assert!(queue[0].upgrade().is_some());

        remove(&mut queue, &weak);

        assert!(weak.upgrade().is_some());
        assert!(queue.is_empty());
    }
}
