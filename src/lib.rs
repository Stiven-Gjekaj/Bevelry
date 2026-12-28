//! Retro desktop widgets for [Slint](https://slint.dev) applications.
//!
//! The widgets are `.slint` files. This crate carries them and tells the
//! Slint compiler where they are. Add it to the build dependencies, and give
//! [`library_paths`] to the compiler in `build.rs`:
//!
//! ```no_run
//! # mod slint_build {
//! #     pub struct CompilerConfiguration;
//! #     impl CompilerConfiguration {
//! #         pub fn new() -> Self { Self }
//! #         pub fn with_library_paths(self, _: std::collections::HashMap<String, std::path::PathBuf>) -> Self { self }
//! #     }
//! #     pub fn compile_with_config(_: &str, _: CompilerConfiguration) -> Result<(), String> { Ok(()) }
//! # }
//! fn main() {
//!     let config = slint_build::CompilerConfiguration::new()
//!         .with_library_paths(bevelry::library_paths());
//!     slint_build::compile_with_config("ui/main.slint", config).unwrap();
//! }
//! ```
//!
//! Then import the widgets in a `.slint` file:
//!
//! ```slint
//! import { Button, Theme, ThemeName } from "@bevelry";
//! ```

use std::collections::HashMap;
use std::path::PathBuf;

/// The name of the library in an import: `@bevelry`.
pub const LIBRARY_NAME: &str = "bevelry";

/// The path of the `.slint` file that exports each widget.
#[must_use]
pub fn entry_point() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("ui/index.slint")
}

/// The library paths for `CompilerConfiguration::with_library_paths`.
///
/// An application with more libraries adds their paths to this map.
#[must_use]
pub fn library_paths() -> HashMap<String, PathBuf> {
    HashMap::from([(LIBRARY_NAME.to_string(), entry_point())])
}
