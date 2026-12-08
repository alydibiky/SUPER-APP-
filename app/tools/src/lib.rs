//! Exact tools the AI calls instead of guessing (FULL_PLAN §7: "code decides exact things").

pub mod calc;
pub mod dates;
pub mod hijri;
pub mod hijri_quick;
pub mod money;
pub mod quick;
pub mod sheets;

/// The calendar library, shared so the app uses the same pinned copy.
pub use jiff;
