use crate::svg::{FONT_MONO, xml_escape};
use crate::theme::ThemeMode;

#[derive(Debug, Clone, Copy)]
pub struct SocialPlatform {
    pub id: &'static str,
    pub label: &'static str,
    pub accent: &'static str,
}

pub const SOCIALS: [SocialPlatform; 6] = [
    SocialPlatform {
        id: "vk",
        label: "VKontakte",
        accent: "#0077FF",
    },
    SocialPlatform {
        id: "habr",
        label: "Habr",
        accent: "#65A3BE",
    },
    SocialPlatform {
        id: "telegram",
        label: "Telegram",
        accent: "#26A5E4",
    },
    SocialPlatform {
        id: "instagram",
        label: "Instagram",
        accent: "#E4405F",
    },
    SocialPlatform {
        id: "spotify",
        label: "Spotify",
        accent: "#1DB954",
    },
    SocialPlatform {
        id: "steam",
        label: "Steam",
        accent: "#66C0F4",
    },
];

pub fn render_social_pill(platform: &SocialPlatform, theme: ThemeMode) -> String {
    let p = theme.palette();
    let label = xml_escape(platform.label);
    let icon = build_icon(platform.id, platform.accent);

    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="138" height="38" viewBox="0 0 138 38" role="img" aria-label="{label}">
  <title>{label}</title>
  <style>
    .mono {{ font-family: {mono}; }}
    @keyframes dotBreath {{ 0%, 100% {{ opacity: 0.95; }} 50% {{ opacity: 0.45; }} }}
    .sdot {{ animation: dotBreath 2.8s ease-in-out infinite; }}
  </style>
  <rect x="0.5" y="0.5" width="137" height="37" rx="10" fill="{surface}" stroke="{border}" stroke-width="1"/>
  <rect x="1" y="8" width="2.5" height="22" rx="1.2" fill="{accent}"/>
  <g transform="translate(15, 11)">{icon}</g>
  <text x="38" y="23" class="mono" font-size="11.4" font-weight="600" fill="{text_primary}">{label}</text>
  <circle cx="126" cy="19" r="2.8" fill="{accent}" class="sdot"/>
</svg>
"##,
        surface = p.surface,
        border = p.border,
        text_primary = p.text_primary,
        accent = platform.accent,
        mono = FONT_MONO,
    )
}

fn build_icon(id: &str, color: &str) -> String {
    match id {
        "vk" => format!(
            r#"<rect x="0" y="0" width="16" height="16" rx="4" fill="{color}" fill-opacity="0.18"/><text x="8" y="11.5" font-family="sans-serif" font-size="8.4" font-weight="800" text-anchor="middle" fill="{color}">VK</text>"#
        ),
        "habr" => format!(
            r#"<rect x="0" y="0" width="16" height="16" rx="4" fill="{color}" fill-opacity="0.18"/><text x="8" y="11.8" font-family="sans-serif" font-size="10.2" font-weight="800" text-anchor="middle" fill="{color}">H</text>"#
        ),
        "telegram" => format!(
            r#"<path d="M15 2 L1 7.6 L6.2 9.4 L12.4 4.8 L7.6 10.6 L11.8 14 Z" fill="{color}"/>"#
        ),
        "instagram" => format!(
            r#"<rect x="1.2" y="1.2" width="13.6" height="13.6" rx="4" fill="none" stroke="{color}" stroke-width="1.6"/><circle cx="8" cy="8" r="3.1" fill="none" stroke="{color}" stroke-width="1.5"/><circle cx="11.8" cy="4.2" r="1" fill="{color}"/>"#
        ),
        "spotify" => format!(
            r#"<circle cx="8" cy="8" r="7.2" fill="{color}" fill-opacity="0.18" stroke="{color}" stroke-width="1.2"/><path d="M4.2 6.2 Q8 4.9 11.9 6.5" fill="none" stroke="{color}" stroke-width="1.4" stroke-linecap="round"/><path d="M4.8 8.7 Q8 7.7 11.2 9" fill="none" stroke="{color}" stroke-width="1.3" stroke-linecap="round"/><path d="M5.5 11.1 Q8 10.4 10.4 11.3" fill="none" stroke="{color}" stroke-width="1.2" stroke-linecap="round"/>"#
        ),
        "steam" => format!(
            r#"<circle cx="8" cy="8" r="7.2" fill="{color}" fill-opacity="0.16" stroke="{color}" stroke-width="1.2"/><circle cx="10.2" cy="6.2" r="2.2" fill="none" stroke="{color}" stroke-width="1.3"/><circle cx="5.2" cy="10.4" r="1.8" fill="none" stroke="{color}" stroke-width="1.3"/><line x1="6.7" y1="9.2" x2="8.7" y2="7.5" stroke="{color}" stroke-width="1.4"/>"#
        ),
        _ => format!(r#"<circle cx="8" cy="8" r="6" fill="{color}"/>"#),
    }
}
