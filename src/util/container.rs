use std::collections::HashSet;
use std::hash::Hash;

pub trait Container<T>: IntoIterator<Item = T> {
    fn contain_item(&self, item: &T) -> bool;
}

impl<T: Eq> Container<T> for Vec<T> {
    fn contain_item(&self, item: &T) -> bool {
        self.contains(item)
    }
}

impl<T> Container<T> for HashSet<T>
where
    T: Eq + Hash,
{
    fn contain_item(&self, item: &T) -> bool {
        self.contains(item)
    }
}
