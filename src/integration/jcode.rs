//! Jcode integration (experimental, CLI-only).
//!
//! Unlike the hook/plugin based targets, Jcode needs no files installed: its TUI
//! reports `idle`/`working`, the session id and its `jcode --resume` command to
//! Herdr itself through `herdr pane report-agent` (source `jcode`, agent
//! `jcode`) and releases the pane on quit. What Herdr has to provide is the
//! other half: recognising `jcode` as a known agent (process name
//! `jcode-<os>-<arch>[.bin]`) and trusting that reporter, so that
//! `herdr agent prompt` and `herdr agent send-keys` reach the pane. Both live in
//! `detect`, so this target only checks the prerequisites and says so.

use std::io;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use super::registry::command_available;

pub(crate) const JCODE_REPORT_SOURCE: &str = "jcode";

/// First line of `jcode --version`, e.g. `jcode v1.5.0 (bcbc2f5fd)`.
fn jcode_version() -> Option<String> {
    let out = Command::new("jcode")
        .arg("--version")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    out.status.success().then_some(())?;
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .next()
        .map(|line| line.trim().to_string())
        .filter(|line| !line.is_empty())
}

pub(crate) fn jcode_state_dir() -> Option<PathBuf> {
    let home = std::env::var_os("JCODE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".jcode")))?;
    Some(home)
}

pub(crate) fn install_messages(version: Option<&str>) -> Vec<String> {
    vec![
        format!(
            "jcode{} reports its state to herdr itself (source `{JCODE_REPORT_SOURCE}`); nothing to install",
            version.map(|v| format!(" ({v})")).unwrap_or_default()
        ),
        "herdr recognises jcode panes as agent `jcode`: `herdr agent prompt <name> <text>` works once the pane has a name (herdr agent rename)".to_string(),
        "inside herdr, new jcode sessions report automatically; restart long-lived sessions started under an older herdr".to_string(),
    ]
}

pub(crate) fn install_experimental_jcode() -> io::Result<Vec<String>> {
    let result = if command_available("jcode") {
        Ok(install_messages(jcode_version().as_deref()))
    } else {
        Err(io::Error::new(
            io::ErrorKind::NotFound,
            "jcode was not found in PATH. install jcode first",
        ))
    };
    crate::logging::integration_action(
        "install",
        "jcode",
        if result.is_ok() { "ok" } else { "error" },
    );
    result
}

pub(crate) fn uninstall_experimental_jcode() -> io::Result<Vec<String>> {
    crate::logging::integration_action("uninstall", "jcode", "ok");
    Ok(vec![
        "nothing to uninstall: jcode's herdr reporting is built into jcode and herdr only recognises it"
            .to_string(),
    ])
}

/// One-line status for `herdr integration status`.
pub(crate) fn experimental_jcode_status_line() -> String {
    if !command_available("jcode") {
        return "jcode (experimental): jcode not found in PATH".to_string();
    }
    match jcode_version() {
        Some(version) => {
            format!("jcode (experimental): built in, reported natively by jcode ({version})")
        }
        None => "jcode (experimental): built in, reported natively by jcode".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn install_messages_mention_native_reporting_and_version() {
        let messages = install_messages(Some("jcode v1.5.0"));
        assert!(messages[0].contains("jcode v1.5.0"));
        assert!(messages[0].contains("nothing to install"));
        assert!(install_messages(None)[0].starts_with("jcode reports"));
    }
}
