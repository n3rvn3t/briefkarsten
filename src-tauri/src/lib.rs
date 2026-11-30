mod demo;

use mail_core::{Address, Folder, MessageSummary};
use serde::Serialize;

#[derive(Serialize)]
struct SummaryWithAvatar {
    #[serde(flatten)]
    summary: MessageSummary,
    avatar: avatar::Avatar,
}

impl From<MessageSummary> for SummaryWithAvatar {
    fn from(summary: MessageSummary) -> Self {
        let avatar = avatar::avatar_for(summary.from.name.as_deref(), &summary.from.email);
        Self { summary, avatar }
    }
}

/// Nachricht für den Lesebereich, Kopfdaten inklusive Avatar.
#[derive(Serialize)]
struct MessageView {
    summary: SummaryWithAvatar,
    to: Vec<Address>,
    cc: Vec<Address>,
    text_body: Option<String>,
    html_body: Option<String>,
}

#[tauri::command]
fn list_folders() -> Vec<Folder> {
    demo::folders()
}

#[tauri::command]
fn list_messages(folder: String) -> Vec<SummaryWithAvatar> {
    demo::messages(&folder).into_iter().map(Into::into).collect()
}

#[tauri::command]
fn get_message(folder: String, id: String) -> Result<MessageView, String> {
    let m = demo::message(&folder, &id).ok_or("Nachricht nicht gefunden")?;
    Ok(MessageView { summary: m.summary.into(), to: m.to, cc: m.cc, text_body: m.text_body, html_body: m.html_body })
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![list_folders, list_messages, get_message])
        .run(tauri::generate_context!())
        .expect("Mailwerk konnte nicht gestartet werden");
}
