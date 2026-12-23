//! What the engine is tested with: a file system and a Drive in memory that break where a test says so, and a
//! computer that joins them. The interface's tests show their states with them too.

pub mod cloud;
pub mod desk;
pub mod memory;

use std::{
    io,
    sync::atomic::{AtomicBool, AtomicI64, Ordering},
};

/// Ends everything at one step, as a crash does: whatever the engine still tries fails until the next start.
#[derive(Default)]
pub struct Fuse {
    /// Steps until it blows. Negative where it does not.
    left: AtomicI64,
    /// How many steps there were.
    burnt: AtomicI64,
    blown: AtomicBool,
}
impl Fuse {
    pub fn new() -> Self {
        Self {
            left: AtomicI64::new(-1),
            ..Default::default()
        }
    }
    /// Blows before the step that follows `steps` more ones.
    pub fn set(&self, steps: i64) {
        self.left.store(steps, Ordering::SeqCst);
    }
    /// A new start. Answers whether it had blown.
    pub fn renew(&self) -> bool {
        self.left.store(-1, Ordering::SeqCst);
        self.blown.swap(false, Ordering::SeqCst)
    }
    pub fn is_blown(&self) -> bool {
        self.blown.load(Ordering::SeqCst)
    }
    pub fn burnt(&self) -> i64 {
        self.burnt.load(Ordering::SeqCst)
    }
    /// Asked before every step that changes something. Answers whether it still happens.
    pub fn burn(&self) -> bool {
        if self.is_blown() {
            return false;
        }
        self.burnt.fetch_add(1, Ordering::SeqCst);
        let left = self.left.load(Ordering::SeqCst);
        if left == 0 {
            self.blown.store(true, Ordering::SeqCst);
            return false;
        }
        if left > 0 {
            self.left.store(left - 1, Ordering::SeqCst);
        }
        true
    }
    fn step(&self) -> io::Result<()> {
        if self.burn() {
            Ok(())
        } else {
            Err(io::Error::other("the fuse has blown"))
        }
    }
    fn alive(&self) -> io::Result<()> {
        if self.is_blown() {
            Err(io::Error::other("the fuse has blown"))
        } else {
            Ok(())
        }
    }
}
