use gpui::{App, DevicePixels, RenderImage, Size, SvgSize};
use mermaid_rs_renderer::{
    LayoutConfig, Theme as MermaidTheme, compute_layout, parse_mermaid, render_svg,
};
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex, OnceLock};

use crate::renderers::math::RenderedGraphic;

#[derive(Hash, Eq, PartialEq, Clone)]
struct MermaidCacheKey {
    source: String,
    is_dark: bool,
    accent_hex: String,
}

struct BoundedMermaidCache {
    map: HashMap<MermaidCacheKey, Result<RenderedGraphic, String>>,
    order: VecDeque<MermaidCacheKey>,
    evicted: Vec<Arc<RenderImage>>,
    capacity: usize,
}

impl BoundedMermaidCache {
    fn new(capacity: usize) -> Self {
        Self {
            map: HashMap::new(),
            order: VecDeque::new(),
            evicted: Vec::new(),
            capacity,
        }
    }

    fn get(&self, key: &MermaidCacheKey) -> Option<Result<RenderedGraphic, String>> {
        self.map.get(key).cloned()
    }

    fn insert(&mut self, key: MermaidCacheKey, val: Result<RenderedGraphic, String>) {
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

    fn clear_all(&mut self) -> Vec<Arc<RenderImage>> {
        let mut imgs = std::mem::take(&mut self.evicted);
        for (_, entry) in self.map.drain() {
            if let Ok(g) = entry {
                imgs.push(g.image);
            }
        }
        self.order.clear();
        imgs
    }
}

static MERMAID_CACHE: OnceLock<Mutex<BoundedMermaidCache>> = OnceLock::new();

fn cache() -> &'static Mutex<BoundedMermaidCache> {
    MERMAID_CACHE.get_or_init(|| Mutex::new(BoundedMermaidCache::new(8)))
}

pub fn drain_evicted() -> Vec<Arc<RenderImage>> {
    cache()
        .lock()
        .map(|mut g| std::mem::take(&mut g.evicted))
        .unwrap_or_default()
}

pub fn clear_cache() -> Vec<Arc<RenderImage>> {
    cache()
        .lock()
        .map(|mut g| g.clear_all())
        .unwrap_or_default()
}

/// Renders Mermaid source purely in Rust to SVG, then rasterizes via GPUI's built-in `SvgRenderer`
/// with a bounded pixel budget so diagrams stay crisp on Retina without multi-MB pixmap bloat.
#[allow(clippy::too_many_arguments)]
pub fn render_mermaid(
    source: &str,
    is_dark: bool,
    accent_hex: &str,
    bg_hex: &str,
    surface_hex: &str,
    text_hex: &str,
    border_hex: &str,
    cx: &App,
) -> Result<RenderedGraphic, String> {
    let trimmed = source.trim();
    if trimmed.is_empty() {
        return Err("Empty Mermaid diagram".to_string());
    }

    let key = MermaidCacheKey {
        source: trimmed.to_string(),
        is_dark,
        accent_hex: accent_hex.to_string(),
    };

    if let Ok(guard) = cache().lock()
        && let Some(hit) = guard.get(&key)
    {
        return hit;
    }

    let result = render_mermaid_uncached(
        trimmed,
        is_dark,
        accent_hex,
        bg_hex,
        surface_hex,
        text_hex,
        border_hex,
        cx,
    );

    if let Ok(mut guard) = cache().lock() {
        guard.insert(key, result.clone());
    }

    result
}

#[allow(clippy::too_many_arguments)]
fn render_mermaid_uncached(
    source: &str,
    _is_dark: bool,
    accent_hex: &str,
    bg_hex: &str,
    surface_hex: &str,
    text_hex: &str,
    border_hex: &str,
    cx: &App,
) -> Result<RenderedGraphic, String> {
    let parsed = parse_mermaid(source).map_err(|e| format!("Mermaid parse error: {}", e))?;
    let mut theme = MermaidTheme::modern();
    theme.background = bg_hex.to_string();
    theme.primary_color = surface_hex.to_string();
    theme.primary_border_color = accent_hex.to_string();
    theme.primary_text_color = text_hex.to_string();
    theme.line_color = border_hex.to_string();
    theme.text_color = text_hex.to_string();

    let config = LayoutConfig::default();
    let layout = compute_layout(&parsed.graph, &theme, &config);
    let svg = render_svg(&layout, &theme, &config);

    // Keep rasterized bitmap crisp (~1.5x Retina) while bounding max dimensions to <= 1280x820 px
    // (cuts per-diagram RAM from ~3.9 MB down to ~450-850 KB).
    let logical_w = layout.width.max(40.0);
    let logical_h = layout.height.max(24.0);
    let max_scale_w = 1280.0 / logical_w;
    let max_scale_h = 820.0 / logical_h;
    let raster_scale = 1.5_f32.min(max_scale_w).min(max_scale_h).max(0.5);
    let target_w = ((logical_w * raster_scale).round() as i32).max(40);
    let target_h = ((logical_h * raster_scale).round() as i32).max(24);

    let parsed_svg = cx
        .svg_renderer()
        .parse_svg(svg.as_bytes())
        .map_err(|e| format!("SVG parse error: {}", e))?;
    let render_img: Arc<RenderImage> = cx
        .svg_renderer()
        .render_parsed(
            &parsed_svg,
            SvgSize::Size(Size {
                width: DevicePixels(target_w),
                height: DevicePixels(target_h),
            }),
        )
        .map_err(|e| format!("SVG raster error: {}", e))?;

    let size_px = render_img.size(0);
    let aspect = if size_px.width.0 > 0 {
        (size_px.height.0 as f32) / (size_px.width.0 as f32)
    } else {
        logical_h / logical_w
    };
    let final_logical_w = (size_px.width.0 as f32 / raster_scale).max(40.0);
    let final_logical_h = (final_logical_w * aspect).max(24.0);

    Ok(RenderedGraphic {
        image: render_img,
        logical_width: final_logical_w,
        logical_height: final_logical_h,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_welcome_mermaid_svg_pure_rust() {
        let src = "flowchart LR\n    A[Markdown Buffer] --> B[Pure Rust AST]\n    B --> C[GPUI GPU Renderer]";
        let parsed = parse_mermaid(src).expect("parse mermaid");
        let theme = MermaidTheme::modern();
        let cfg = LayoutConfig::default();
        let layout = compute_layout(&parsed.graph, &theme, &cfg);
        let svg = render_svg(&layout, &theme, &cfg);
        assert!(svg.contains("<svg"));
        assert!(svg.contains("Markdown Buffer"));
    }
}
