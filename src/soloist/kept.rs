//! The playback settings Spotify keeps on its servers for each Connect device.
//!
//! Since December 2026 Soloist obeys these over the keys in its prefs file: a
//! device whose stored quality is "automatic" plays Vorbis 160 whatever the
//! prefs ask for. The Spotify app writes them from a device's quality menu;
//! this writes the same two values for our own Soloist, and reads them back.

use librespot_core::Session;
use serde_json::{Value, json};

use super::quality::Prefs;

const SERVICE: &str = "/playback-settings/spotify.playbacksettings.PlaybackSettingsService";
/// Spotify's `AudioQuality`, in order. A lossless choice is stored as the last
/// one named here, as the Spotify app stores it.
const QUALITIES: [&str; 7] = [
    "DEFAULT",
    "LOW",
    "NORMAL",
    "HIGH",
    "VERY_HIGH",
    "HIFI",
    "HIFI_24",
];

/// What Spotify holds for one device, as far as it said.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Kept {
    pub quality: Option<u8>,
    pub normalize: Option<bool>,
}

impl Kept {
    /// What `prefs` asks Spotify to hold. Spotify's default quality is stored
    /// as "automatic", which is what it means there.
    fn wanted(prefs: &Prefs) -> Self {
        let quality = match prefs.quality {
            Some(5) => 6,
            Some(level @ 2..=4) => level,
            _ => 0,
        };
        Self {
            quality: Some(quality),
            normalize: Some(prefs.normalize),
        }
    }

    /// Answers leave out a field that holds its zero value, and name enums or
    /// number them, so both spellings read the same.
    fn read(body: &Value) -> Option<Self> {
        let of = |value: &Value, snake: &str, camel: &str| {
            value.get(snake).or_else(|| value.get(camel)).cloned()
        };
        let device = of(body, "device_settings", "deviceSettings")?
            .as_array()?
            .first()?
            .clone();
        let quality = match of(&device, "audio_quality", "audioQuality") {
            None | Some(Value::Null) => Some(0),
            Some(Value::String(name)) => QUALITIES
                .iter()
                .position(|quality| *quality == name)
                .and_then(|level| u8::try_from(level).ok()),
            Some(level) => level.as_u64().and_then(|level| u8::try_from(level).ok()),
        };
        Some(Self {
            quality,
            normalize: Some(
                device
                    .get("normalize")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
            ),
        })
    }

    pub fn name(self) -> &'static str {
        self.quality
            .and_then(|level| QUALITIES.get(usize::from(level)))
            .copied()
            .unwrap_or("?")
    }
}

/// Makes Spotify hold `prefs` for this device, and returns what it holds then.
/// Nothing is written when it holds them already.
pub async fn keep(
    session: &Session,
    http: &reqwest::Client,
    device: &str,
    prefs: &Prefs,
) -> anyhow::Result<Kept> {
    let service = Service::open(session, http).await?;
    let wanted = Kept::wanted(prefs);
    let before = service.read(device).await;
    if let Ok(Some(kept)) = &before
        && *kept == wanted
    {
        return Ok(*kept);
    }
    if let Ok(Some(kept)) = &before {
        log::info!("Spotify held {} for this Soloist", kept.name());
    }
    service
        .call("WriteDeviceValue", &write_body(device, &wanted))
        .await?;
    match service.read(device).await {
        Ok(Some(kept)) if kept.quality == wanted.quality => Ok(kept),
        Ok(Some(kept)) => anyhow::bail!("Spotify kept {} instead", kept.name()),
        // Accepted, and only the check failed: the next start checks again.
        Ok(None) | Err(_) => Ok(Kept::default()),
    }
}

fn write_body(device: &str, wanted: &Kept) -> Value {
    json!({
        "device_descriptor": {"device_id": device},
        "field": [
            {"id": "AUDIO_QUALITY", "value": {"int_value": wanted.quality.unwrap_or(0)}},
            {"id": "NORMALIZE", "value": {"bool_value": wanted.normalize.unwrap_or(true)}},
        ],
    })
}

struct Service<'a> {
    http: &'a reqwest::Client,
    base: String,
    bearer: String,
    client_token: String,
}

impl<'a> Service<'a> {
    async fn open(session: &Session, http: &'a reqwest::Client) -> anyhow::Result<Self> {
        Ok(Self {
            http,
            base: session.spclient().base_url().await?,
            bearer: session.login5().auth_token().await?.access_token,
            client_token: session.spclient().client_token().await?,
        })
    }

    /// Not through `SpClient`: the query it adds to every address makes this
    /// service answer 404, and it repeats writes.
    async fn call(&self, method: &str, body: &Value) -> anyhow::Result<String> {
        let response = self
            .http
            .post(format!("{}{SERVICE}/{method}", self.base))
            .bearer_auth(&self.bearer)
            .header("client-token", &self.client_token)
            .header("accept", "application/json")
            .json(body)
            .send()
            .await
            .map_err(reqwest::Error::without_url)?;
        let status = response.status();
        anyhow::ensure!(status.is_success(), "{method}: HTTP {}", status.as_u16());
        Ok(response.text().await.map_err(reqwest::Error::without_url)?)
    }

    async fn read(&self, device: &str) -> anyhow::Result<Option<Kept>> {
        let body = json!({"devices": [{
            "device_descriptor": {"device_id": device},
            "device_capabilities": {"supported_audio_quality": "HIFI_24"},
        }]});
        let answer = self.call("GetDeviceSettings", &body).await?;
        Ok(serde_json::from_str(&answer)
            .ok()
            .as_ref()
            .and_then(Kept::read))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn prefs(quality: Option<u8>, normalize: bool) -> Prefs {
        Prefs { quality, normalize }
    }

    #[test]
    fn a_chosen_quality_becomes_spotifys_own_level() {
        let levels = [None, Some(2), Some(3), Some(4), Some(5), Some(9)]
            .map(|quality| Kept::wanted(&prefs(quality, true)).quality);
        assert_eq!(levels, [0, 2, 3, 4, 6, 0].map(Some));
        assert_eq!(Kept::wanted(&prefs(Some(5), true)).name(), "HIFI_24");
        assert_eq!(Kept::wanted(&prefs(None, true)).name(), "DEFAULT");
    }

    #[test]
    fn the_write_names_the_device_and_both_settings() {
        let body = write_body("soloist", &Kept::wanted(&prefs(Some(4), false)));
        assert_eq!(body["device_descriptor"]["device_id"], "soloist");
        assert_eq!(body["field"][0]["id"], "AUDIO_QUALITY");
        assert_eq!(body["field"][0]["value"]["int_value"], 4);
        assert_eq!(body["field"][1]["id"], "NORMALIZE");
        assert_eq!(body["field"][1]["value"]["bool_value"], false);
    }

    #[test]
    fn an_answer_reads_by_name_or_number_and_a_missing_field_is_its_zero() {
        let read = |device: Value| Kept::read(&json!({ "deviceSettings": [device] }));
        let kept = |quality, normalize| {
            Some(Kept {
                quality: Some(quality),
                normalize: Some(normalize),
            })
        };
        assert_eq!(
            read(json!({"audioQuality": "HIFI_24", "normalize": true})),
            kept(6, true)
        );
        assert_eq!(read(json!({"audioQuality": 4})), kept(4, false));
        assert_eq!(read(json!({})), kept(0, false));
        assert_eq!(
            Kept::read(&json!({"device_settings": [{"audio_quality": "VERY_HIGH"}]})),
            kept(4, false)
        );
        assert_eq!(Kept::read(&json!({})), None);
        // A level this version does not know is not mistaken for another.
        assert_eq!(
            read(json!({"audioQuality": "PETREL"})).unwrap().quality,
            None
        );
    }
}
