//! Shows a file selected in the file manager.

use std::path::Path;
use std::process::Command;

pub(crate) fn reveal(path: &Path) -> Result<(), String> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // A quote would end the quoted path early; no Windows path has one.
        let text = path.to_str().filter(|s| !s.contains('"')).ok_or_else(|| format!("{} isn't a usable path", path.display()))?;
        let windows = std::env::var_os("SystemRoot").ok_or("no Windows folder")?;
        let mut command = Command::new(Path::new(&windows).join("explorer.exe"));
        // Passed raw: `arg` would quote all of `/select,...` and Explorer then ignores it.
        command.raw_arg(format!("/select,\"{}\"", text.replace('/', "\\")));
        command.spawn().map(|_| ()).map_err(|e| e.to_string())
    }
    #[cfg(not(windows))]
    {
        let (program, target) = if cfg!(target_os = "macos") { ("open", path) } else { ("xdg-open", path.parent().unwrap_or(path)) };
        let mut command = Command::new(program);
        if cfg!(target_os = "macos") {
            command.arg("-R");
        }
        command.arg(target).spawn().map(|_| ()).map_err(|e| e.to_string())
    }
}
