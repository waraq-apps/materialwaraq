//! The MCP server (rmcp). Tool names are `snake_case`; each tool maps to one control-channel
//! method (see [`crate::rpc`]), answered in process (headless), by the open window while the
//! Waraq Hub's switch lets agents use it ([`crate::live`]), or by an app started with
//! `materialwaraq --control` (bridge, deprecated).

mod backend;
mod material_waraq_mcp;
mod parameter;

pub use backend::Backend;
pub use material_waraq_mcp::MaterialWaraqMcp;
