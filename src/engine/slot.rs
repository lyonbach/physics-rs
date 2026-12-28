pub struct Slot<T> {
    items: Vec<Option<T>>,  // Stores the items, with None representing a free slot
    free: Vec<usize>        // Stores the indices of free slots in the items vector
}

impl<T> Slot<T> {
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            free: Vec::new()
        }
    }

    /// Inserts an item into the slot, returning its slot ID. Reuses free slots if available.
    pub fn insert(&mut self, item: T) -> usize {
        if let Some(id) = self.free.pop() {
            self.items[id] = Some(item);
            return id;
        } else {
            self.items.push(Some(item));
            self.items.len() - 1
        }
    }

    /// Removes the item at the given slot ID, if it exists, and returns it.
    pub fn remove(&mut self, id: usize) -> Option<T> {
        let item = self.items.get_mut(id)?.take();
        if item.is_some() {
            self.free.push(id);
        }
        item
    }

    /// Returns a reference to the item at the given slot ID, if it exists.
    pub fn get(&self, id: usize) -> Option<&T> {
        self.items.get(id)?.as_ref()
    }

    /// Returns a mutable reference to the item at the given slot ID, if it exists.
    pub fn get_mut(&mut self, id: usize) -> Option<&mut T> {
        self.items.get_mut(id)?.as_mut()
    }

    /// Returns the number of occupied slots.
    pub fn len(&self) -> usize {
        self.items.len() - self.free.len()
    }

    /// Returns an iterator over the occupied slots.
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.items.iter().flatten()
    }

    /// Returns an iterator over the occupied slots, yielding mutable references.
    pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut T> {
        self.items.iter_mut().flatten()
    }

    /// Pop the last occupied slot, if any, and return its slot ID and item.
    pub fn pop(&mut self) -> Option<(usize, T)> {
        let id = self.items.iter().rposition(|slot| slot.is_some())?;
        let value = self.remove(id)?;
        Some((id, value))
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_insert_and_remove() {
        let mut slot = Slot::new();
        let id = slot.insert(42);
        assert_eq!(slot.get(id), Some(&42));
        assert_eq!(slot.len(), 1);
        assert_eq!(slot.remove(id), Some(42));
        assert_eq!(slot.get(id), None);
        assert_eq!(slot.len(), 0);
    }
    
    #[test]
    fn test_iter() {
        let mut slot = Slot::new();
        let id1 = slot.insert('a');
        let id2 = slot.insert('b');
        slot.remove(id1);
        let items: Vec<_> = slot.iter().cloned().collect();
        assert_eq!(items, vec!['b']);
        assert_eq!(slot.len(), 1);
        println!("{:?}", items[0]);
    }
}