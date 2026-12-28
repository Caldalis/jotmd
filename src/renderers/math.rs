use gpui::RenderImage;
use image::Frame;
use ratex_layout::{LayoutOptions, layout, to_display_list, validate_layout};
use ratex_parser::parser::parse;
use ratex_render::{RenderOptions, render_to_png};
use ratex_types::color::Color;
use ratex_types::math_style::MathStyle;
use smallvec::SmallVec;
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex, OnceLock};

#[derive(Clone)]
pub struct RenderedGraphic {
    pub image: Arc<RenderImage>,
    pub logical_width: f32,
    pub logical_height: f32,
}

#[derive(Hash, Eq, PartialEq, Clone)]
struct MathCacheKey {
    latex: String,
    color_hex: String,
    font_size_x10: u32,
    display: bool,
}

struct BoundedMathCache {
    map: HashMap<MathCacheKey, Result<RenderedGraphic, String>>,
    order: VecDeque<MathCacheKey>,
    evicted: Vec<Arc<RenderImage>>,
    capacity: usize,
}

impl BoundedMathCache {
    fn new(capacity: usize) -> Self {
        Self {
            map: HashMap::new(),
            order: VecDeque::new(),
            evicted: Vec::new(),
            capacity,
        }
    }

    fn get(&self, key: &MathCacheKey) -> Option<Result<RenderedGraphic, String>> {
        self.map.get(key).cloned()
    }

    fn insert(&mut self, key: MathCacheKey, val: Result<RenderedGraphic, String>) {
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

static MATH_CACHE: OnceLock<Mutex<BoundedMathCache>> = OnceLock::new();

fn cache() -> &'static Mutex<BoundedMathCache> {
    MATH_CACHE.get_or_init(|| Mutex::new(BoundedMathCache::new(24)))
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

/// Renders LaTeX using pure-Rust RaTeX (with embedded KaTeX fonts) into a GPU `RenderImage`.
pub fn render_latex(
    latex: &str,
    color_hex: &str,
    font_size: f32,
    display: bool,
) -> Result<RenderedGraphic, String> {
    let trimmed = latex.trim();
    if trimmed.is_empty() {
        return Err("Empty math expression".to_string());
    }

    let key = MathCacheKey {
        latex: trimmed.to_string(),
        color_hex: color_hex.to_string(),
        font_size_x10: (font_size * 10.0).round() as u32,
        display,
    };

    if let Ok(guard) = cache().lock()
        && let Some(hit) = guard.get(&key)
    {
        return hit;
    }

    let dpr = 1.75f32;
    let result = render_latex_uncached(trimmed, color_hex, font_size, display, dpr);

    if let Ok(mut guard) = cache().lock() {
        guard.insert(key, result.clone());
    }

    result
}

fn render_latex_uncached(
    latex: &str,
    color_hex: &str,
    font_size: f32,
    display: bool,
    dpr: f32,
) -> Result<RenderedGraphic, String> {
    let ast = parse(latex).map_err(|e| format!("LaTeX parse error: {}", e))?;
    let ink = Color::parse(color_hex).unwrap_or(Color::BLACK);
    let bg = Color::parse("transparent").unwrap_or(Color::WHITE);
    let style = if display {
        MathStyle::Display
    } else {
        MathStyle::Text
    };
    let layout_opts = LayoutOptions::default().with_style(style).with_color(ink);
    let lbox = layout(&ast, &layout_opts);
    validate_layout(&lbox)?;
    let display_list = to_display_list(&lbox);

    let render_opts = RenderOptions {
        font_size,
        padding: if display { 8.0 } else { 2.0 },
        background_color: bg,
        font_dir: String::new(),
        device_pixel_ratio: dpr,
    };

    let png_bytes = render_to_png(&display_list, &render_opts)?;
    let mut rgba = image::load_from_memory(&png_bytes)
        .map_err(|e| format!("Decode math PNG failed: {}", e))?
        .to_rgba8();

    let (w, h) = rgba.dimensions();
    // GPUI RenderImage expects BGRA pixel order.
    for pixel in rgba.chunks_exact_mut(4) {
        pixel.swap(0, 2);
    }

    let render_img = RenderImage::new(SmallVec::from_const([Frame::new(rgba)]));

    Ok(RenderedGraphic {
        image: Arc::new(render_img),
        logical_width: (w as f32) / dpr,
        logical_height: (h as f32) / dpr,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_welcome_latex_equation_pure_rust() {
        let expr = r"\int_{-\infty}^{\infty} e^{-x^2}\,dx = \sqrt{\pi} \qquad \sum_{n=1}^{\infty} \frac{1}{n^2} = \frac{\pi^2}{6}";
        let g = render_latex(expr, "#e2e6ea", 22.0, true).expect("RaTeX render failed");
        assert!(g.logical_width > 100.0);
        assert!(g.logical_height > 20.0);
    }
}
