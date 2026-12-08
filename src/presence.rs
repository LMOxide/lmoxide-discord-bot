//! The bot's Discord status: "Playing LMOxide v<version>", the game server's version from
//! `/v1/version` (the API's while the game server doesn't answer), refreshed every few minutes
//! so an upgraded server shows without restarting the bot.

use std::time::Duration;

use poise::serenity_prelude as serenity;

use crate::Data;

/// How often the version is asked for again.
const REFRESH: Duration = Duration::from_secs(5 * 60);

/// The status text for a server version.
fn text(version: Option<&str>) -> String {
    match version.map(str::trim).filter(|v| !v.is_empty()) {
        Some(v) => format!("LMOxide v{}", v.trim_start_matches('v')),
        None => "LMOxide".to_string(),
    }
}

/// Sets the status now and keeps it up to date (once per process).
pub fn start(ctx: serenity::Context, data: Data) {
    tokio::spawn(async move {
        let mut shown: Option<String> = None;
        loop {
            let version = match data.api.version().await {
                Ok(v) => Some(v.game_server.map_or(v.api.version, |g| g.version)),
                Err(e) => {
                    tracing::debug!("status: server version unknown: {e:#}");
                    None
                }
            };
            // an unreachable API keeps the last version shown
            let status = match (&version, &shown) {
                (None, Some(old)) => old.clone(),
                _ => text(version.as_deref()),
            };
            if shown.as_deref() != Some(status.as_str()) {
                tracing::info!(%status, "status");
                ctx.set_activity(Some(serenity::ActivityData::playing(status.clone())));
                shown = Some(status);
            }
            tokio::time::sleep(REFRESH).await;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_text() {
        assert_eq!(text(Some("0.1.9")), "LMOxide v0.1.9");
        assert_eq!(text(Some("v0.1.9")), "LMOxide v0.1.9");
        assert_eq!(text(Some(" ")), "LMOxide");
        assert_eq!(text(None), "LMOxide");
    }
}
