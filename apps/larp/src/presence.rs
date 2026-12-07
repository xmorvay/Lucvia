use discord_rich_presence::{DiscordIpc, DiscordIpcClient, activity};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub(crate) fn start() {
    let Ok(id) = std::env::var("LUCVIA_DISCORD_APP_ID") else { return };
    let id = id.trim().to_owned();
    if id.parse::<u64>().ok().filter(|&value| value != 0).is_none() {
        tracing::warn!("Discord presence: LUCVIA_DISCORD_APP_ID must be a Discord application ID");
        return;
    }
    let started = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs() as i64;
    let _ = std::thread::Builder::new().name("lucvia-discord".to_owned()).spawn(move || {
        loop {
            let mut client = DiscordIpcClient::new(&id);
            if client.connect().is_ok() {
                while client
                    .set_activity(
                        activity::Activity::new()
                            .details("Playing with Lucvia")
                            .timestamps(activity::Timestamps::new().start(started)),
                    )
                    .is_ok()
                {
                    std::thread::sleep(Duration::from_secs(60));
                }
                let _ = client.close();
            }
            std::thread::sleep(Duration::from_secs(15));
        }
    });
}
