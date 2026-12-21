use arboard::Clipboard;
use bael_model::{BaelError, Result};

/// Copy UTF-8 text to the native OS clipboard (Wayland/X11/Win32/macOS).
pub fn copy_to_clipboard(text: &str) -> Result<()> {
    let mut clipboard = Clipboard::new().map_err(|err| BaelError::Clipboard {
        message: err.to_string(),
    })?;
    clipboard
        .set_text(text.to_owned())
        .map_err(|err| BaelError::Clipboard {
            message: err.to_string(),
        })
}
