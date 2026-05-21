// use hir::Semantics;
use ide_db::{FilePosition, RootDatabase};
// use syntax::AstNode;

// Feature: View Assembly
//
// | Editor  | Action Name  |
// |---------|--------------|
// | VS Code | **rust-analyzer: View Assembly**
pub(crate) fn view_asm(_db: &RootDatabase, _position: FilePosition) -> String {
    // okay, so in abstract, we’d like to just shell out to `cargo-show-asm`
    // and hoik stdout into the string we have here.
    "stub".into()
}
