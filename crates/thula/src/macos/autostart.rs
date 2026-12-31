//! Starts Thula with the session, through a file that macOS reads: a launch agent.

use anyhow::{Context, Result};
use std::io::ErrorKind;
use std::path::Path;
use thula_core::{Config, folders, logs};

/// The one of Thula.app, in `packaging/macos/Info.plist`.
const ID: &str = "com.dppst.thula";

/// Does what the settings say. Who turns it off in the settings of macOS is obeyed, that is
/// kept elsewhere.
pub fn follow() -> Result<()> {
    let folder = folders::autostart();
    let file = folder.join(format!("{ID}.plist"));
    if !Config::load()?.autostart {
        return match std::fs::remove_file(&file) {
            Err(e) if e.kind() != ErrorKind::NotFound => Err(e.into()),
            _ => Ok(()),
        };
    }
    let program = super::program()?;
    if !stays(&program) {
        logs::detail("not started with the session: this copy is not in its place yet");
        return Ok(());
    }
    let program = program.to_str().context("the path of Thula is not text")?;
    let new = agent(program);
    if std::fs::read_to_string(&file).is_ok_and(|old| old == new) {
        return Ok(());
    }
    std::fs::create_dir_all(&folder)?;
    std::fs::write(&file, new).with_context(|| format!("cannot write {}", file.display()))
}

/// Not opened from the disk image that it was downloaded in, nor from the hidden folder where
/// macOS runs what has not been moved since: both are gone the next day.
pub fn stays(program: &Path) -> bool {
    !program.starts_with("/Volumes") && !program.iter().any(|name| name == "AppTranslocation")
}

fn agent(program: &str) -> String {
    let program = program
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    // The last one gives it the name and the icon of Thula in the settings of macOS.
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key>
  <string>{ID}</string>
  <key>ProgramArguments</key>
  <array>
    <string>{program}</string>
    <string>daemon</string>
  </array>
  <key>RunAtLoad</key>
  <true/>
  <key>ProcessType</key>
  <string>Interactive</string>
  <key>AssociatedBundleIdentifiers</key>
  <string>{ID}</string>
</dict>
</plist>
"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_copy_that_goes_away_is_not_started_with_the_session() {
        let program = "Thula.app/Contents/MacOS/Thula";
        assert!(stays(&Path::new("/Applications").join(program)));
        assert!(stays(&Path::new("/Users/a/Applications").join(program)));
        assert!(!stays(&Path::new("/Volumes/Thula").join(program)));
        let hidden = "/private/var/folders/x/T/AppTranslocation/1-2/d";
        assert!(!stays(&Path::new(hidden).join(program)));
    }

    #[test]
    fn a_path_cannot_break_the_file() {
        assert!(agent("/Users/a&b/Thula").contains("<string>/Users/a&amp;b/Thula</string>"));
    }
}
