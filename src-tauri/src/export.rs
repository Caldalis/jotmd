use std::fs;
use std::path::Path;

pub fn export_html_file(
    output_path: &str,
    title: &str,
    body_html: &str,
    theme_css: Option<&str>,
) -> Result<(), String> {
    let escaped_title = title
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;");

    let style_block = match theme_css {
        Some(css) if !css.trim().is_empty() => format!(
            "<style>\n{}\n@media print {{ body {{ background: #fff !important; color: #111 !important; }} .jot-export-container {{ max-width: 100% !important; padding: 0 !important; }} }}\n</style>",
            css
        ),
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

    let target = Path::new(output_path);
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    fs::write(target, full_html.as_bytes()).map_err(|e| e.to_string())
}
