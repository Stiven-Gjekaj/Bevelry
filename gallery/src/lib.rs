//! The gallery of Bevelry: the window, and the pages that the tests use.

/// The code that Slint generates. The lints of this project do not apply to it.
mod generated {
    #![allow(missing_docs, clippy::all, clippy::unwrap_used)]

    slint::include_modules!();
}

pub use generated::*;

/// The font of the gallery. The fonts are in `ui/fonts`, so the text looks the
/// same on each computer.
pub const FONT: &str = "Open Sans";
