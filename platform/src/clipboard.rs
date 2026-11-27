//! Copying secrets so Windows clipboard history, the cloud clipboard and clipboard managers skip
//! them (`ExcludeClipboardContentFromMonitorProcessing`, `CanIncludeInClipboardHistory = 0`,
//! `CanUploadToCloudClipboard = 0`; arboard registers those formats with RegisterClipboardFormatW).

use arboard::SetExtWindows;

/// Puts `text` on the clipboard with the three exclusion formats.
pub fn set_secret_text(
    clipboard: &mut arboard::Clipboard,
    text: String,
) -> Result<(), arboard::Error> {
    clipboard
        .set()
        .exclude_from_monitoring()
        .exclude_from_history()
        .exclude_from_cloud()
        .text(text)
}
