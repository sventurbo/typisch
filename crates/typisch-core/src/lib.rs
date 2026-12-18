//! The part of Typisch that has no window: compiling Typst documents, Git sync, saving files,
//! templates and the interface languages. The desktop app and the server both build on it.

pub mod compiler;
pub mod complete;
pub mod files;
pub mod git;
pub mod i18n;
pub mod templates;
pub mod wake;
