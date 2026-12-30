use std::fmt::Write as _;

use crate::github::ProfileStats;
use crate::svg::{FONT_MONO, FONT_SANS, xml_escape};
use crate::theme::ThemeMode;

#[derive(Debug, Clone, Copy)]
pub struct ProjectCard {
    pub slug: &'static str,
    pub desc_line1: &'static str,
    pub desc_line2: &'static str,
    pub tags: &'static [&'static str],
    pub kind: CardWidget,
}

#[derive(Debug, Clone, Copy)]
pub enum CardWidget {
    Shield,
    Radar,
    RgbKeys,
    Lock,
    Equalizer,
    Keys,
}

pub const PROJECTS: [ProjectCard; 6] = [
    ProjectCard {
        slug: "guardrail-rs",
        desc_line1: "Yerel LLM'ler için sıfır şişkinlikli güvenlik",
        desc_line2: "duvarı, PII maskeleme ve prompt-injection tarayıcı.",
        tags: &["Rust", "AI Security", "HTTP/SSE"],
        kind: CardWidget::Shield,
    },
    ProjectCard {
        slug: "rs-net-radar",
        desc_line1: "Süreç bazlı canlı TCP/UDP soket radarı ve",
        desc_line2: "Windows Kernel ETW ağ bant genişliği TUI aracı.",
        tags: &["Rust", "ETW", "Ratatui"],
        kind: CardWidget::Radar,
    },
    ProjectCard {
        slug: "victus-rgb",
        desc_line1: "HP OMEN şişkinliği olmadan Victus 16 klavye",
        desc_line2: "RGB'sini doğrudan WMI BIOS'tan yöneten hafif araç.",
        tags: &["Rust", "WMI BIOS", "Win32"],
        kind: CardWidget::RgbKeys,
    },
    ProjectCard {
        slug: "rs-clip-guard",
        desc_line1: "Diske sıfır veri yazan, RAM-only pano koruyucu,",
        desc_line2: "gizli anahtar tespiti ve otomatik sıfırlama.",
        tags: &["Rust", "Zeroize", "Win32"],
        kind: CardWidget::Lock,
    },
    ProjectCard {
        slug: "rs-music-overlay",
        desc_line1: "Sağ üstte anlık çalan medyayı gösteren, kazayla",
        desc_line2: "tıklamayı engelleyen Direct2D + WASAPI HUD.",
        tags: &["Rust", "Direct2D", "WASAPI"],
        kind: CardWidget::Equalizer,
    },
    ProjectCard {
        slug: "rs-input-overlay",
        desc_line1: "Harici kütüphanesiz (0 crate), anti-cheat dostu",
        desc_line2: "ve bansız saf Win32 klavye & mouse overlay'i.",
        tags: &["Rust", "Zero-Crate", "Win32"],
        kind: CardWidget::Keys,
    },
];

pub fn render_project_card(card: &ProjectCard, stats: &ProfileStats, theme: ThemeMode) -> String {
    let p = theme.palette();
    let stars = stats.stars_for(card.slug);
    let slug = xml_escape(card.slug);
    let desc1 = xml_escape(card.desc_line1);
    let desc2 = xml_escape(card.desc_line2);
    let footer_link = xml_escape(&format!("herkunftrlx/{} ↗", card.slug));
    let aria = xml_escape(&format!("{} — {}", card.slug, card.desc_line1));

    let white_bar_stroke = if theme == ThemeMode::Light {
        format!(r#" stroke="{border}" stroke-width="0.6""#, border = p.border)
    } else {
        String::new()
    };

    let mut tags_svg = String::new();
    let mut tx = 22_u32;
    for tag in card.tags {
        let label = xml_escape(tag);
        let tw = (tag.len() as u32 * 7) + 20;
        let _ = write!(
            tags_svg,
            r#"<rect x="{tx}" y="103" width="{tw}" height="21" rx="10.5" fill="{surface_alt}" stroke="{border}" stroke-width="1"/><text x="{cx}" y="117" class="mono" font-size="9.6" text-anchor="middle" fill="{tag_color}">{label}</text>"#,
            surface_alt = p.surface_alt,
            border = p.border,
            cx = tx + tw / 2,
            tag_color = if *tag == "Rust" {
                p.red_text
            } else {
                p.blue_text
            },
        );
        tx += tw + 8;
    }

    let (widget_css, widget_svg) = build_mini_widget(card.kind, theme);
    let footer_meta = if stars > 0 {
        format!(
            r#"<path d="M27 148 L28.9 152.1 L33.4 152.5 L30 155.4 L31.1 159.8 L27 157.4 L22.9 159.8 L24 155.4 L20.6 152.5 L25.1 152.1 Z" fill="{blue_text}"/>
  <text x="39" y="158" class="mono" font-size="10.2" font-weight="700" fill="{text_primary}">{stars}</text>
  <circle cx="72" cy="154.5" r="3.6" fill="{flag_red}"/>
  <text x="81" y="158" class="mono" font-size="10.2" fill="{text_secondary}">Rust</text>"#,
            blue_text = p.blue_text,
            text_primary = p.text_primary,
            flag_red = p.flag_red,
            text_secondary = p.text_secondary,
        )
    } else {
        format!(
            r#"<circle cx="27" cy="154.5" r="3.6" fill="{flag_red}"/>
  <text x="36" y="158" class="mono" font-size="10.2" fill="{text_secondary}">Rust  •  MIT</text>"#,
            flag_red = p.flag_red,
            text_secondary = p.text_secondary,
        )
    };

    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="436" height="172" viewBox="0 0 436 172" role="img" aria-label="{aria}">
  <title>{aria}</title>
  <defs>
    <linearGradient id="card-bg-{slug}" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="{surface}"/>
      <stop offset="100%" stop-color="{bg_end}"/>
    </linearGradient>
  </defs>
  <style>
    .mono {{ font-family: {mono}; }}
    .sans {{ font-family: {sans}; }}
    {widget_css}
  </style>

  <rect x="0.5" y="0.5" width="435" height="171" rx="14" fill="url(#card-bg-{slug})" stroke="{border}" stroke-width="1"/>
  <rect x="22" y="1" width="40" height="2.5" rx="1.2" fill="{flag_white}"{white_bar_stroke}/>
  <rect x="64" y="1" width="40" height="2.5" rx="1.2" fill="{flag_blue}"/>
  <rect x="106" y="1" width="40" height="2.5" rx="1.2" fill="{flag_red}"/>

  <!-- Header -->
  <circle cx="29" cy="31" r="4.5" fill="{flag_red}"/>
  <text x="41" y="36" class="mono" font-size="16" font-weight="700" fill="{text_primary}">{slug}</text>

  <!-- Animated Mini-Widget -->
  <g transform="translate(366, 20)">
    <rect x="0" y="0" width="48" height="48" rx="11" fill="{surface_alt}" stroke="{border}" stroke-width="1"/>
    {widget_svg}
  </g>

  <!-- Wrapped Description -->
  <text x="22" y="67" class="sans" font-size="12.2" fill="{text_secondary}">{desc1}</text>
  <text x="22" y="86" class="sans" font-size="12.2" fill="{text_secondary}">{desc2}</text>

  <!-- Stack Pills -->
  {tags_svg}

  <!-- Footer -->
  <line x1="22" y1="138" x2="414" y2="138" stroke="{border}" stroke-width="0.8" opacity="0.7"/>
  {footer_meta}
  <text x="414" y="158" class="mono" font-size="10" text-anchor="end" fill="{text_muted}">{footer_link}</text>
</svg>
"##,
        surface = p.surface,
        surface_alt = p.surface_alt,
        bg_end = p.bg_end,
        border = p.border,
        text_primary = p.text_primary,
        text_secondary = p.text_secondary,
        text_muted = p.text_muted,
        flag_white = p.flag_white,
        flag_blue = p.flag_blue,
        flag_red = p.flag_red,
        mono = FONT_MONO,
        sans = FONT_SANS,
    )
}

fn build_mini_widget(kind: CardWidget, theme: ThemeMode) -> (String, String) {
    let p = theme.palette();
    match kind {
        CardWidget::Shield => (
            r#"@keyframes shieldScan { 0%, 100% { transform: translateY(10px); opacity: 0.2; } 50% { transform: translateY(36px); opacity: 0.95; } }
            .sh-scan { animation: shieldScan 2.8s ease-in-out infinite; }"#
                .to_string(),
            format!(
                r##"<defs>
                  <clipPath id="shield-clip">
                    <path d="M24 9 L36 14 V24 C36 31.5 30.8 36.8 24 39.5 C17.2 36.8 12 31.5 12 24 V14 Z"/>
                  </clipPath>
                </defs>
                <path d="M24 9 L36 14 V24 C36 31.5 30.8 36.8 24 39.5 C17.2 36.8 12 31.5 12 24 V14 Z" fill="#0b1630" stroke="{blue_text}" stroke-width="1.4"/>
                <g clip-path="url(#shield-clip)">
                  <rect x="11" y="0" width="26" height="2.4" rx="1.2" fill="{flag_red}" class="sh-scan"/>
                </g>
                <path d="M19 24.5 L22.5 28 L29.5 20" fill="none" stroke="{flag_white}" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/>"##,
                blue_text = p.blue_text,
                flag_red = p.flag_red,
                flag_white = p.flag_white,
            ),
        ),
        CardWidget::Radar => (
            r#"@keyframes radarSpin { from { transform: rotate(0deg); } to { transform: rotate(360deg); } }
            @keyframes blipPulse { 0%, 100% { opacity: 1; } 50% { opacity: 0.28; } }
            .radar-arm { transform-origin: 0px 0px; animation: radarSpin 4s linear infinite; }
            .blip-r { animation: blipPulse 2s ease-in-out infinite; }
            .blip-w { animation: blipPulse 2.6s ease-in-out -0.9s infinite; }"#
                .to_string(),
            format!(
                r##"<defs>
                  <clipPath id="radar-clip">
                    <circle cx="24" cy="24" r="14.2"/>
                  </clipPath>
                </defs>
                <circle cx="24" cy="24" r="15" fill="#0b1630" stroke="{blue_text}" stroke-width="1.3"/>
                <circle cx="24" cy="24" r="8.5" fill="none" stroke="#4d88ff" stroke-width="0.7" stroke-dasharray="2 2" opacity="0.7"/>
                <line x1="9" y1="24" x2="39" y2="24" stroke="#4d88ff" stroke-width="0.6" opacity="0.45"/>
                <line x1="24" y1="9" x2="24" y2="39" stroke="#4d88ff" stroke-width="0.6" opacity="0.45"/>
                <g clip-path="url(#radar-clip)">
                  <g transform="translate(24,24)">
                    <g class="radar-arm">
                      <path d="M0 0 L0 -14.5 A14.5 14.5 0 0 1 11.5 -8.8 Z" fill="#3b78ff" opacity="0.34"/>
                      <line x1="0" y1="0" x2="0" y2="-14.5" stroke="#6ba0ff" stroke-width="1.3" stroke-linecap="round"/>
                    </g>
                  </g>
                </g>
                <circle cx="29.5" cy="18.5" r="2.1" fill="{flag_red}" class="blip-r"/>
                <circle cx="18" cy="29" r="1.7" fill="{flag_white}" class="blip-w"/>
                <circle cx="24" cy="24" r="1.6" fill="{flag_white}"/>"##,
                blue_text = p.blue_text,
                flag_red = p.flag_red,
                flag_white = p.flag_white,
            ),
        ),
        CardWidget::RgbKeys => (
            r#"@keyframes rgbPulse { 0%, 100% { opacity: 1; } 50% { opacity: 0.45; } }
            .rk-a { animation: rgbPulse 2.4s ease-in-out infinite; }
            .rk-b { animation: rgbPulse 2.4s ease-in-out -0.8s infinite; }
            .rk-c { animation: rgbPulse 2.4s ease-in-out -1.6s infinite; }"#
                .to_string(),
            format!(
                r##"<rect x="7" y="13" width="34" height="22" rx="4" fill="#0b1630" stroke="{border}" stroke-width="1.2"/>
                <rect x="10" y="16" width="5.5" height="4" rx="1" fill="{flag_white}" class="rk-a"/>
                <rect x="17.5" y="16" width="5.5" height="4" rx="1" fill="{flag_white}" class="rk-b"/>
                <rect x="25" y="16" width="5.5" height="4" rx="1" fill="{flag_white}" class="rk-a"/>
                <rect x="32.5" y="16" width="5.5" height="4" rx="1" fill="{flag_white}" class="rk-c"/>
                <rect x="10" y="21.5" width="5.5" height="4" rx="1" fill="#3b78ff" class="rk-b"/>
                <rect x="17.5" y="21.5" width="5.5" height="4" rx="1" fill="{flag_blue}" class="rk-c"/>
                <rect x="25" y="21.5" width="5.5" height="4" rx="1" fill="#3b78ff" class="rk-b"/>
                <rect x="32.5" y="21.5" width="5.5" height="4" rx="1" fill="{flag_blue}" class="rk-a"/>
                <rect x="10" y="27" width="5.5" height="4" rx="1" fill="{flag_red}" class="rk-c"/>
                <rect x="17.5" y="27" width="5.5" height="4" rx="1" fill="{flag_red}" class="rk-a"/>
                <rect x="25" y="27" width="5.5" height="4" rx="1" fill="{flag_red}" class="rk-c"/>
                <rect x="32.5" y="27" width="5.5" height="4" rx="1" fill="{flag_red}" class="rk-b"/>
                <rect x="10" y="32.5" width="9.3" height="1.6" rx="0.8" fill="{flag_white}"/>
                <rect x="19.3" y="32.5" width="9.4" height="1.6" fill="{flag_blue}"/>
                <rect x="28.7" y="32.5" width="9.3" height="1.6" rx="0.8" fill="{flag_red}"/>"##,
                border = p.border,
                flag_white = p.flag_white,
                flag_blue = p.flag_blue,
                flag_red = p.flag_red,
            ),
        ),
        CardWidget::Lock => {
            let shackle_stroke = if theme == ThemeMode::Dark {
                p.flag_white
            } else {
                p.flag_blue
            };
            (
                r#"@keyframes zeroizeSweep { 0% { transform: scaleX(1); } 75% { transform: scaleX(0.18); } 100% { transform: scaleX(1); } }
                @keyframes corePulse { 0%, 100% { opacity: 1; } 50% { opacity: 0.42; } }
                .lk-bar { transform-box: fill-box; transform-origin: left center; animation: zeroizeSweep 3.8s ease-in-out infinite; }
                .lk-core { animation: corePulse 2.1s ease-in-out infinite; }"#
                    .to_string(),
                format!(
                    r##"<path d="M18 21 V16 A6 6 0 0 1 30 16 V21" fill="none" stroke="{shackle_stroke}" stroke-width="2.2" stroke-linecap="round"/>
                    <rect x="14" y="20" width="20" height="15" rx="4" fill="{flag_blue}" stroke="#4d88ff" stroke-width="1"/>
                    <circle cx="24" cy="27.2" r="2.6" fill="{flag_red}" class="lk-core"/>
                    <rect x="12" y="39" width="24" height="2.4" rx="1.2" fill="{track_bg}"/>
                    <rect x="12" y="39" width="24" height="2.4" rx="1.2" fill="{flag_red}" class="lk-bar"/>"##,
                    flag_blue = p.flag_blue,
                    flag_red = p.flag_red,
                    track_bg = p.track_bg,
                ),
            )
        }
        CardWidget::Equalizer => (
            r#"@keyframes miniEq { 0%, 100% { transform: scaleY(0.28); } 50% { transform: scaleY(0.95); } }
            .me { transform-box: fill-box; transform-origin: bottom center; animation: miniEq var(--md, 1s) ease-in-out var(--ml, 0s) infinite; }"#
                .to_string(),
            format!(
                r##"<rect x="5" y="9" width="38" height="30" rx="6" fill="{well_bg}" stroke="{border}" stroke-width="0.6"/>
                <rect x="9" y="13" width="4.5" height="22" rx="2" fill="{flag_white}" class="me" style="--md:0.9s;--ml:0s"/>
                <rect x="16" y="13" width="4.5" height="22" rx="2" fill="#4d88ff" class="me" style="--md:1.2s;--ml:-0.3s"/>
                <rect x="23" y="13" width="4.5" height="22" rx="2" fill="{flag_blue}" class="me" style="--md:0.85s;--ml:-0.5s"/>
                <rect x="30" y="13" width="4.5" height="22" rx="2" fill="#4d88ff" class="me" style="--md:1.1s;--ml:-0.2s"/>
                <rect x="37" y="13" width="4.5" height="22" rx="2" fill="{flag_red}" class="me" style="--md:1.0s;--ml:-0.7s"/>"##,
                well_bg = p.well_bg,
                border = p.border,
                flag_white = p.flag_white,
                flag_blue = p.flag_blue,
                flag_red = p.flag_red,
            ),
        ),
        CardWidget::Keys => {
            let (w_fill, w_stroke) = if theme == ThemeMode::Dark {
                (p.flag_white, "#4d88ff")
            } else {
                ("#5c92ff", p.flag_blue)
            };
            (
                format!(
                    r#"@keyframes mk1 {{ 0%, 24% {{ fill: {w_fill}; stroke: {w_stroke}; }} 28%, 100% {{ fill: {bg}; stroke: {border}; }} }}
                    @keyframes mk2 {{ 25%, 49% {{ fill: {flag_blue}; stroke: #4d88ff; }} 53%, 100% {{ fill: {bg}; stroke: {border}; }} }}
                    @keyframes mk3 {{ 50%, 74% {{ fill: {flag_blue}; stroke: #4d88ff; }} 78%, 100% {{ fill: {bg}; stroke: {border}; }} }}
                    @keyframes mk4 {{ 75%, 99% {{ fill: {flag_red}; stroke: {flag_red}; }} 100% {{ fill: {bg}; stroke: {border}; }} }}
                    .m1 {{ animation: mk1 3.2s infinite; }} .m2 {{ animation: mk2 3.2s infinite; }}
                    .m3 {{ animation: mk3 3.2s infinite; }} .m4 {{ animation: mk4 3.2s infinite; }}"#,
                    flag_blue = p.flag_blue,
                    flag_red = p.flag_red,
                    bg = p.keycap_bg,
                    border = p.border,
                ),
                format!(
                    r#"<rect x="18" y="11" width="12" height="11" rx="2.5" fill="{bg}" stroke="{border}" stroke-width="1" class="m1"/>
                    <rect x="8" y="25" width="10" height="11" rx="2.5" fill="{bg}" stroke="{border}" stroke-width="1" class="m2"/>
                    <rect x="19" y="25" width="10" height="11" rx="2.5" fill="{bg}" stroke="{border}" stroke-width="1" class="m3"/>
                    <rect x="30" y="25" width="10" height="11" rx="2.5" fill="{bg}" stroke="{border}" stroke-width="1" class="m4"/>"#,
                    bg = p.keycap_bg,
                    border = p.border,
                ),
            )
        }
    }
}
