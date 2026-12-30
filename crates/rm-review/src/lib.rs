//! What a reviewer sees next: the ordered queue of necessary cells and the record list.
#![forbid(unsafe_code)]

mod navigator;
mod queue;

pub use navigator::{navigator, NavItem, Stitch};
pub use queue::queue;
