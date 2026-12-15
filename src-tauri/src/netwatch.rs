//! Wecken nach Ruhezustand und bei Rückkehr des Netzes.
//!
//! - Ruhezustand: Eine Schleife schläft 15 Sekunden und vergleicht danach die Uhrzeit. Ist
//!   deutlich mehr Zeit vergangen, lag der Rechner im Ruhezustand (die Wartezeit läuft dort
//!   nicht weiter, die Uhr schon). Das funktioniert unter Linux und Windows gleich und braucht
//!   weder logind noch Energie-Ereignisse.
//! - Netz zurück: Solange ein Konto als offline gilt, wird alle 30 Sekunden geprüft, ob sein
//!   Server per TCP erreichbar ist (ohne Anmeldung). Sobald das klappt, wird sofort abgeglichen.
//!
//! In beiden Fällen bekommen die IDLE-Verbindungen ein Wecksignal, bauen sich neu auf und
//! beginnen ihre Wartezeit nach Fehlern wieder von vorn.

use crate::engine::{Engine, Notify};
use mail_core::IncomingConfig;
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime};
use tokio::sync::watch;

const TICK: Duration = Duration::from_secs(15);
/// Ab so viel zusätzlicher Zeit zwischen zwei Takten gilt der Rechner als aufgewacht.
const SLEPT: Duration = Duration::from_secs(45);
/// Abstand zwischen zwei Prüfungen, ob der Server eines Offline-Kontos wieder erreichbar ist.
const PROBE_EVERY: Duration = Duration::from_secs(30);
/// Nach einem Abgleich, den die Prüfung ausgelöst hat, so lange warten, bevor es erneut
/// versucht wird (falls der Server zwar erreichbar ist, der Abgleich aber trotzdem scheitert).
const PROBE_PAUSE: Duration = Duration::from_secs(120);

fn wake_sender() -> &'static watch::Sender<u64> {
    static WAKE: OnceLock<watch::Sender<u64>> = OnceLock::new();
    WAKE.get_or_init(|| watch::channel(0).0)
}

fn offline_set() -> &'static Mutex<HashSet<String>> {
    static OFFLINE: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();
    OFFLINE.get_or_init(Default::default)
}

/// Empfänger für das Wecksignal (IDLE-Schleifen).
pub fn subscribe() -> watch::Receiver<u64> {
    wake_sender().subscribe()
}

/// Alle IDLE-Schleifen wecken: Verbindung neu aufbauen, Wartezeit zurücksetzen.
pub fn wake() {
    wake_sender().send_modify(|n| *n = n.wrapping_add(1));
}

/// Wartet `d` oder bis zum nächsten Wecksignal, was zuerst kommt.
pub async fn sleep_or_wake(rx: &mut watch::Receiver<u64>, d: Duration) {
    tokio::select! {
        _ = tokio::time::sleep(d) => {}
        _ = rx.changed() => {}
    }
}

/// Merkt sich, ob ein Konto gerade offline ist (aus den Fehlerarten, siehe `engine::status`).
pub fn set_offline(account_id: &str, offline: bool) {
    let mut set = offline_set().lock().unwrap();
    if offline {
        set.insert(account_id.to_string());
    } else {
        set.remove(account_id);
    }
}

fn offline_accounts() -> Vec<String> {
    offline_set().lock().unwrap().iter().cloned().collect()
}

/// Ist der Server per TCP erreichbar? Nur ein Verbindungsaufbau, keine Anmeldung.
async fn reachable(host: &str, port: u16) -> bool {
    matches!(
        tokio::time::timeout(Duration::from_secs(5), tokio::net::TcpStream::connect((host, port))).await,
        Ok(Ok(_))
    )
}

/// Startet die Wach-Schleife.
pub fn spawn<N: Notify + 'static>(engine: Arc<Engine>, notify: N) {
    tauri::async_runtime::spawn(async move {
        let mut last = SystemTime::now();
        let mut last_probe = Instant::now();
        let mut paused: HashMap<String, Instant> = HashMap::new();
        loop {
            tokio::time::sleep(TICK).await;
            let now = SystemTime::now();
            let gap = now.duration_since(last).unwrap_or_default();
            last = now;
            if gap > TICK + SLEPT {
                // Aufgewacht: IDLE neu aufbauen und alles sofort abgleichen.
                paused.clear();
                wake();
                engine.sync_all(&notify).await;
                last = SystemTime::now();
                continue;
            }
            if last_probe.elapsed() < PROBE_EVERY {
                continue;
            }
            last_probe = Instant::now();
            let offline = offline_accounts();
            paused.retain(|_, t| t.elapsed() < PROBE_PAUSE);
            for id in offline {
                if paused.contains_key(&id) {
                    continue;
                }
                let Some(account) = engine.accounts().into_iter().find(|a| a.id == id) else {
                    set_offline(&id, false);
                    continue;
                };
                let server = match &account.incoming {
                    IncomingConfig::Imap(s) => s.clone(),
                    IncomingConfig::Pop3 { server, .. } => server.clone(),
                };
                if reachable(server.host.trim(), server.port).await {
                    paused.insert(id.clone(), Instant::now());
                    wake();
                    if let Err(e) = engine.sync_account(&id, &notify).await {
                        notify.error(&id, &e);
                    }
                }
            }
        }
    });
}
