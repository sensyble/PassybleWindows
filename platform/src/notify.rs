//! Windows notifications (toasts) under the app's own name, with a click handler in this process: Passyble lives in
//! the tray, so nothing has to be started for one. The name and icon come from the Start menu shortcut with the
//! app's id, which the installer makes; without it Windows shows nothing and [`show`] says so.

use std::collections::HashMap;
use std::sync::Mutex;

use windows::core::{IInspectable, HSTRING};
use windows::Data::Xml::Dom::XmlDocument;
use windows::Foundation::TypedEventHandler;
use windows::Win32::Foundation::E_ACCESSDENIED;
use windows::UI::Notifications::{
    NotificationSetting, ToastNotification, ToastNotificationManager,
};

/// The toasts shown last, by tag: their click handlers live as long as they do.
static SHOWN: Mutex<Option<HashMap<String, ToastNotification>>> = Mutex::new(None);

const GROUP: &str = "passyble";

fn escaped(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            // Not allowed in XML 1.0: the whole toast would be refused.
            c if c.is_control() => out.push(' '),
            c => out.push(c),
        }
    }
    out
}

fn toast_xml(text: &str) -> String {
    format!(
        "<toast><visual><binding template=\"ToastGeneric\"><text>{}</text></binding></visual><audio silent=\"true\"/></toast>",
        escaped(text)
    )
}

/// Shows `text` without a sound. A newer one with the same `tag` (at most 16 characters) takes the older one's place.
/// `on_click` runs on a thread of Windows'. An error: nothing is shown (switched off for this app or altogether, or
/// no shortcut with `app_id`).
pub fn show(
    app_id: &str,
    text: &str,
    tag: &str,
    on_click: impl Fn() + Send + 'static,
) -> windows::core::Result<()> {
    let xml = XmlDocument::new()?;
    xml.LoadXml(&HSTRING::from(toast_xml(text)))?;
    let toast = ToastNotification::CreateToastNotification(&xml)?;
    toast.SetTag(&HSTRING::from(tag))?;
    toast.SetGroup(&HSTRING::from(GROUP))?;
    toast.Activated(&TypedEventHandler::<ToastNotification, IInspectable>::new(
        move |_, _| {
            on_click();
            Ok(())
        },
    ))?;
    let notifier = ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(app_id))?;
    if notifier.Setting()? != NotificationSetting::Enabled {
        return Err(E_ACCESSDENIED.into());
    }
    notifier.Show(&toast)?;
    SHOWN
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get_or_insert_with(HashMap::new)
        .insert(tag.to_string(), toast);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Windows reads the toast back as it was meant, whatever the text has in it. Nothing is shown.
    #[test]
    fn any_text_makes_a_toast_windows_can_read() {
        for text in [
            "A saved password needs a change",
            "a < b & \"c\" > 'd'",
            "one\u{1}two\nthree",
            "</text>",
        ] {
            let xml = XmlDocument::new().unwrap();
            xml.LoadXml(&HSTRING::from(toast_xml(text))).unwrap();
            let nodes = xml.GetElementsByTagName(&HSTRING::from("text")).unwrap();
            assert_eq!(nodes.Length().unwrap(), 1);
            let shown = nodes.Item(0).unwrap().InnerText().unwrap().to_string();
            let meant: String = text
                .chars()
                .map(|c| if c.is_control() { ' ' } else { c })
                .collect();
            assert_eq!(shown, meant);
            assert!(ToastNotification::CreateToastNotification(&xml).is_ok());
        }
    }

    /// An id no shortcut has: an error, so the caller says it another way.
    #[test]
    fn an_unknown_app_is_an_error() {
        assert!(show("com.sensyble.pass.no-such-app", "text", "test", || {}).is_err());
    }
}
