//! What the licence lock asks of the window. The gate itself lives in the app crate, which draws before this window:
//! it tells this crate whether the program is read-only, takes the Account request and answers "may this document be
//! saved now?" (one last save per document once the licence has ended).

use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, Ordering};

static READ_ONLY: AtomicBool = AtomicBool::new(false);
/// Set by Help ▸ Account and licence; the app crate swaps it and opens the gate's account window.
pub static ACCOUNT_REQUESTED: AtomicBool = AtomicBool::new(false);

type SaveHook = Box<dyn FnMut(&str) -> bool>;

thread_local! {
    static SAVE_HOOK: RefCell<Option<SaveHook>> = const { RefCell::new(None) };
}

/// The gate's verdict this frame: editing is off while true (open, view and export stay on).
pub fn set_read_only(on: bool) {
    READ_ONLY.store(on, Ordering::Relaxed);
}

#[must_use]
pub fn read_only() -> bool {
    READ_ONLY.load(Ordering::Relaxed)
}

/// The gate's "may this document be saved" question, asked on the window's thread.
pub fn set_save_hook(hook: SaveHook) {
    SAVE_HOOK.with(|slot| *slot.borrow_mut() = Some(hook));
}

/// Whether `document` may be saved now: always while the licence runs; once while it has ended.
#[must_use]
pub fn may_save(document: &str) -> bool {
    if !read_only() {
        return true;
    }
    SAVE_HOOK.with(|slot| match slot.borrow_mut().as_mut() {
        Some(hook) => hook(document),
        None => false,
    })
}

/// Commands that change a package: refused while read-only.
#[must_use]
pub fn blocks(command: &str) -> bool {
    const ALLOWED_GRAPH: [&str; 12] = [
        "graph.cook",
        "graph.context",
        "graph.open",
        "graph.select",
        "graph.selectDownstream",
        "graph.selectUpstream",
        "graph.templates",
        "graph.annotation.select",
        "graph.node.info",
        "graph.node.parameterInfo",
        "graph.function.node.info",
        "graph.properties",
    ];
    if !read_only() {
        return false;
    }
    if command.starts_with("graph.") {
        return !ALLOWED_GRAPH.contains(&command);
    }
    ["edit.undo", "edit.redo", "edit.cut", "edit.paste", "edit.delete", "folder.", "library.add", "library.function.add", "explorer.move", "explorer.paste", "file.new", "file.import"]
        .iter()
        .any(|prefix| command.starts_with(prefix))
}

/// The commands that write the package to a file.
#[must_use]
pub fn is_save(command: &str) -> bool {
    matches!(command, "file.save" | "file.saveAs" | "file.saveAll" | "file.saveCopyAs")
}
