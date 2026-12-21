//! [`Shared`]: state that a zone's animator, its puzzle and its moving things hold together.
//!
//! A zone may be built on the streaming worker thread and handed to the game thread whole, so
//! everything its closures share must be `Send`. After the hand-off only the game thread
//! touches it, so the lock is never contended: it stands in for `Rc<RefCell<T>>` with the same
//! `borrow` and `borrow_mut` calls, and a poisoned lock (a panic elsewhere) still yields the value.

use std::fmt;
use std::sync::{Arc, PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard, TryLockError};

/// A cell shared by the closures of one zone. Cloning shares it.
pub struct Shared<T: ?Sized>(Arc<RwLock<T>>);

impl<T> Shared<T> {
    /// A new cell holding `value`.
    pub fn new(value: T) -> Self {
        Self(Arc::new(RwLock::new(value)))
    }

    /// Puts `value` in the cell and returns what was there.
    pub fn replace(&self, value: T) -> T {
        std::mem::replace(&mut *self.borrow_mut(), value)
    }
}

impl<T: ?Sized> Shared<T> {
    /// A cell around an existing lock, for a trait object: `Shared::from_arc(lock as Arc<..>)`.
    pub fn from_arc(lock: Arc<RwLock<T>>) -> Self {
        Self(lock)
    }

    /// The lock itself, to be turned into a trait object with [`Self::from_arc`].
    pub fn arc(&self) -> Arc<RwLock<T>> {
        Arc::clone(&self.0)
    }

    /// Reads the value.
    pub fn borrow(&self) -> RwLockReadGuard<'_, T> {
        self.0.read().unwrap_or_else(PoisonError::into_inner)
    }

    /// Changes the value.
    pub fn borrow_mut(&self) -> RwLockWriteGuard<'_, T> {
        self.0.write().unwrap_or_else(PoisonError::into_inner)
    }

    /// Changes the value, unless it is being read or changed already.
    pub fn try_borrow_mut(&self) -> Option<RwLockWriteGuard<'_, T>> {
        match self.0.try_write() {
            Ok(guard) => Some(guard),
            Err(TryLockError::Poisoned(poisoned)) => Some(poisoned.into_inner()),
            Err(TryLockError::WouldBlock) => None,
        }
    }
}

impl<T: ?Sized> Clone for Shared<T> {
    fn clone(&self) -> Self {
        Self(Arc::clone(&self.0))
    }
}

impl<T: Default> Default for Shared<T> {
    fn default() -> Self {
        Self::new(T::default())
    }
}

impl<T: ?Sized + fmt::Debug> fmt::Debug for Shared<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Shared").field(&&*self.borrow()).finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clones_share_one_value_across_threads() {
        let cell = Shared::new(1_u32);
        let other = cell.clone();
        let moved = std::thread::spawn(move || {
            *other.borrow_mut() += 1;
            other
        })
        .join()
        .expect("thread");
        assert_eq!(*cell.borrow(), 2);
        assert_eq!(*moved.borrow(), 2);
    }

    #[test]
    fn two_reads_at_once_do_not_block() {
        let cell = Shared::new(vec![1, 2]);
        let a = cell.borrow();
        let b = cell.borrow();
        assert_eq!(a.len() + b.len(), 4);
    }
}
