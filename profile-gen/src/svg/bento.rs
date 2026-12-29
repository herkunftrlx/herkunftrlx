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
    Snow,
    Bars,
    Keys,
    Equalizer,
}

pub const PROJECTS: [ProjectCard; 4] = [
    ProjectCard {
        slug: "snow-overlay",
        desc_line1: "Ekranına kar yağdıran, neredeyse sıfır RAM/CPU",
        desc_line2: "tüketen şirin kış & yılbaşı masaüstü overlay'i.",
        tags: &["Rust", "Win32"],
        kind: CardWidget::Snow,
    },
    ProjectCard {
        slug: "rust-manager",
        desc_line1: "Etkileşimli, yıldırım hızında terminal Görev",
        desc_line2: "Yöneticisi ve canlı sistem süreç monitörü.",
        tags: &["Rust", "Ratatui", "Crossterm"],
        kind: CardWidget::Bars,
    },
    ProjectCard {
        slug: "rs-input-overlay",
        desc_line1: "Oyunlar için özelleştirilebilir, anti-cheat",
        desc_line2: "dostu ve bansız klavye & mouse overlay'i.",
        tags: &["Rust", "Win32"],
        kind: CardWidget::Keys,
    },
    ProjectCard {
        slug: "rs-music-overlay",
        desc_line1: "Sağ üstte Spotify & YouTube medyasını gösteren,",
        desc_line2: "kazayla tıklamayı engelleyen click-through HUD.",
        tags: &["Rust", "Win32"],
        kind: CardWidget::Equalizer,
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
  <path d="M27 148 L28.9 152.1 L33.4 152.5 L30 155.4 L31.1 159.8 L27 157.4 L22.9 159.8 L24 155.4 L20.6 152.5 L25.1 152.1 Z" fill="{blue_text}"/>
  <text x="39" y="158" class="mono" font-size="10.2" font-weight="700" fill="{text_primary}">{stars}</text>
  <circle cx="72" cy="154.5" r="3.6" fill="{flag_red}"/>
  <text x="81" y="158" class="mono" font-size="10.2" fill="{text_secondary}">Rust</text>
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
        blue_text = p.blue_text,
        mono = FONT_MONO,
        sans = FONT_SANS,
    )
}

fn build_mini_widget(kind: CardWidget, theme: ThemeMode) -> (String, String) {
    let p = theme.palette();
    match kind {
        CardWidget::Snow => (
            r#"@keyframes miniSnow { 0% { transform: translateY(-4px); opacity: 0; } 25%, 75% { opacity: 0.9; } 100% { transform: translateY(28px); opacity: 0; } }
            .ms { animation: miniSnow var(--md, 3s) linear var(--ml, 0s) infinite; }"#
                .to_string(),
            format!(
                r##"<rect x="8" y="10" width="32" height="24" rx="4" fill="#0b1630" stroke="{blue_text}" stroke-width="1.2"/>
                <line x1="18" y1="38" x2="30" y2="38" stroke="{flag_red}" stroke-width="1.8" stroke-linecap="round"/>
                <circle cx="15" cy="14" r="1.8" fill="{flag_white}" class="ms" style="--md:2.6s;--ml:0s"/>
                <circle cx="24" cy="12" r="2.1" fill="{flag_white}" class="ms" style="--md:3.1s;--ml:-1.2s"/>
                <circle cx="33" cy="14" r="1.6" fill="{flag_white}" class="ms" style="--md:2.4s;--ml:-0.7s"/>
                <circle cx="19" cy="12" r="1.3" fill="#93b8ff" class="ms" style="--md:3.4s;--ml:-2.0s"/>
                <circle cx="29" cy="13" r="1.5" fill="#93b8ff" class="ms" style="--md:2.9s;--ml:-1.6s"/>"##,
                blue_text = p.blue_text,
                flag_white = p.flag_white,
                flag_red = p.flag_red,
            ),
        ),
        CardWidget::Bars => {
            let b1 = if theme == ThemeMode::Dark {
                p.flag_white
            } else {
                "#7aa8ff"
            };
            (
                r#"@keyframes miniBar { 0%, 100% { transform: scaleY(0.32); } 50% { transform: scaleY(1); } }
                .mb { transform-box: fill-box; transform-origin: bottom center; animation: miniBar var(--md, 1.3s) ease-in-out var(--ml, 0s) infinite; }"#
                    .to_string(),
                format!(
                    r##"<rect x="10" y="14" width="5" height="22" rx="2" fill="{b1}" class="mb" style="--md:1.2s;--ml:0s"/>
                    <rect x="18" y="10" width="5" height="26" rx="2" fill="#3b78ff" class="mb" style="--md:1.5s;--ml:-0.3s"/>
                    <rect x="26" y="16" width="5" height="20" rx="2" fill="{flag_blue}" class="mb" style="--md:1.1s;--ml:-0.6s"/>
                    <rect x="34" y="12" width="5" height="24" rx="2" fill="{flag_red}" class="mb" style="--md:1.4s;--ml:-0.9s"/>"##,
                    flag_blue = p.flag_blue,
                    flag_red = p.flag_red,
                ),
            )
        }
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
    }
}
