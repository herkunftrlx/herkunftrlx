use std::fmt::Write as _;

use crate::svg::FONT_MONO;
use crate::theme::ThemeMode;

pub fn render_divider(theme: ThemeMode) -> String {
    let p = theme.palette();
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="900" height="16" viewBox="0 0 900 16" role="img" aria-label="Section divider">
  <defs>
    <linearGradient id="div-pulse" x1="0" y1="0" x2="1" y2="0">
      <stop offset="0%" stop-color="{rust}" stop-opacity="0"/>
      <stop offset="50%" stop-color="{frost}" stop-opacity="1"/>
      <stop offset="100%" stop-color="{rust}" stop-opacity="0"/>
    </linearGradient>
    <clipPath id="div-clip">
      <rect x="0" y="0" width="900" height="16"/>
    </clipPath>
  </defs>
  <style>
    @keyframes pulseSweep {{
      0% {{ transform: translateX(-240px); }}
      100% {{ transform: translateX(920px); }}
    }}
    .sweep {{ animation: pulseSweep 4.8s ease-in-out infinite; }}
  </style>
  <g clip-path="url(#div-clip)">
    <line x1="0" y1="8" x2="900" y2="8" stroke="{border}" stroke-width="1"/>
    <rect x="0" y="6.8" width="220" height="2.4" rx="1.2" fill="url(#div-pulse)" class="sweep"/>
  </g>
</svg>
"##,
        border = p.border,
        rust = p.accent_rust,
        frost = p.accent_frost,
    )
}

/// Initial fallback contribution grid shown only until Platane/snk@v3 overwrites it in CI.
pub fn render_snake_placeholder(theme: ThemeMode) -> String {
    let p = theme.palette();
    let levels: [&str; 5] = match theme {
        ThemeMode::Dark => ["#161b22", "#431407", "#9a3412", "#ea580c", "#fb923c"],
        ThemeMode::Light => ["#ebedf0", "#ffedd5", "#fdba74", "#f97316", "#c2410c"],
    };

    let mut cells = String::new();
    let cols = 42_u32;
    let rows = 7_u32;
    let step = 19_u32;
    let start_x = 41_u32;
    let start_y = 18_u32;

    for c in 0..cols {
        for r in 0..rows {
            // Deterministic bit-mixing hash so placeholder contribution clusters look organic.
            let mut h = c.wrapping_mul(0x9E37_79B9) ^ r.wrapping_mul(0x85EB_CA6B);
            h ^= h >> 13;
            h = h.wrapping_mul(0xC2B2_AE35);
            h ^= h >> 16;
            let lvl = match h % 20 {
                0..=8 => 0,
                9..=12 => 1,
                13..=15 => 2,
                16..=17 => 3,
                _ => 4,
            };
            let x = start_x + c * step;
            let y = start_y + r * step;
            let _ = write!(
                cells,
                r#"<rect x="{x}" y="{y}" width="13" height="13" rx="3" fill="{fill}"/>"#,
                fill = levels[lvl]
            );
        }
    }

    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="880" height="160" viewBox="0 0 880 160" role="img" aria-label="Contribution grid snake animation">
  <style>
    .mono {{ font-family: {mono}; }}
    @keyframes snakeGlide {{
      0% {{ transform: translateX(0px); }}
      100% {{ transform: translateX(740px); }}
    }}
    .snake-seg {{ animation: snakeGlide 7.5s linear infinite; }}
  </style>
  <rect x="0.5" y="0.5" width="879" height="159" rx="12" fill="{surface}" stroke="{border}" stroke-width="1"/>
  {cells}
  <g class="snake-seg">
    <rect x="41" y="75" width="13" height="13" rx="3" fill="{rust}" opacity="0.35"/>
    <rect x="60" y="75" width="13" height="13" rx="3" fill="{rust}" opacity="0.55"/>
    <rect x="79" y="75" width="13" height="13" rx="3" fill="{rust}" opacity="0.78"/>
    <rect x="98" y="75" width="13" height="13" rx="3" fill="{rust_soft}"/>
  </g>
  <text x="836" y="152" class="mono" font-size="8.6" text-anchor="end" fill="{text_muted}">Platane/snk@v3 auto-sync via GitHub Actions</text>
</svg>
"##,
        surface = p.surface,
        border = p.border,
        rust = p.accent_rust,
        rust_soft = p.accent_rust_soft,
        text_muted = p.text_muted,
        mono = FONT_MONO,
    )
}
