use gpui::{App, RenderImage};
use image::{Frame, imageops::FilterType};
use smallvec::SmallVec;
use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

use crate::renderers::math::RenderedGraphic;

struct BoundedImageCache {
    map: HashMap<PathBuf, Result<RenderedGraphic, String>>,
    order: VecDeque<PathBuf>,
    evicted: Vec<Arc<RenderImage>>,
    capacity: usize,
}

impl BoundedImageCache {
    fn new(capacity: usize) -> Self {
        Self {
            map: HashMap::new(),
            order: VecDeque::new(),
            evicted: Vec::new(),
            capacity,
        }
    }

    fn get(&self, key: &PathBuf) -> Option<Result<RenderedGraphic, String>> {
        self.map.get(key).cloned()
    }

    fn insert(&mut self, key: PathBuf, val: Result<RenderedGraphic, String>) {
        if !self.map.contains_key(&key) {
            if self.order.len() >= self.capacity
                && let Some(old_key) = self.order.pop_front()
                && let Some(Ok(old)) = self.map.remove(&old_key)
            {
                self.evicted.push(old.image);
            }
            self.order.push_back(key.clone());
        } else if let Some(Ok(old)) = self.map.get(&key) {
            self.evicted.push(old.image.clone());
        }
        self.map.insert(key, val);
    }
}

static IMAGE_CACHE: OnceLock<Mutex<BoundedImageCache>> = OnceLock::new();

fn cache() -> &'static Mutex<BoundedImageCache> {
    IMAGE_CACHE.get_or_init(|| Mutex::new(BoundedImageCache::new(12)))
}

pub fn drain_evicted() -> Vec<Arc<RenderImage>> {
    cache()
        .lock()
        .map(|mut g| std::mem::take(&mut g.evicted))
        .unwrap_or_default()
}

pub fn resolve_image_path(url: &str, doc_path: Option<&str>) -> Option<PathBuf> {
    let trimmed = url.trim();
    if trimmed.starts_with("http://") || trimmed.starts_with("https://") || trimmed.starts_with("data:") {
        return None;
    }
    let cleaned = trimmed.strip_prefix("file://").unwrap_or(trimmed);
    let p = Path::new(cleaned);
    if p.is_absolute() {
        Some(p.to_path_buf())
    } else if let Some(doc) = doc_path {
        Path::new(doc).parent().map(|dir| dir.join(p))
    } else {
        Some(p.to_path_buf())
    }
}

pub fn load_local_image(url: &str, doc_path: Option<&str>, cx: &App) -> Result<RenderedGraphic, String> {
    let path = resolve_image_path(url, doc_path)
        .ok_or_else(|| format!("External image URL: {}", url))?;

    if let Ok(guard) = cache().lock()
        && let Some(hit) = guard.get(&path)
    {
        return hit;
    }

    let result = load_local_image_uncached(&path, cx);
    if let Ok(mut guard) = cache().lock() {
        guard.insert(path, result.clone());
    }
    result
}

fn load_local_image_uncached(path: &Path, cx: &App) -> Result<RenderedGraphic, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("Cannot load image {}: {}", path.display(), e))?;
    if path.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("svg")) {
        let render_img = cx
            .svg_renderer()
            .render_single_frame(&bytes, 1.0)
            .map_err(|e| format!("SVG error: {}", e))?;
        let sz = render_img.size(0);
        return Ok(RenderedGraphic {
            image: render_img,
            logical_width: (sz.width.0 as f32) / 2.0,
            logical_height: (sz.height.0 as f32) / 2.0,
        });
    }

    let dyn_img = image::load_from_memory(&bytes)
        .map_err(|e| format!("Decode image failed: {}", e))?;
    let (orig_w, orig_h) = (dyn_img.width(), dyn_img.height());
    // Cap decoded raster at 1920px max edge so huge 4K/8K photos never spike memory.
    let mut rgba = if orig_w > 1920 || orig_h > 1920 {
        dyn_img.resize(1920, 1920, FilterType::Triangle).to_rgba8()
    } else {
        dyn_img.to_rgba8()
    };
    let (w, h) = rgba.dimensions();
    for pixel in rgba.chunks_exact_mut(4) {
        pixel.swap(0, 2);
    }

    let render_img = RenderImage::new(SmallVec::from_const([Frame::new(rgba)]));
    Ok(RenderedGraphic {
        image: Arc::new(render_img),
        logical_width: w as f32,
        logical_height: h as f32,
    })
}
