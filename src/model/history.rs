use std::collections::VecDeque;

const DEFAULT_MAX_HISTORY: usize = 50;

/// Bounded immutable snapshot history for profile undo/redo (`Ctrl+Z` / `Ctrl+Shift+Z`).
#[derive(Debug, Clone)]
pub struct UndoHistory<T> {
    undo_stack: VecDeque<T>,
    redo_stack: Vec<T>,
    max_depth: usize,
}

impl<T> Default for UndoHistory<T> {
    fn default() -> Self {
        Self::with_capacity(DEFAULT_MAX_HISTORY)
    }
}

impl<T> UndoHistory<T> {
    pub fn with_capacity(max_depth: usize) -> Self {
        Self {
            undo_stack: VecDeque::new(),
            redo_stack: Vec::new(),
            max_depth: max_depth.max(1),
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    pub fn clear(&mut self) {
        self.undo_stack.clear();
        self.redo_stack.clear();
    }
}

impl<T: Clone + PartialEq> UndoHistory<T> {
    /// Records the state *before* an edit; deduplicates consecutive identical snapshots and clears redo.
    pub fn record(&mut self, previous_state: T) {
        if self.undo_stack.back() == Some(&previous_state) {
            return;
        }
        if self.undo_stack.len() >= self.max_depth {
            self.undo_stack.pop_front();
        }
        self.undo_stack.push_back(previous_state);
        self.redo_stack.clear();
    }

    /// Undoes one step: pushes `current_state` onto redo and returns the previous snapshot.
    pub fn undo(&mut self, current_state: T) -> Option<T> {
        let prev = self.undo_stack.pop_back()?;
        self.redo_stack.push(current_state);
        Some(prev)
    }

    /// Redoes one step: pushes `current_state` onto undo and returns the next snapshot.
    pub fn redo(&mut self, current_state: T) -> Option<T> {
        let next = self.redo_stack.pop()?;
        if self.undo_stack.len() >= self.max_depth {
            self.undo_stack.pop_front();
        }
        self.undo_stack.push_back(current_state);
        Some(next)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn undo_redo_roundtrip_and_branch_truncation() {
        let mut h = UndoHistory::with_capacity(3);
        assert!(!h.can_undo());
        assert!(!h.can_redo());

        h.record(800u16);
        h.record(1200);
        h.record(1600);
        h.record(3200); // drops 800 because capacity = 3

        let s = h.undo(6400).unwrap();
        assert_eq!(s, 3200);
        assert!(h.can_redo());

        let s2 = h.undo(s).unwrap();
        assert_eq!(s2, 1600);

        let r1 = h.redo(s2).unwrap();
        assert_eq!(r1, 3200);

        // Recording a new edit truncates the redo stack
        h.record(r1);
        assert!(!h.can_redo());
    }
}
