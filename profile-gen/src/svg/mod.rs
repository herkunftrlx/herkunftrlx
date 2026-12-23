pub mod bento;
pub mod hero;
pub mod misc;
pub mod socials;
pub mod telemetry;

pub const FONT_MONO: &str = "'JetBrains Mono', 'Cascadia Code', 'Fira Code', ui-monospace, SFMono-Regular, Menlo, Consolas, monospace";
pub const FONT_SANS: &str =
    "-apple-system, BlinkMacSystemFont, 'Segoe UI', 'Inter', Helvetica, Arial, sans-serif";

pub fn xml_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_all_xml_special_chars() {
        let raw = r#"Rust & "Win32" <unsafe='0'>"#;
        assert_eq!(
            xml_escape(raw),
            "Rust &amp; &quot;Win32&quot; &lt;unsafe=&apos;0&apos;&gt;"
        );
    }
}
