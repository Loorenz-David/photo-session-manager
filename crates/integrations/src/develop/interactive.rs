//! NE8 (book `10K` NS7, `10M` MC-ND10 §2, MC-ND15 §2, §6): interactive renders. Pixels never
//! cross the bridge as bytes: an unsaved change is rendered on the lane at purpose
//! `interactive`, kept in memory as a JPEG, announced by `DevelopRendered`, and served at
//! `psm-img://photo/<photo_id>/<render12>` (the address always contains its render key, so an
//! old image is never shown under an unchanged URL). Nothing is stored.
use super::DevelopRuntime;
use psm_core::{
    Error, Result,
    domain::develop::{Finished, FinishedPixels, LanePurpose, LaneRequest, Layer, LayerName},
    events::AppEvent,
    ports::{develop::DevelopLane, events::EventSink},
    services::develop::DevelopService,
};
use std::{
    collections::{HashMap, VecDeque},
    sync::{Arc, Mutex},
};

/// The custom URI scheme the window loads interactive images from.
pub const SCHEME: &str = "psm-img";
/// The newest images each window keeps (older ones answer 404).
pub const IMAGES_PER_WINDOW: usize = 8;
/// JPEG quality of an interactive image (the native preview files use 90; a drag's frames are
/// short-lived).
pub const JPEG_QUALITY: u8 = 85;

/// What `develop_interactive` answers at once, before the render.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InteractiveAddress {
    pub url: String,
    pub render12: String,
}

/// `psm-img://photo/<photo_id>/<render12>`.
pub fn image_url(photo_id: i64, render12: &str) -> String {
    format!("{SCHEME}://photo/{photo_id}/{render12}")
}

/// The photo and render key of an image address (`None` for anything else).
pub fn parse_url(url: &str) -> Option<(i64, String)> {
    let rest = url.strip_prefix(&format!("{SCHEME}://"))?;
    let rest = rest.split(['?', '#']).next().unwrap_or_default();
    let mut parts = rest.trim_end_matches('/').split('/');
    let (Some("photo"), Some(id), Some(key), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return None;
    };
    let id = id.parse::<i64>().ok()?;
    (key.len() == 12 && key.bytes().all(|b| b.is_ascii_hexdigit())).then(|| (id, key.to_owned()))
}

struct Cached {
    photo_id: i64,
    render12: String,
    jpeg: Arc<Vec<u8>>,
}

/// The in-memory images behind `psm-img://`, per window, the newest [`IMAGES_PER_WINDOW`] each.
#[derive(Default)]
pub struct ImageCache(Mutex<HashMap<String, VecDeque<Cached>>>);

impl ImageCache {
    /// Keeps `jpeg` as `window`'s image of `(photo_id, render12)` (the newest of that window);
    /// the window's oldest image goes when it holds more than [`IMAGES_PER_WINDOW`].
    pub fn put(&self, window: &str, photo_id: i64, render12: &str, jpeg: Vec<u8>) {
        let mut all = self.0.lock().unwrap_or_else(|p| p.into_inner());
        let images = all.entry(window.to_owned()).or_default();
        images.retain(|c| c.photo_id != photo_id || c.render12 != render12);
        images.push_back(Cached {
            photo_id,
            render12: render12.to_owned(),
            jpeg: Arc::new(jpeg),
        });
        while images.len() > IMAGES_PER_WINDOW {
            images.pop_front();
        }
    }

    /// `window`'s image of `(photo_id, render12)`, when it still holds it.
    pub fn get(&self, window: &str, photo_id: i64, render12: &str) -> Option<Arc<Vec<u8>>> {
        let all = self.0.lock().unwrap_or_else(|p| p.into_inner());
        all.get(window)?
            .iter()
            .find(|c| c.photo_id == photo_id && c.render12 == render12)
            .map(|c| c.jpeg.clone())
    }

    /// The image an address names, for `window` (`None`: answer 404).
    pub fn answer(&self, window: &str, url: &str) -> Option<Arc<Vec<u8>>> {
        let (photo_id, render12) = parse_url(url)?;
        self.get(window, photo_id, &render12)
    }
}

/// The engine's finished pixels as a JPEG (alpha dropped; 16-bit keeps its high byte).
pub fn encode_jpeg(finished: &Finished) -> Result<Vec<u8>> {
    let rgb: Vec<u8> = match &finished.pixels {
        FinishedPixels::Rgba8(values) => values
            .as_chunks::<4>()
            .0
            .iter()
            .flat_map(|p| [p[0], p[1], p[2]])
            .collect(),
        FinishedPixels::Rgba16(values) => values
            .as_chunks::<4>()
            .0
            .iter()
            .flat_map(|p| [(p[0] >> 8) as u8, (p[1] >> 8) as u8, (p[2] >> 8) as u8])
            .collect(),
    };
    if rgb.len() != finished.width as usize * finished.height as usize * 3 {
        return Err(Error::InvalidData(
            "finished pixels do not match their size".into(),
        ));
    }
    let mut jpeg = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, JPEG_QUALITY)
        .encode(
            &rgb,
            finished.width,
            finished.height,
            image::ExtendedColorType::Rgb8,
        )
        .map_err(|e| Error::InvalidData(e.to_string()))?;
    Ok(jpeg)
}

/// NE8 Task 3 (`develop_interactive`): the photo's recipe with the unsaved `changes` on top is
/// asked of the lane at purpose `interactive`; this returns at once with the address it will be
/// served at. When the render finishes and is still the photo's newest interactive request (the
/// lane drops a superseded one and discards a stale result, MC-ND15 §2), its JPEG goes into
/// `window`'s cache and `DevelopRendered` is emitted. A render that fails is logged and nothing
/// is announced. Nothing is stored.
pub fn request(
    runtime: &DevelopRuntime,
    service: &DevelopService,
    events: Arc<dyn EventSink>,
    window: &str,
    photo_id: i64,
    layer: LayerName,
    changes: &Layer,
) -> Result<InteractiveAddress> {
    let (spec, render12) = service.interactive_spec(photo_id, layer, changes)?;
    let url = image_url(photo_id, &render12);
    let cache = runtime.image_cache();
    let (window, key, address) = (window.to_owned(), render12.clone(), url.clone());
    runtime.request(LaneRequest::new(
        photo_id,
        LanePurpose::Interactive,
        spec,
        Box::new(move |result| {
            let jpeg = result.and_then(|finished| encode_jpeg(&finished));
            match jpeg {
                Ok(jpeg) => {
                    cache.put(&window, photo_id, &key, jpeg);
                    events.emit(AppEvent::DevelopRendered {
                        photo_id,
                        render12: key,
                        url: address,
                    });
                }
                Err(error) => tracing::warn!(photo_id, %error, "interactive render failed"),
            }
        }),
    ));
    Ok(InteractiveAddress { url, render12 })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(n: usize) -> String {
        format!("{n:012x}")
    }

    #[test]
    fn image_cache_put_then_get_answers_the_same_bytes() {
        let cache = ImageCache::default();
        cache.put("main", 7, &key(1), vec![1, 2, 3]);
        assert_eq!(
            cache.get("main", 7, &key(1)).as_deref(),
            Some(&vec![1, 2, 3])
        );
        assert_eq!(cache.get("main", 7, &key(2)), None);
        assert_eq!(cache.get("main", 8, &key(1)), None);
        assert_eq!(cache.get("other", 7, &key(1)), None);
    }

    #[test]
    fn image_cache_keeps_the_newest_eight_per_window() {
        let cache = ImageCache::default();
        for n in 1..=9 {
            cache.put("main", 1, &key(n), vec![n as u8]);
        }
        cache.put("second", 1, &key(1), vec![99]);
        assert_eq!(cache.get("main", 1, &key(1)), None);
        for n in 2..=9 {
            assert_eq!(
                cache.get("main", 1, &key(n)).as_deref(),
                Some(&vec![n as u8])
            );
        }
        assert_eq!(cache.get("second", 1, &key(1)).as_deref(), Some(&vec![99]));
    }

    #[test]
    fn image_cache_put_again_makes_the_image_newest() {
        let cache = ImageCache::default();
        for n in 1..=8 {
            cache.put("main", 1, &key(n), vec![n as u8]);
        }
        cache.put("main", 1, &key(1), vec![10]);
        cache.put("main", 1, &key(9), vec![9]);
        assert_eq!(cache.get("main", 1, &key(1)).as_deref(), Some(&vec![10]));
        assert_eq!(cache.get("main", 1, &key(2)), None);
    }
}
