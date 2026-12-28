use gpui::{App, RenderImage};
use mermaid_rs_renderer::{LayoutConfig, Theme as MermaidTheme, compute_layout, parse_mermaid, render_svg};
use std::collections::{HashMap, VecDeque};
use std::sync::{Mutex, OnceLock};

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
    capacity: usize,
}

impl BoundedMermaidCache {
    fn new(capacity: usize) -> Self {
        Self {
            map: HashMap::new(),
            order: VecDeque::new(),
            capacity,
        }
    }

    fn get(&self, key: &MermaidCacheKey) -> Option<Result<RenderedGraphic, String>> {
        self.map.get(key).cloned()
    }

    fn insert(&mut self, key: MermaidCacheKey, val: Result<RenderedGraphic, String>) {
        if !self.map.contains_key(&key) {
            if self.order.len() >= self.capacity
                && let Some(evicted) = self.order.pop_front()
            {
                self.map.remove(&evicted);
            }
            self.order.push_back(key.clone());
        }
        self.map.insert(key, val);
    }
}

static MERMAID_CACHE: OnceLock<Mutex<BoundedMermaidCache>> = OnceLock::new();

fn cache() -> &'static Mutex<BoundedMermaidCache> {
    MERMAID_CACHE.get_or_init(|| Mutex::new(BoundedMermaidCache::new(24)))
}

/// Renders Mermaid source purely in Rust to SVG, then rasterizes via GPUI's built-in `SvgRenderer`.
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

    let render_img: std::sync::Arc<RenderImage> = cx
        .svg_renderer()
        .render_single_frame(svg.as_bytes(), 1.0)
        .map_err(|e| format!("SVG raster error: {}", e))?;

    let size_px = render_img.size(0);
    // GPUI's SvgRenderer rasterizes ScaleFactor(1.0) at SMOOTH_SVG_SCALE_FACTOR = 2.0
    let logical_w = (size_px.width.0 as f32) / 2.0;
    let logical_h = (size_px.height.0 as f32) / 2.0;

    Ok(RenderedGraphic {
        image: render_img,
        logical_width: logical_w.max(40.0),
        logical_height: logical_h.max(24.0),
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
