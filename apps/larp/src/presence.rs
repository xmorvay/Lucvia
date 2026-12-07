use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender, TryRecvError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use discord_rich_presence::{DiscordIpc, DiscordIpcClient, activity};

use crate::Console;

pub(crate) struct Presence {
    stop: Sender<()>,
    finished: Receiver<()>,
}

impl Drop for Presence {
    fn drop(&mut self) {
        let _ = self.stop.send(());
        let _ = self.finished.recv_timeout(Duration::from_millis(150));
    }
}

pub(crate) fn start(console: Console) -> Option<Presence> {
    let id = std::env::var("LUCVIA_DISCORD_APP_ID").ok()?;
    if id.trim().is_empty() {
        return None;
    }
    let Some(id) = application_id(&id) else {
        tracing::warn!("discord presence: invalid LUCVIA_DISCORD_APP_ID");
        return None;
    };
    let asset = std::env::var("LUCVIA_DISCORD_ASSET").unwrap_or_default();
    let started = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64;
    let state = match console {
        Console::SeriesS => "Series S profile | Direct3D 12",
        Console::SeriesX => "Series X profile | Direct3D 12",
    };
    let mut presence = activity::Activity::new()
        .activity_type(activity::ActivityType::Playing)
        .details("Playing with Lucvia")
        .state(state)
        .timestamps(activity::Timestamps::new().start(started));
    if !asset.trim().is_empty() {
        presence = presence.assets(
            activity::Assets::new()
                .large_image(asset.trim().to_ascii_lowercase())
                .large_text("Lucvia"),
        );
    }

    let id = id.to_string();
    let (stop, stopping) = mpsc::channel();
    let (done, finished) = mpsc::channel();
    std::thread::Builder::new()
        .name("lucvia-discord".to_owned())
        .spawn(move || {
            let _done = done;
            while stopping.try_recv() == Err(TryRecvError::Empty) {
                let mut client = DiscordIpcClient::new(&id);
                if client.connect().is_ok() {
                    while client
                        .set_activity(presence.clone())
                        .and_then(|()| client.recv())
                        .is_ok()
                    {
                        if stopping.recv_timeout(Duration::from_secs(30))
                            != Err(RecvTimeoutError::Timeout)
                        {
                            let _ = client.clear_activity();
                            return;
                        }
                    }
                }
                drop(client);
                if stopping.recv_timeout(Duration::from_secs(5)) != Err(RecvTimeoutError::Timeout) {
                    return;
                }
            }
        })
        .ok()?;
    Some(Presence { stop, finished })
}

fn application_id(value: &str) -> Option<u64> {
    let value = value.trim();
    if !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    value.parse().ok().filter(|&id| id != 0)
}

#[cfg(test)]
mod tests {
    use super::application_id;

    #[test]
    fn parses_only_nonzero_decimal_application_ids() {
        assert_eq!(
            application_id(" 123456789012345678 \t"),
            Some(123456789012345678)
        );
        for malformed in ["", "0", "+1", "-1", "app", "1 2", "18446744073709551616"] {
            assert_eq!(application_id(malformed), None);
        }
    }
}
