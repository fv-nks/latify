//! What Spotify tells about an artist: the wide picture of their page, the
//! gallery, the biography and where they are heard most. It comes in the same
//! answer as the popular songs' play counts, so it costs no request of its own.

use crate::api::models::Image;

/// A city and how many people listened there in the last 28 days.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct City {
    pub name: String,
    pub listeners: u64,
}

/// An artist's page elsewhere on the web.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WebLink {
    pub name: String,
    pub url: String,
}

/// Everything the "about" views show. Whatever Spotify leaves out, or sends
/// in a shape this app does not know, is simply empty.
#[derive(Clone, Debug, Default)]
pub struct ArtistAbout {
    pub verified: bool,
    pub biography: String,
    /// The wide picture across the top of the artist's page, in every size.
    pub header: Vec<Image>,
    /// The artist's pictures, each in every size: the gallery first.
    pub photos: Vec<Vec<Image>>,
    pub followers: Option<u64>,
    pub monthly_listeners: Option<u64>,
    /// The artist's place among the most heard in the world.
    pub world_rank: Option<u64>,
    pub cities: Vec<City>,
    pub links: Vec<WebLink>,
}

impl ArtistAbout {
    /// Reads the `artistUnion` of a `queryArtistOverview` answer.
    pub fn from_overview(artist: &serde_json::Value) -> Option<Self> {
        let header = ["/visuals/headerImage/sources", "/headerImage/data/sources"]
            .into_iter()
            .map(|at| sources(artist.pointer(at)))
            .find(|found| !found.is_empty())
            .unwrap_or_default();
        let mut photos: Vec<Vec<Image>> = items(artist, "/visuals/gallery/items")
            .map(|item| sources(item.get("sources")))
            .collect();
        photos.push(header.clone());
        photos.push(sources(artist.pointer("/visuals/avatarImage/sources")));
        let mut seen = std::collections::HashSet::new();
        photos.retain(|photo| {
            photo
                .first()
                .is_some_and(|image| seen.insert(image.url.clone()))
        });
        let stat = |name: &str| {
            artist
                .pointer(&format!("/stats/{name}"))
                .and_then(crate::session_reads::pathfinder_count)
                .filter(|count| *count > 0)
        };
        let flag = |at: &str| artist.pointer(at).and_then(|value| value.as_bool()) == Some(true);
        let about = Self {
            verified: flag("/profile/verified")
                || flag("/onPlatformReputationTrait/verification/isVerified"),
            biography: artist
                .pointer("/profile/biography/text")
                .and_then(|text| text.as_str())
                .map(biography)
                .unwrap_or_default(),
            header,
            photos,
            followers: stat("followers"),
            monthly_listeners: stat("monthlyListeners"),
            world_rank: stat("worldRank"),
            cities: items(artist, "/stats/topCities/items")
                .filter_map(city)
                .collect(),
            links: items(artist, "/profile/externalLinks/items")
                .filter_map(web_link)
                .collect(),
        };
        about.tells_something().then_some(about)
    }

    /// Whether there is more to show than the page already has: listeners
    /// alone are under the artist's name.
    fn tells_something(&self) -> bool {
        !self.photos.is_empty()
            || !self.biography.is_empty()
            || !self.cities.is_empty()
            || !self.links.is_empty()
    }
}

fn items<'a>(
    artist: &'a serde_json::Value,
    at: &str,
) -> impl Iterator<Item = &'a serde_json::Value> + use<'a> {
    artist
        .pointer(at)
        .and_then(|items| items.as_array())
        .map(Vec::as_slice)
        .unwrap_or_default()
        .iter()
}

/// A picture's sizes. Spotify gives some of them as the most they can be.
fn sources(sources: Option<&serde_json::Value>) -> Vec<Image> {
    let side = |image: &serde_json::Value, names: [&str; 2]| {
        names
            .iter()
            .find_map(|name| image.get(name)?.as_u64())
            .and_then(|side| u32::try_from(side).ok())
            .filter(|side| *side > 0)
    };
    sources
        .and_then(|sources| sources.as_array())
        .map(Vec::as_slice)
        .unwrap_or_default()
        .iter()
        .filter_map(|image| {
            let url = image.get("url")?.as_str()?;
            url.starts_with("https://").then(|| Image {
                url: url.to_string(),
                width: side(image, ["width", "maxWidth"]),
                height: side(image, ["height", "maxHeight"]),
            })
        })
        .collect()
}

fn city(item: &serde_json::Value) -> Option<City> {
    let text = |name: &str| {
        item.get(name)
            .and_then(|text| text.as_str())
            .map(str::trim)
            .filter(|text| !text.is_empty())
    };
    let name = text("city")?;
    Some(City {
        name: match text("country") {
            Some(country) => format!("{name}, {country}"),
            None => name.to_string(),
        },
        listeners: crate::session_reads::pathfinder_count(item.get("numberOfListeners")?)?,
    })
}

fn web_link(item: &serde_json::Value) -> Option<WebLink> {
    let url = item.get("url")?.as_str()?;
    if !url.starts_with("https://") && !url.starts_with("http://") {
        return None;
    }
    let name = item.get("name").and_then(|name| name.as_str());
    let name = match name.unwrap_or_default().to_ascii_uppercase().as_str() {
        "INSTAGRAM" => "Instagram".to_string(),
        "FACEBOOK" => "Facebook".to_string(),
        "TWITTER" | "X" => "X".to_string(),
        "WIKIPEDIA" => "Wikipedia".to_string(),
        "YOUTUBE" => "YouTube".to_string(),
        "SOUNDCLOUD" => "SoundCloud".to_string(),
        "" => url.split('/').nth(2)?.to_string(),
        _ => name.unwrap_or_default().to_string(),
    };
    Some(WebLink {
        name,
        url: url.to_string(),
    })
}

/// Plain paragraphs out of the HTML a biography comes in.
fn biography(html: &str) -> String {
    let mut text = html.replace("\r\n", "\n").replace("&nbsp;", " ");
    for end in ["<br>", "<br/>", "<br />", "</p>"] {
        text = text.replace(end, "\n");
    }
    crate::util::strip_html(&text)
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("\n\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture(name: &str, side: u32) -> serde_json::Value {
        serde_json::json!({"sources": [
            {"url": format!("https://i.scdn.co/image/{name}"), "width": side, "height": side}
        ]})
    }

    #[test]
    fn an_overview_gives_pictures_words_and_places() {
        let about = ArtistAbout::from_overview(&serde_json::json!({
            "profile": {
                "verified": true,
                "biography": {"text": "Uno &amp; <a href=\"spotify:artist:x\">Dos</a>.<br><br>Tres."},
                "externalLinks": {"items": [
                    {"name": "INSTAGRAM", "url": "https://instagram.com/a"},
                    {"name": "RARE", "url": "javascript:alert(1)"}
                ]}
            },
            "visuals": {
                "gallery": {"items": [picture("one", 640), picture("two", 640), picture("one", 640)]},
                "avatarImage": picture("two", 640),
                "headerImage": picture("wide", 2660)
            },
            "stats": {
                "followers": 52, "monthlyListeners": "8123", "worldRank": 0,
                "topCities": {"items": [
                    {"city": "Santiago", "country": "CL", "numberOfListeners": 900},
                    {"country": "CL", "numberOfListeners": 1}
                ]}
            }
        }))
        .unwrap();
        assert!(about.verified);
        assert_eq!(about.biography, "Uno & Dos.\n\nTres.");
        assert_eq!(about.header[0].width, Some(2660));
        let photos: Vec<_> = about
            .photos
            .iter()
            .map(|photo| &photo[0].url[24..])
            .collect();
        assert_eq!(photos, ["one", "two", "wide"], "each picture once");
        assert_eq!(about.followers, Some(52));
        assert_eq!(about.monthly_listeners, Some(8123));
        assert_eq!(about.world_rank, None, "zero means unranked");
        assert_eq!(about.cities.len(), 1);
        assert_eq!(about.cities[0].name, "Santiago, CL");
        assert_eq!(about.links.len(), 1, "only web pages are opened");
        assert_eq!(about.links[0].name, "Instagram");
    }

    #[test]
    fn the_newer_header_shape_is_read_too() {
        let about = ArtistAbout::from_overview(&serde_json::json!({
            "headerImage": {"data": {"sources": [
                {"url": "https://i.scdn.co/image/w", "maxWidth": 2660, "maxHeight": 1140}
            ]}},
            "visuals": {"headerImage": null, "gallery": null}
        }))
        .unwrap();
        assert_eq!(about.header[0].height, Some(1140));
    }

    #[test]
    fn an_artist_without_anything_to_tell_shows_nothing() {
        for empty in [
            serde_json::json!({}),
            serde_json::json!({"profile": {"biography": null}, "visuals": null}),
            serde_json::json!({"profile": {"biography": {"text": " "}}, "stats": {"followers": 3}}),
        ] {
            assert!(ArtistAbout::from_overview(&empty).is_none());
        }
    }
}
