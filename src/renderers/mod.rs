pub mod images;
pub mod math;
pub mod mermaid;
pub mod syntax;

use gpui::Window;

/// Drops any evicted `RenderImage`s from GPUI's GPU sprite atlas to reclaim VRAM/RSS promptly.
pub fn drain_evicted_images(window: &mut Window) {
    for img in mermaid::drain_evicted() {
        let _ = window.drop_image(img);
    }
    for img in math::drain_evicted() {
        let _ = window.drop_image(img);
    }
    for img in images::drain_evicted() {
        let _ = window.drop_image(img);
    }
}

/// Clears theme-dependent raster caches (Mermaid & Math) and releases their GPU atlas textures.
pub fn clear_theme_caches(window: &mut Window) {
    for img in mermaid::clear_cache() {
        let _ = window.drop_image(img);
    }
    for img in math::clear_cache() {
        let _ = window.drop_image(img);
    }
    drain_evicted_images(window);
}
