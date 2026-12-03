//! 배지 그리기 기본 도구

pub mod badges;
mod format;
pub mod mascot;

pub use format::{format_commas, format_compact, format_short};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Light,
    Dark,
}
