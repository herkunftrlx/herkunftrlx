use std::fmt::Write as _;

use crate::github::ProfileStats;
use crate::svg::{FONT_MONO, FONT_SANS, xml_escape};
use crate::theme::ThemeMode;
use crate::time_ist::IstanbulTime;

pub fn render_telemetry(stats: &ProfileStats, now: &IstanbulTime, theme: ThemeMode) -> String {
    let p = theme.palette();
    let title = xml_escape("rust-manager v1.0 // Canlı Sistem & GitHub Telemetrisi");
    let sync_text = xml_escape(&format!("Synced: {}", now.format_short()));

    let gauges = [
        (
            "Rust / Win32 / TUI",
            "100%",
            100.0_f32,
            p.accent_rust,
            false,
        ),
        ("PyTorch / AI / DL", "95%", 95.0_f32, p.accent_ai, false),
        ("Systems Telemetry", "92%", 92.0_f32, p.accent_frost, false),
        ("C++ Tolerance", "0.0%", 0.0_f32, p.status_danger, true),
    ];

    let mut gauge_svg = String::new();
    for (i, (label, pct_text, pct, color, blocked)) in gauges.iter().enumerate() {
        let y = 78 + (i * 34);
        let fill_w = (380.0 * (pct / 100.0)).round() as u32;
        let escaped_label = xml_escape(label);
        let escaped_pct = xml_escape(pct_text);
        let right_extra = if *blocked {
            format!(
                r#"<text x="424" y="{ty}" class="mono blocked-blink" font-size="9.5" font-weight="700" text-anchor="end" fill="{danger}">0.0% [BLOCKED]</text>"#,
                ty = y,
                danger = p.status_danger
            )
        } else {
            format!(
                r#"<text x="424" y="{ty}" class="mono" font-size="10.2" font-weight="700" text-anchor="end" fill="{color}">{escaped_pct}</text>"#,
                ty = y
            )
        };

        let bar_fill = if fill_w > 0 {
            let delay = i as f32 * 0.25;
            format!(
                r#"<rect x="44" y="{by}" width="{fill_w}" height="8" rx="4" fill="{color}" class="gauge-pulse" style="--gd:{delay:.2}s"/>"#,
                by = y + 7
            )
        } else {
            String::new()
        };

        let _ = write!(
            gauge_svg,
            r#"<text x="44" y="{y}" class="mono" font-size="10.5" fill="{text_primary}">{escaped_label}</text>{right_extra}<rect x="44" y="{by}" width="380" height="8" rx="4" fill="{track}"/>{bar_fill}"#,
            by = y + 7,
            text_primary = p.text_primary,
            track = p.track_bg,
        );
    }

    let (lang_bar_svg, lang_legend_svg) =
        build_language_section(stats, p.text_secondary, p.track_bg);
    let (spark_line_path, spark_area_path, last_x, last_y) =
        build_sparkline_paths(&stats.sparkline);

    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="900" height="252" viewBox="0 0 900 252" role="img" aria-label="{title}">
  <title>{title}</title>
  <defs>
    <linearGradient id="tel-bg" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="{bg_start}"/>
      <stop offset="100%" stop-color="{bg_end}"/>
    </linearGradient>
    <linearGradient id="spark-area" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="{rust}" stop-opacity="0.34"/>
      <stop offset="100%" stop-color="{rust}" stop-opacity="0.02"/>
    </linearGradient>
    <linearGradient id="spark-stroke" x1="0" y1="0" x2="1" y2="0">
      <stop offset="0%" stop-color="{frost}"/>
      <stop offset="60%" stop-color="{rust_soft}"/>
      <stop offset="100%" stop-color="{rust}"/>
    </linearGradient>
  </defs>
  <style>
    .mono {{ font-family: {mono}; }}
    .sans {{ font-family: {sans}; }}
    @keyframes gaugePulse {{
      0%, 100% {{ opacity: 1; }}
      50% {{ opacity: 0.78; }}
    }}
    .gauge-pulse {{ animation: gaugePulse 3.2s ease-in-out var(--gd, 0s) infinite; }}
    @keyframes blockedBlink {{
      0%, 60%, 100% {{ opacity: 1; }}
      80% {{ opacity: 0.4; }}
    }}
    .blocked-blink {{ animation: blockedBlink 2.2s ease-in-out infinite; }}
    @keyframes sparkFlow {{
      from {{ stroke-dashoffset: 600; }}
      to {{ stroke-dashoffset: 0; }}
    }}
    .spark-runner {{ stroke-dasharray: 46 554; animation: sparkFlow 4.2s linear infinite; }}
    @keyframes pingDot {{
      0%, 100% {{ r: 3.5; opacity: 1; }}
      50% {{ r: 6.2; opacity: 0.3; }}
    }}
    .ping-ring {{ animation: pingDot 2s ease-in-out infinite; }}
  </style>

  <!-- Outer TUI Frame -->
  <rect x="0.5" y="0.5" width="899" height="251" rx="14" fill="url(#tel-bg)" stroke="{border}" stroke-width="1"/>
  <rect x="22" y="8" width="256" height="20" rx="6" fill="{surface}" stroke="{border}" stroke-width="1"/>
  <text x="150" y="21.5" class="mono" font-size="10.2" font-weight="700" text-anchor="middle" fill="{rust_soft}">rust-manager v1.0 // live telemetry</text>
  <rect x="738" y="8" width="142" height="20" rx="6" fill="{surface}" stroke="{border}" stroke-width="1"/>
  <text x="809" y="21.5" class="mono" font-size="9.5" text-anchor="middle" fill="{text_muted}">refresh: 6h actions</text>

  <!-- Left Panel: Core Engine Metrics -->
  <rect x="22" y="36" width="424" height="196" rx="11" fill="{surface}" stroke="{border}" stroke-width="1"/>
  <text x="44" y="57" class="mono" font-size="10" font-weight="700" fill="{frost}" letter-spacing="0.8">CORE ENGINE METRICS</text>
  <line x1="44" y1="64" x2="424" y2="64" stroke="{border}" stroke-width="0.8" opacity="0.7"/>
  {gauge_svg}
  <line x1="44" y1="204" x2="424" y2="204" stroke="{border}" stroke-width="0.8" opacity="0.6"/>
  <text x="44" y="220" class="mono" font-size="9.4" fill="{text_secondary}">
    <tspan fill="{ok}" font-weight="700">Memory Safety: 100%</tspan>  |  GC Pauses: 0 ms  |  Unsafe: 0
  </text>

  <!-- Right Panel: GitHub Live Snapshot -->
  <rect x="462" y="36" width="416" height="196" rx="11" fill="{surface}" stroke="{border}" stroke-width="1"/>
  <text x="480" y="57" class="mono" font-size="10" font-weight="700" fill="{rust_soft}" letter-spacing="0.8">GITHUB LIVE SNAPSHOT</text>
  <text x="860" y="57" class="mono" font-size="9.1" text-anchor="end" fill="{text_muted}">{sync_text}</text>

  <!-- 3 KPI Mini-Tiles -->
  <rect x="480" y="66" width="118" height="44" rx="8" fill="{surface_alt}" stroke="{border}" stroke-width="1"/>
  <text x="492" y="81" class="mono" font-size="8.4" fill="{text_muted}">PUBLIC REPOS</text>
  <text x="492" y="101" class="mono" font-size="18" font-weight="800" fill="{text_primary}">{repos}</text>

  <rect x="611" y="66" width="118" height="44" rx="8" fill="{surface_alt}" stroke="{border}" stroke-width="1"/>
  <text x="623" y="81" class="mono" font-size="8.4" fill="{text_muted}">TOTAL STARS</text>
  <text x="623" y="101" class="mono" font-size="18" font-weight="800" fill="{rust_soft}">{stars}</text>

  <rect x="742" y="66" width="118" height="44" rx="8" fill="{surface_alt}" stroke="{border}" stroke-width="1"/>
  <text x="754" y="81" class="mono" font-size="8.4" fill="{text_muted}">FOLLOWERS</text>
  <text x="754" y="101" class="mono" font-size="18" font-weight="800" fill="{frost}">{followers}</text>

  <!-- Language Distribution -->
  <text x="480" y="128" class="mono" font-size="9" fill="{text_muted}">LANGUAGE MIX</text>
  {lang_legend_svg}
  {lang_bar_svg}

  <!-- Activity Sparkline -->
  <text x="480" y="160" class="mono" font-size="9" fill="{text_muted}">ACTIVITY SPARKLINE</text>
  <text x="860" y="160" class="mono" font-size="8.8" text-anchor="end" fill="{ok}">{live_badge}</text>
  <g transform="translate(480, 166)">
    <rect x="0" y="0" width="380" height="54" rx="7" fill="{surface_alt}" stroke="{border}" stroke-width="0.8"/>
    <line x1="0" y1="27" x2="380" y2="27" stroke="{border}" stroke-width="0.6" stroke-dasharray="3 4" opacity="0.5"/>
    <path d="{spark_area_path}" fill="url(#spark-area)"/>
    <path d="{spark_line_path}" fill="none" stroke="url(#spark-stroke)" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>
    <path d="{spark_line_path}" fill="none" stroke="{text_primary}" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" class="spark-runner" opacity="0.85"/>
    <circle cx="{last_x:.1}" cy="{last_y:.1}" r="3.5" fill="{rust}" opacity="0.45" class="ping-ring"/>
    <circle cx="{last_x:.1}" cy="{last_y:.1}" r="3.2" fill="{rust_soft}" stroke="{surface}" stroke-width="1.2"/>
  </g>
</svg>
"##,
        bg_start = p.bg_start,
        bg_end = p.bg_end,
        surface = p.surface,
        surface_alt = p.surface_alt,
        border = p.border,
        text_primary = p.text_primary,
        text_secondary = p.text_secondary,
        text_muted = p.text_muted,
        rust = p.accent_rust,
        rust_soft = p.accent_rust_soft,
        frost = p.accent_frost,
        ok = p.status_ok,
        repos = stats.public_repos,
        stars = stats.total_stars,
        followers = stats.followers,
        live_badge = if stats.is_live {
            xml_escape(&format!("● LIVE ({} events)", stats.recent_events))
        } else {
            "● BASELINE".to_string()
        },
        mono = FONT_MONO,
        sans = FONT_SANS,
    )
}

fn build_language_section(
    stats: &ProfileStats,
    text_secondary: &str,
    track_bg: &str,
) -> (String, String) {
    let total_w = 380.0_f32;
    let mut bar =
        format!(r#"<rect x="480" y="135" width="380" height="8" rx="4" fill="{track_bg}"/>"#);
    let mut legend = String::new();
    let mut x = 480.0_f32;
    let mut legend_x = 860.0_f32;

    for (i, lang) in stats.languages.iter().enumerate() {
        let seg_w = if i + 1 == stats.languages.len() {
            (860.0 - x).max(0.0)
        } else {
            ((lang.percent / 100.0) * total_w).max(6.0)
        };
        let _ = write!(
            bar,
            r#"<rect x="{x:.1}" y="135" width="{seg_w:.1}" height="8" rx="4" fill="{color}"/>"#,
            color = lang.color
        );
        x += seg_w;
    }

    for lang in stats.languages.iter().rev() {
        let label = xml_escape(&format!("{} {:.0}%", lang.name, lang.percent));
        let approx_w = (label.len() as f32 * 5.6) + 18.0;
        let _ = write!(
            legend,
            r#"<text x="{legend_x:.1}" y="128" class="mono" font-size="9" text-anchor="end" fill="{text_secondary}"><tspan fill="{color}">●</tspan> {label}</text>"#,
            color = lang.color
        );
        legend_x -= approx_w;
    }

    (bar, legend)
}

fn build_sparkline_paths(points: &[u32]) -> (String, String, f32, f32) {
    let data: Vec<u32> = if points.len() >= 2 {
        points.to_vec()
    } else {
        vec![30, 45, 55, 42, 68, 72]
    };

    let width = 356.0_f32;
    let pad_x = 12.0_f32;
    let height = 38.0_f32;
    let base_y = 46.0_f32;
    let step_x = width / (data.len() - 1) as f32;

    let mut line = String::new();
    let mut last_x = pad_x;
    let mut last_y = base_y;

    for (i, &val) in data.iter().enumerate() {
        let x = pad_x + step_x * i as f32;
        let norm = (val.clamp(0, 100) as f32) / 100.0;
        let y = base_y - (norm * height);
        if i == 0 {
            let _ = write!(line, "M {x:.1} {y:.1}");
        } else {
            let _ = write!(line, " L {x:.1} {y:.1}");
        }
        last_x = x;
        last_y = y;
    }

    let area = format!("{line} L {last_x:.1} 52 L {pad_x:.1} 52 Z");
    (line, area, last_x, last_y)
}
