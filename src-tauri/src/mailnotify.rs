//! Desktop-Benachrichtigungen bei neuer Mail samt ihren Knöpfen „Gelesen“, „Archivieren“ und
//! „Löschen“. Ein Klick auf die Meldung selbst holt Briefkarsten nach vorn.
//!
//! Linux meldet Klicks über D-Bus, solange die Meldung besteht (auch im Benachrichtigungsverlauf);
//! ob Knöpfe erscheinen, entscheidet die Desktop-Umgebung. Windows meldet sie nur, solange die
//! Meldung auf dem Bildschirm steht: Im Info-Center bräuchte es dafür eine eigene COM-Klasse.
//! Läuft Briefkarsten nicht mehr, bewirken die Knöpfe nichts.

use crate::engine::{Changed, Notify};
use crate::{tray, AppState, Events};
use mail_core::MessageSummary;
use std::path::Path;
use tauri::{AppHandle, Manager};
use tauri_plugin_notification::{Action, ActionType, NotificationExt};

/// Kennung und Beschriftung der Knöpfe.
const BUTTONS: [(&str, &str); 3] = [("read", "Gelesen"), ("archive", "Archivieren"), ("delete", "Löschen")];
const TYPE: &str = "mail";

/// Die Mail, auf die sich eine Meldung bezieht.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Target {
    account_id: String,
    folder: String,
    id: String,
}

impl From<&MessageSummary> for Target {
    fn from(m: &MessageSummary) -> Self {
        Self { account_id: m.account_id.clone(), folder: m.folder.clone(), id: m.id.clone() }
    }
}

/// Knöpfe anmelden und auf Klicks hören (einmal beim Start).
pub fn setup(app: &AppHandle) {
    let buttons = BUTTONS.iter().map(|(id, title)| Action::builder(*id, *title).build()).collect();
    let _ = app.notification().register_action_types(vec![ActionType::builder(TYPE).actions(buttons).build()]);
    let handle = app.clone();
    let _ = app.notification().on_action(move |a| {
        let target = a.notification().and_then(|n| n.extra().get("mail")).and_then(|v| serde_json::from_value(v.clone()).ok());
        clicked(&handle, a.action_id(), target);
    });
}

/// Meldung zeigen. `image` ist das Absenderbild (PNG-Datei), `target` die Mail für die Knöpfe.
pub fn show(app: &AppHandle, title: &str, body: &str, image: Option<&Path>, target: Option<&Target>) -> Result<(), String> {
    // Unter Windows ein eigener Toast, weil das Plugin dort kein Bild weitergibt.
    #[cfg(windows)]
    if let Some(image) = image {
        if toast(app, title, body, image, target).is_ok() {
            return Ok(());
        }
    }
    let mut n = app.notification().builder().title(title).body(body);
    if let Some(image) = image {
        n = n.icon(image.display().to_string());
    }
    if let Some(t) = target {
        n = n.action_type_id(TYPE).extra("mail", t);
    }
    n.show().map_err(|e| e.to_string())
}

#[cfg(windows)]
fn toast(app: &AppHandle, title: &str, body: &str, image: &Path, target: Option<&Target>) -> Result<(), String> {
    use tauri_winrt_notification::{IconCrop, Toast};
    // Gleiche App-ID wie das Plugin: im installierten Programm der Identifier.
    let exe_dir = tauri::utils::platform::current_exe().ok().and_then(|e| e.parent().map(|p| p.display().to_string())).unwrap_or_default();
    let dev = exe_dir.ends_with(r"\target\debug") || exe_dir.ends_with(r"\target\release");
    let identifier = app.config().identifier.clone();
    let app_id = if dev { Toast::POWERSHELL_APP_ID } else { identifier.as_str() };
    let mut toast = Toast::new(app_id).title(title).text1(body).icon(image, IconCrop::Circular, "");
    if target.is_some() {
        for (id, label) in BUTTONS {
            toast = toast.add_button(label, id);
        }
    }
    let (handle, target) = (app.clone(), target.cloned());
    toast
        .on_activated(move |action| {
            clicked(&handle, action.as_deref().unwrap_or("tap"), target.clone());
            Ok(())
        })
        .show()
        .map_err(|e| e.to_string())
}

/// Klick auf einen Knopf oder die Meldung. Kommt aus einem Hintergrund-Thread.
fn clicked(app: &AppHandle, action: &str, target: Option<Target>) {
    let (Some(t), true) = (target, BUTTONS.iter().any(|(id, _)| *id == action)) else {
        let handle = app.clone();
        let _ = app.run_on_main_thread(move || tray::show_main(&handle));
        return;
    };
    let (app, action) = (app.clone(), action.to_string());
    tauri::async_runtime::spawn(async move {
        let events = Events(app.clone());
        let result = match app.state::<AppState>().engine() {
            Ok(engine) => match action.as_str() {
                "read" => engine.set_seen(&t.account_id, &t.folder, &t.id, true).await,
                "archive" => engine.archive(&t.account_id, &t.folder, &t.id).await.map(|_| ()),
                _ => engine.delete(&t.account_id, &t.folder, &t.id).await.map(|_| ()),
            },
            Err(e) => Err(e),
        };
        match result {
            Ok(()) => {
                events.changed(Changed { account_id: t.account_id.clone(), folder: Some(t.folder) });
                events.changed(Changed { account_id: t.account_id, folder: None });
                // Ohne Oberfläche zählt das Tray-Symbol selbst mit.
                if app.get_webview_window("main").is_none() {
                    tray::one_read(&app);
                }
            }
            Err(e) => {
                events.error(&t.account_id, &e);
                let _ = show(&app, "Das hat nicht geklappt", &e, None, None);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mail_kommt_aus_der_meldung_zurueck() {
        let t = Target { account_id: "a1".into(), folder: "INBOX/Ä".into(), id: "7".into() };
        let v = serde_json::to_value(&t).unwrap();
        assert_eq!(serde_json::from_value::<Target>(v).unwrap(), t);
    }
}
