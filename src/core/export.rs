use comrak::{Options, markdown_to_html};
use std::fs;
use std::path::Path;

use crate::themes::{ResolvedTheme, color_to_css_hex};

pub fn render_markdown_to_html_fragment(markdown: &str) -> String {
    let mut opts = Options::default();
    opts.extension.strikethrough = true;
    opts.extension.table = true;
    opts.extension.autolink = true;
    opts.extension.tasklist = true;
    opts.extension.footnotes = true;
    opts.extension.superscript = true;
    opts.extension.underline = true;
    opts.extension.alerts = true;
    opts.extension.math_dollars = true;
    opts.extension.front_matter_delimiter = Some("---".to_string());
    opts.render.r#unsafe = true;

    markdown_to_html(markdown, &opts)
}

pub fn build_theme_export_css(
    theme: &ResolvedTheme,
    font_size: u32,
    line_height: f32,
    content_width: Option<u32>,
) -> String {
    let p = &theme.palette;
    let max_width_css = match content_width {
        Some(w) => format!("{w}px"),
        None => "100%".to_string(),
    };
    format!(
        r#":root {{
  --bg: {bg};
  --text: {text};
  --heading: {heading};
  --muted: {muted};
  --accent: {accent};
  --link: {link};
  --border: {border};
  --code-bg: {code_bg};
  --inline-code-bg: {inline_code_bg};
  --quote-bar: {quote_bar};
  --quote-text: {quote_text};
  --th-bg: {th_bg};
}}
* {{ box-sizing: border-box; }}
body {{
  margin: 0;
  padding: 40px 24px;
  background: var(--bg);
  color: var(--text);
  font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", "PingFang SC", "Helvetica Neue", sans-serif;
  font-size: {font_size}px;
  line-height: {line_height};
  -webkit-font-smoothing: antialiased;
}}
.jot-export-container {{ max-width: {max_width_css}; margin: 0 auto; }}
h1, h2, h3, h4, h5, h6 {{ color: var(--heading); margin: 1.4em 0 0.6em; line-height: 1.3; font-weight: 650; }}
h1 {{ font-size: 2.05em; padding-bottom: 0.25em; border-bottom: 1px solid var(--border); }}
h2 {{ font-size: 1.55em; padding-bottom: 0.2em; border-bottom: 1px solid var(--border); }}
p {{ margin: 0 0 0.9em; }}
a {{ color: var(--link); text-decoration: none; }}
a:hover {{ text-decoration: underline; }}
code {{ font-family: "SF Mono", Menlo, Consolas, monospace; font-size: 0.9em; background: var(--inline-code-bg); padding: 0.14em 0.36em; border-radius: 4px; }}
pre {{ background: var(--code-bg); border: 1px solid var(--border); border-radius: 8px; padding: 14px 16px; overflow-x: auto; }}
pre code {{ background: none; padding: 0; }}
blockquote {{ margin: 1em 0; padding: 0.25em 1em; border-left: 4px solid var(--quote-bar); color: var(--quote-text); }}
table {{ border-collapse: collapse; width: 100%; margin: 1.2em 0; }}
th, td {{ border: 1px solid var(--border); padding: 8px 12px; text-align: left; }}
th {{ background: var(--th-bg); font-weight: 600; }}
img {{ max-width: 100%; border-radius: 6px; }}
hr {{ border: none; border-top: 1px solid var(--border); margin: 1.8em 0; }}
@media print {{
  body {{ background: #ffffff !important; color: #111111 !important; padding: 0; }}
  .jot-export-container {{ max-width: 100% !important; }}
}}"#,
        bg = color_to_css_hex(p.bg),
        text = color_to_css_hex(p.text),
        heading = color_to_css_hex(p.heading),
        muted = color_to_css_hex(p.muted),
        accent = color_to_css_hex(p.accent),
        link = color_to_css_hex(p.link),
        border = color_to_css_hex(p.border),
        code_bg = color_to_css_hex(p.code_bg),
        inline_code_bg = color_to_css_hex(p.inline_code_bg),
        quote_bar = color_to_css_hex(p.quote_bar),
        quote_text = color_to_css_hex(p.quote_text),
        th_bg = color_to_css_hex(p.th_bg),
        font_size = font_size,
        line_height = line_height,
        max_width_css = max_width_css,
    )
}

pub fn export_html_file(
    output_path: &Path,
    title: &str,
    markdown: &str,
    theme_css: Option<&str>,
) -> Result<(), String> {
    let body_html = render_markdown_to_html_fragment(markdown);
    let escaped_title = title
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;");

    let style_block = match theme_css {
        Some(css) if !css.trim().is_empty() => format!("<style>\n{}\n</style>", css),
        _ => String::new(),
    };

    let full_html = format!(
        r#"<!doctype html>
<html lang="en">
<head>
  <meta charset="UTF-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1.0" />
  <title>{title}</title>
  {style}
</head>
<body>
  <article class="jot-export-container">
    {body}
  </article>
</body>
</html>
"#,
        title = escaped_title,
        style = style_block,
        body = body_html
    );

    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    fs::write(output_path, full_html.as_bytes()).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::settings::AppearanceSettings;
    use crate::themes::resolve_theme;

    #[test]
    fn export_css_supports_auto_fit_and_fixed_width() {
        let theme = resolve_theme(&AppearanceSettings::default(), false);
        let auto_css = build_theme_export_css(&theme, 16, 1.65, None);
        assert!(auto_css.contains("max-width: 100%"));

        let fixed_css = build_theme_export_css(&theme, 16, 1.65, Some(820));
        assert!(fixed_css.contains("max-width: 820px"));
    }
}
