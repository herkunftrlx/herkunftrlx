use std::fmt::Write as _;

use crate::github::ProfileStats;
use crate::svg::{FONT_MONO, FONT_SANS, xml_escape};
use crate::theme::ThemeMode;
use crate::time_ist::{IstanbulTime, Season};

pub fn render_hero(stats: &ProfileStats, now: &IstanbulTime, theme: ThemeMode) -> String {
    let p = theme.palette();
    let season = now.season();
    let season_label = season.label_en();
    let clock_label = xml_escape(&format!("{} • {}", now.format_clock(), season_label));
    let stats_line = xml_escape(&if stats.total_stars > 0 {
        format!(
            "REPOS: {}  •  STARS: {}",
            stats.public_repos, stats.total_stars
        )
    } else {
        format!("REPOS: {}  •  EDITION: 2024", stats.public_repos)
    });
    let title_text = xml_escape("Deniz Ilgaz — AI Mühendisi & Sistem Programcısı (Rust)");

    let (cursor_fill, prog_start, name_stops, rs_prefix_fill, combo_stroke, dot_fill, dot_stroke, dot_stroke_w, manifesto_outline) =
        match theme {
            ThemeMode::Dark => (
                p.flag_white,
                p.flag_white,
                format!(
                    r##"<stop offset="0%" stop-color="{w}"/><stop offset="45%" stop-color="{w}"/><stop offset="74%" stop-color="#5c92ff"/><stop offset="100%" stop-color="#ef473a"/>"##,
                    w = p.flag_white
                ),
                p.text_primary,
                p.flag_white,
                p.flag_white,
                p.flag_blue,
                "2.2",
                String::new(),
            ),
            ThemeMode::Light => (
                p.flag_blue,
                "#94b8ff",
                format!(
                    r##"<stop offset="0%" stop-color="#0f172a"/><stop offset="48%" stop-color="{b}"/><stop offset="100%" stop-color="{r}"/>"##,
                    b = p.flag_blue,
                    r = p.flag_red
                ),
                p.blue_text,
                p.flag_red,
                p.flag_blue,
                "#bfdbfe",
                "2",
                format!(
                    r#"<rect x="28" y="202" width="4.5" height="98" rx="2" fill="none" stroke="{border}" stroke-width="0.6"/>"#,
                    border = p.border
                ),
            ),
        };
    let seek_start = if theme == ThemeMode::Dark {
        p.flag_white
    } else {
        "#5c92ff"
    };
    let top_hairline_sep = if theme == ThemeMode::Light {
        format!(
            r#"<line x1="0" y1="2.8" x2="300" y2="2.8" stroke="{border}" stroke-width="0.6"/>"#,
            border = p.border
        )
    } else {
        String::new()
    };

    let snow_layer = build_snow_layer(season, p.snow_color, p.blue_text, p.red_text);
    let eq_bars = build_equalizer_bars();
    let season_icon = build_season_icon(season, p.blue_text, p.red_text);

    let mut out = String::with_capacity(15_000);
    let _ = write!(
        out,
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="900" height="360" viewBox="0 0 900 360" role="img" aria-label="{title_text}">
  <title>{title_text}</title>
  <defs>
    <linearGradient id="hero-bg" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="{bg_start}"/>
      <stop offset="100%" stop-color="{bg_end}"/>
    </linearGradient>
    <radialGradient id="glow-white" cx="50%" cy="4%" r="48%">
      <stop offset="0%" stop-color="{flag_white}" stop-opacity="{glow_white_op}"/>
      <stop offset="100%" stop-color="{flag_white}" stop-opacity="0"/>
    </radialGradient>
    <radialGradient id="glow-blue" cx="84%" cy="32%" r="52%">
      <stop offset="0%" stop-color="{flag_blue}" stop-opacity="{glow_blue_op}"/>
      <stop offset="100%" stop-color="{flag_blue}" stop-opacity="0"/>
    </radialGradient>
    <radialGradient id="glow-red" cx="12%" cy="90%" r="46%">
      <stop offset="0%" stop-color="{flag_red}" stop-opacity="{glow_red_op}"/>
      <stop offset="100%" stop-color="{flag_red}" stop-opacity="0"/>
    </radialGradient>
    <linearGradient id="name-grad" x1="0" y1="0" x2="1" y2="0">
      {name_stops}
    </linearGradient>
    <linearGradient id="eq-grad" x1="0" y1="1" x2="0" y2="0">
      <stop offset="0%" stop-color="{flag_red}"/>
      <stop offset="35%" stop-color="{flag_red}"/>
      <stop offset="50%" stop-color="{flag_blue}"/>
      <stop offset="68%" stop-color="{blue_bright}"/>
      <stop offset="100%" stop-color="{flag_white}"/>
    </linearGradient>
    <linearGradient id="seek-grad" x1="0" y1="0" x2="1" y2="0">
      <stop offset="0%" stop-color="{seek_start}"/>
      <stop offset="50%" stop-color="{flag_blue}"/>
      <stop offset="100%" stop-color="{flag_red}"/>
    </linearGradient>
    <linearGradient id="prog-grad" x1="0" y1="0" x2="1" y2="0">
      <stop offset="0%" stop-color="{prog_start}"/>
      <stop offset="50%" stop-color="{flag_blue}"/>
      <stop offset="100%" stop-color="{flag_red}"/>
    </linearGradient>
    <pattern id="dot-grid" width="22" height="22" patternUnits="userSpaceOnUse">
      <circle cx="2" cy="2" r="0.9" fill="{grid_dot}" opacity="0.52"/>
    </pattern>
    <clipPath id="hero-clip">
      <rect x="1" y="1" width="898" height="358" rx="15"/>
    </clipPath>
    <clipPath id="subtitle-clip">
      <rect x="28" y="158" width="504" height="30"/>
    </clipPath>
    <clipPath id="manifesto-bar-clip">
      <rect x="28" y="202" width="4.5" height="98" rx="2"/>
    </clipPath>
  </defs>
  <style>
    .mono {{ font-family: {mono}; }}
    .sans {{ font-family: {sans}; }}
    @keyframes snowFall {{
      0% {{ transform: translateY(-20px) translateX(0px); opacity: 0; }}
      10% {{ opacity: var(--op, 0.5); }}
      50% {{ transform: translateY(185px) translateX(10px); opacity: var(--op, 0.5); }}
      90% {{ opacity: var(--op, 0.45); }}
      100% {{ transform: translateY(380px) translateX(-6px); opacity: 0; }}
    }}
    .flake {{ animation: snowFall var(--dur, 11s) linear var(--delay, 0s) infinite; }}
    @keyframes blink {{
      0%, 48% {{ opacity: 1; }}
      50%, 100% {{ opacity: 0; }}
    }}
    .cursor {{ animation: blink 1.05s steps(1, end) infinite; }}
    @keyframes pulseDot {{
      0%, 100% {{ opacity: 1; transform: scale(1); }}
      50% {{ opacity: 0.45; transform: scale(0.82); }}
    }}
    .live-dot {{ transform-box: fill-box; transform-origin: center; animation: pulseDot 2.1s ease-in-out infinite; }}
    @keyframes buildSweep {{
      0% {{ transform: scaleX(0.18); }}
      55% {{ transform: scaleX(1); }}
      88% {{ transform: scaleX(1); }}
      100% {{ transform: scaleX(0.18); }}
    }}
    .build-bar {{ transform-box: fill-box; transform-origin: left center; animation: buildSweep 6.4s ease-in-out infinite; }}
    @keyframes cycle1 {{
      0%, 27% {{ opacity: 1; transform: translateY(0px); }}
      31%, 33% {{ opacity: 0; transform: translateY(-12px); }}
      34%, 95% {{ opacity: 0; transform: translateY(12px); }}
      99%, 100% {{ opacity: 1; transform: translateY(0px); }}
    }}
    @keyframes cycle2 {{
      0%, 31% {{ opacity: 0; transform: translateY(12px); }}
      35%, 60% {{ opacity: 1; transform: translateY(0px); }}
      64%, 100% {{ opacity: 0; transform: translateY(-12px); }}
    }}
    @keyframes cycle3 {{
      0%, 64% {{ opacity: 0; transform: translateY(12px); }}
      68%, 94% {{ opacity: 1; transform: translateY(0px); }}
      98%, 100% {{ opacity: 0; transform: translateY(-12px); }}
    }}
    .sub1 {{ animation: cycle1 9.6s ease-in-out infinite; }}
    .sub2 {{ animation: cycle2 9.6s ease-in-out infinite; }}
    .sub3 {{ animation: cycle3 9.6s ease-in-out infinite; }}
    @keyframes eqA {{ 0%, 100% {{ transform: scaleY(0.24); }} 50% {{ transform: scaleY(0.96); }} }}
    @keyframes eqB {{ 0%, 100% {{ transform: scaleY(0.68); }} 40% {{ transform: scaleY(0.22); }} 80% {{ transform: scaleY(0.92); }} }}
    @keyframes eqC {{ 0%, 100% {{ transform: scaleY(0.35); }} 35% {{ transform: scaleY(0.88); }} 70% {{ transform: scaleY(0.28); }} }}
    .eq {{ transform-box: fill-box; transform-origin: bottom center; }}
    .eq-a {{ animation: eqA var(--ed, 1.15s) ease-in-out var(--el, 0s) infinite; }}
    .eq-b {{ animation: eqB var(--ed, 1.35s) ease-in-out var(--el, 0s) infinite; }}
    .eq-c {{ animation: eqC var(--ed, 1.05s) ease-in-out var(--el, 0s) infinite; }}
    @keyframes audioSeek {{
      0% {{ transform: translateX(0px); }}
      100% {{ transform: translateX(258px); }}
    }}
    .seek-dot {{ animation: audioSeek 14s linear infinite; }}
    @keyframes audioFill {{
      0% {{ transform: scaleX(0.02); }}
      100% {{ transform: scaleX(1); }}
    }}
    .seek-fill {{ transform-box: fill-box; transform-origin: left center; animation: audioFill 14s linear infinite; }}
    @keyframes keyW {{ 0%, 14% {{ fill: {flag_blue}; stroke: #4d88ff; }} 18%, 100% {{ fill: {key_bg}; stroke: {border}; }} }}
    @keyframes keyA {{ 20%, 34% {{ fill: {flag_blue}; stroke: #4d88ff; }} 38%, 100% {{ fill: {key_bg}; stroke: {border}; }} }}
    @keyframes keyS {{ 40%, 54% {{ fill: {flag_blue}; stroke: #4d88ff; }} 58%, 100% {{ fill: {key_bg}; stroke: {border}; }} }}
    @keyframes keyD {{ 60%, 74% {{ fill: {flag_blue}; stroke: #4d88ff; }} 78%, 100% {{ fill: {key_bg}; stroke: {border}; }} }}
    @keyframes ktW {{ 0%, 14% {{ fill: {flag_white}; }} 18%, 100% {{ fill: {text_primary}; }} }}
    @keyframes ktA {{ 20%, 34% {{ fill: {flag_white}; }} 38%, 100% {{ fill: {text_primary}; }} }}
    @keyframes ktS {{ 40%, 54% {{ fill: {flag_white}; }} 58%, 100% {{ fill: {text_primary}; }} }}
    @keyframes ktD {{ 60%, 74% {{ fill: {flag_white}; }} 78%, 100% {{ fill: {text_primary}; }} }}
    @keyframes comboGlow {{ 0%, 76% {{ stroke: {border}; fill: {surface_alt}; }} 82%, 95% {{ stroke: {combo_stroke}; fill: {flag_red}; }} 100% {{ stroke: {border}; fill: {surface_alt}; }} }}
    @keyframes comboText {{ 0%, 76% {{ fill: {text_primary}; }} 82%, 95% {{ fill: {flag_white}; }} 100% {{ fill: {text_primary}; }} }}
    @keyframes lmbClick {{ 0%, 62% {{ fill: {key_bg}; }} 66%, 75% {{ fill: {flag_red}; }} 79%, 100% {{ fill: {key_bg}; }} }}
    .k-w {{ animation: keyW 4.8s ease-in-out infinite; }}
    .k-a {{ animation: keyA 4.8s ease-in-out infinite; }}
    .k-s {{ animation: keyS 4.8s ease-in-out infinite; }}
    .k-d {{ animation: keyD 4.8s ease-in-out infinite; }}
    .kt-w {{ animation: ktW 4.8s ease-in-out infinite; }}
    .kt-a {{ animation: ktA 4.8s ease-in-out infinite; }}
    .kt-s {{ animation: ktS 4.8s ease-in-out infinite; }}
    .kt-d {{ animation: ktD 4.8s ease-in-out infinite; }}
    .k-combo {{ animation: comboGlow 4.8s ease-in-out infinite; }}
    .kt-combo {{ animation: comboText 4.8s ease-in-out infinite; }}
    .m-lmb {{ animation: lmbClick 4.8s ease-in-out infinite; }}
  </style>

  <!-- Main Window Base -->
  <rect x="0.5" y="0.5" width="899" height="359" rx="16" fill="url(#hero-bg)" stroke="{border}" stroke-width="1"/>
  <g clip-path="url(#hero-clip)">
    <rect x="0" y="0" width="900" height="360" fill="url(#dot-grid)"/>
    <rect x="0" y="0" width="900" height="360" fill="url(#glow-white)"/>
    <rect x="0" y="0" width="900" height="360" fill="url(#glow-blue)"/>
    <rect x="0" y="0" width="900" height="360" fill="url(#glow-red)"/>

    <!-- Ambient snow-overlay particles -->
    {snow_layer}

    <!-- Top Chrome Bar -->
    <rect x="0" y="0" width="900" height="40" fill="{surface}" fill-opacity="0.88"/>
    <rect x="0" y="0" width="300" height="2.5" fill="{flag_white}"/>
    <rect x="300" y="0" width="300" height="2.5" fill="{flag_blue}"/>
    <rect x="600" y="0" width="300" height="2.5" fill="{flag_red}"/>
    {top_hairline_sep}
    <line x1="0" y1="40" x2="900" y2="40" stroke="{border}" stroke-width="1"/>
    <circle cx="24" cy="21" r="5.2" fill="{flag_white}" stroke="{border}" stroke-width="0.9"/>
    <circle cx="42" cy="21" r="5.2" fill="{flag_blue}" stroke="{blue_bright}" stroke-width="0.8"/>
    <circle cx="60" cy="21" r="5.2" fill="{flag_red}"/>
    <text x="80" y="25" class="mono" font-size="11.5" fill="{text_secondary}">deniz@herkunftrlx:~/profile</text>
    <rect x="284" y="11" width="136" height="20" rx="10" fill="{surface_alt}" stroke="{border}" stroke-width="1"/>
    <text x="352" y="25" class="mono" font-size="9.5" text-anchor="middle" fill="{blue_text}">rust-2024 • release</text>

    <!-- Dynamic Istanbul Clock & Season Pill -->
    <rect x="698" y="10" width="180" height="22" rx="11" fill="{surface_alt}" stroke="{border}" stroke-width="1"/>
    <g transform="translate(712, 21)">{season_icon}</g>
    <text x="726" y="25" class="mono" font-size="10.2" fill="{text_primary}">{clock_label}</text>

    <!-- Left Main Column: Terminal + Hero Identity + Manifesto -->
    <text x="28" y="68" class="mono" font-size="11.5" fill="{text_secondary}">
      <tspan fill="{flag_red}" font-weight="700">$</tspan>
      <tspan fill="{text_primary}"> cargo run --release --bin deniz-ilgaz</tspan><tspan class="cursor" fill="{cursor_fill}"> ▋</tspan>
    </text>

    <!-- Build Status Row -->
    <text x="28" y="91" class="mono" font-size="10.2" fill="{text_muted}">Compiling herkunftrlx v20.0.0</text>
    <rect x="234" y="85" width="106" height="5" rx="2.5" fill="{track_bg}"/>
    <rect x="234" y="85" width="106" height="5" rx="2.5" fill="url(#prog-grad)" class="build-bar"/>
    <text x="350" y="91" class="mono" font-size="10.2" fill="{blue_text}" font-weight="600">[OK] Zero GC • 0 C++</text>

    <!-- Hero Title & Handle Pill -->
    <text x="28" y="140" class="sans" font-size="38" font-weight="800" fill="url(#name-grad)" letter-spacing="-0.8">Deniz Ilgaz</text>
    <rect x="262" y="114" width="114" height="24" rx="12" fill="{surface}" fill-opacity="{glass_op}" stroke="{border}" stroke-width="1"/>
    <text x="319" y="130" class="mono" font-size="11" text-anchor="middle" fill="{blue_text}">@herkunftrlx</text>

    <!-- Dual-Culture Cycling Subtitle (Clipped Zero-Overlap) -->
    <g clip-path="url(#subtitle-clip)">
      <text x="28" y="178" class="mono sub1" font-size="12.2" font-weight="600" fill="{text_primary}">
        <tspan fill="{red_text}">TR //</tspan> AI Mühendisi &amp; Sistem Programcısı
      </text>
      <text x="28" y="178" class="mono sub2" font-size="12.2" font-weight="600" fill="{text_primary}">
        <tspan fill="{blue_text}">RU //</tspan> ИИ-инженер и системный программист
      </text>
      <text x="28" y="178" class="mono sub3" font-size="11.6" font-weight="600" fill="{text_primary}">
        <tspan fill="{rs_prefix_fill}">RS //</tspan> impl Engineer for Deniz &#123; const CPP: bool = false; &#125;
      </text>
    </g>

    <!-- Glass Manifesto Quote Card -->
    <rect x="28" y="202" width="504" height="98" rx="12" fill="{glass_fill}" fill-opacity="{glass_op}" stroke="{border}" stroke-width="1"/>
    <g clip-path="url(#manifesto-bar-clip)">
      <rect x="28" y="202" width="4.5" height="32.7" fill="{flag_white}"/>
      <rect x="28" y="234.7" width="4.5" height="32.6" fill="{flag_blue}"/>
      <rect x="28" y="267.3" width="4.5" height="32.7" fill="{flag_red}"/>
    </g>
    {manifesto_outline}
    <text x="44" y="226" class="sans" font-size="11.6" fill="{text_primary}">&quot;C++&apos;ın bellek hataları yeterince eziyet etti.</text>
    <text x="44" y="246" class="sans" font-size="11.6" fill="{text_secondary}">Devir değişiyor, modern davranman gerekir. Geleneklerini reddet —</text>
    <text x="44" y="266" class="sans" font-size="11.6" fill="{text_secondary}">C++&apos;ı terk et. Popüler olması iyi olduğu anlamına gelmiyor.</text>
    <text x="44" y="286" class="sans" font-size="11.6" font-weight="600" fill="{red_text}">Linux çekirdeğine bile kabul gördü.&quot;</text>

    <!-- Right Overlay 1: rs-music-overlay -->
    <rect x="554" y="54" width="318" height="110" rx="12" fill="{glass_fill}" fill-opacity="{glass_op}" stroke="{border}" stroke-width="1"/>
    <g transform="translate(570, 68)">
      <path d="M9 1V9.5A2.5 2.5 0 1 1 7.5 7.2V3.2L3 4.3V10.5A2.5 2.5 0 1 1 1.5 8.2V2.6L9 1Z" fill="{flag_red}"/>
    </g>
    <text x="588" y="79" class="mono" font-size="11.2" font-weight="700" fill="{text_primary}">rs-music-overlay</text>
    <rect x="768" y="65" width="90" height="18" rx="9" fill="{surface_alt}" stroke="{border}" stroke-width="1"/>
    <text x="813" y="77.5" class="mono" font-size="8.6" text-anchor="middle" fill="{blue_text}">click-through</text>
    <text x="570" y="96" class="mono" font-size="9.5" fill="{text_muted}">Spotify • Audio Stream Active</text>
    <rect x="566" y="102" width="294" height="40" rx="7" fill="{well_bg}" stroke="{border}" stroke-width="0.7"/>
    <g transform="translate(576, 106)">{eq_bars}</g>
    <rect x="570" y="148" width="286" height="4" rx="2" fill="{track_bg}"/>
    <rect x="570" y="148" width="286" height="4" rx="2" fill="url(#seek-grad)" class="seek-fill"/>
    <circle cx="570" cy="150" r="3.6" fill="{flag_white}" stroke="{flag_red}" stroke-width="1.4" class="seek-dot"/>

    <!-- Right Overlay 2: rs-input-overlay -->
    <rect x="554" y="176" width="318" height="124" rx="12" fill="{glass_fill}" fill-opacity="{glass_op}" stroke="{border}" stroke-width="1"/>
    <g transform="translate(569, 190)">
      <rect x="0" y="1" width="14" height="10" rx="2" fill="none" stroke="{blue_text}" stroke-width="1.4"/>
      <rect x="2.5" y="3.5" width="2" height="1.8" rx="0.4" fill="{blue_text}"/>
      <rect x="6" y="3.5" width="2" height="1.8" rx="0.4" fill="{blue_text}"/>
      <rect x="9.5" y="3.5" width="2" height="1.8" rx="0.4" fill="{blue_text}"/>
      <rect x="3.5" y="7" width="7" height="1.6" rx="0.5" fill="{blue_text}"/>
    </g>
    <text x="590" y="200" class="mono" font-size="11.2" font-weight="700" fill="{text_primary}">rs-input-overlay</text>
    <rect x="762" y="186" width="96" height="18" rx="9" fill="{surface_alt}" stroke="{border}" stroke-width="1"/>
    <text x="810" y="198.5" class="mono" font-size="8.6" text-anchor="middle" fill="{red_text}">anti-cheat safe</text>

    <!-- Mechanical WASD Cluster -->
    <g transform="translate(572, 222)">
      <rect x="38" y="0" width="32" height="26" rx="5" fill="{key_bg}" stroke="{border}" stroke-width="1.2" class="k-w"/>
      <text x="54" y="17" class="mono kt-w" font-size="11.5" font-weight="700" text-anchor="middle" fill="{text_primary}">W</text>
      <rect x="0" y="32" width="32" height="26" rx="5" fill="{key_bg}" stroke="{border}" stroke-width="1.2" class="k-a"/>
      <text x="16" y="49" class="mono kt-a" font-size="11.5" font-weight="700" text-anchor="middle" fill="{text_primary}">A</text>
      <rect x="38" y="32" width="32" height="26" rx="5" fill="{key_bg}" stroke="{border}" stroke-width="1.2" class="k-s"/>
      <text x="54" y="49" class="mono kt-s" font-size="11.5" font-weight="700" text-anchor="middle" fill="{text_primary}">S</text>
      <rect x="76" y="32" width="32" height="26" rx="5" fill="{key_bg}" stroke="{border}" stroke-width="1.2" class="k-d"/>
      <text x="92" y="49" class="mono kt-d" font-size="11.5" font-weight="700" text-anchor="middle" fill="{text_primary}">D</text>
    </g>

    <!-- Shortcut Combo & Mini Mouse -->
    <g transform="translate(700, 224)">
      <text x="0" y="10" class="mono" font-size="8.5" fill="{text_muted}">TASK MGR HABIT</text>
      <rect x="0" y="18" width="112" height="24" rx="5" fill="{surface_alt}" stroke="{border}" stroke-width="1.1" class="k-combo"/>
      <text x="56" y="34" class="mono kt-combo" font-size="9.2" font-weight="700" text-anchor="middle" fill="{text_primary}">Ctrl+Shift+Esc</text>
      <text x="0" y="55" class="mono" font-size="8.5" fill="{blue_text}">● 0 ban reports</text>

      <!-- Mini Vector Mouse -->
      <g transform="translate(124, 2)">
        <rect x="0" y="0" width="30" height="46" rx="13" fill="{surface_alt}" stroke="{border}" stroke-width="1.3"/>
        <path d="M1 14 Q1 1 14.5 1 L14.5 19 L1 19 Z" fill="{key_bg}" class="m-lmb"/>
        <line x1="15" y1="1" x2="15" y2="19" stroke="{border}" stroke-width="1.1"/>
        <line x1="1" y1="19" x2="29" y2="19" stroke="{border}" stroke-width="1.1"/>
        <rect x="13" y="6" width="4" height="8" rx="2" fill="{flag_red}"/>
      </g>
    </g>

    <!-- Bottom TUI Status Bar -->
    <rect x="0" y="320" width="900" height="40" fill="{surface}" fill-opacity="0.9"/>
    <line x1="0" y1="320" x2="900" y2="320" stroke="{border}" stroke-width="1"/>
    <circle cx="28" cy="340" r="4.5" fill="{dot_fill}" stroke="{dot_stroke}" stroke-width="{dot_stroke_w}" class="live-dot"/>
    <text x="41" y="344" class="mono" font-size="10.2" font-weight="600" fill="{text_primary}">ONLINE • İSTANBUL</text>
    <text x="206" y="344" class="mono" font-size="10.2" fill="{text_secondary}">OS: Windows 11 x64</text>
    <text x="418" y="344" class="mono" font-size="10.2" fill="{text_secondary}">{stats_line}</text>
    <rect x="744" y="329" width="134" height="22" rx="11" fill="{surface_alt}" stroke="{border_accent}" stroke-width="1"/>
    <text x="811" y="344" class="mono" font-size="9.6" font-weight="700" text-anchor="middle" fill="{red_text}">ZERO-COST • RIIR</text>
  </g>
</svg>
"##,
        bg_start = p.bg_start,
        bg_end = p.bg_end,
        surface = p.surface,
        surface_alt = p.surface_alt,
        well_bg = p.well_bg,
        border = p.border,
        border_accent = p.border_accent,
        text_primary = p.text_primary,
        text_secondary = p.text_secondary,
        text_muted = p.text_muted,
        flag_white = p.flag_white,
        flag_blue = p.flag_blue,
        flag_red = p.flag_red,
        blue_bright = p.blue_bright,
        blue_text = p.blue_text,
        red_text = p.red_text,
        key_bg = p.keycap_bg,
        track_bg = p.track_bg,
        grid_dot = p.grid_dot,
        glass_fill = p.glass_fill,
        glass_op = p.glass_opacity,
        glow_white_op = p.glow_white_opacity,
        glow_blue_op = p.glow_blue_opacity,
        glow_red_op = p.glow_red_opacity,
        mono = FONT_MONO,
        sans = FONT_SANS,
    );
    out
}

fn build_snow_layer(season: Season, snow_color: &str, blue: &str, red: &str) -> String {
    let flakes: [(u16, f32, f32, f32, f32, bool); 24] = [
        (36, 2.2, 0.42, 10.5, 0.0, true),
        (78, 1.5, 0.30, 13.0, -4.0, false),
        (124, 3.0, 0.36, 9.8, -2.5, true),
        (168, 1.6, 0.28, 14.2, -7.0, false),
        (214, 2.4, 0.46, 11.4, -1.2, false),
        (256, 3.2, 0.38, 10.0, -5.8, true),
        (304, 1.5, 0.26, 13.6, -9.1, false),
        (348, 2.0, 0.40, 12.1, -3.4, false),
        (392, 2.8, 0.42, 9.4, -6.2, true),
        (438, 1.6, 0.25, 14.8, -1.8, false),
        (482, 2.2, 0.44, 11.0, -8.5, false),
        (524, 3.0, 0.36, 10.6, -4.7, true),
        (568, 1.5, 0.28, 13.2, -2.1, false),
        (612, 2.4, 0.46, 11.8, -6.9, false),
        (654, 3.4, 0.40, 9.2, -3.0, true),
        (696, 1.6, 0.28, 14.0, -10.2, false),
        (738, 2.2, 0.44, 10.8, -5.1, false),
        (782, 2.8, 0.38, 12.4, -1.5, true),
        (824, 1.6, 0.30, 13.8, -7.8, false),
        (864, 2.5, 0.48, 9.9, -4.2, true),
        (190, 1.8, 0.28, 12.8, -11.0, false),
        (416, 1.9, 0.30, 11.6, -9.7, false),
        (634, 1.7, 0.32, 13.4, -8.1, false),
        (802, 2.0, 0.34, 10.4, -6.4, false),
    ];

    let color = match season {
        Season::Winter => snow_color,
        Season::Spring | Season::Summer => blue,
        Season::Autumn => red,
    };

    let mut buf = String::new();
    for (x, r, op, dur, delay, crisp) in flakes {
        if crisp && season == Season::Winter {
            let s = r * 1.45;
            let _ = write!(
                buf,
                r#"<g class="flake" style="--op:{op:.2};--dur:{dur:.1}s;--delay:{delay:.1}s"><g transform="translate({x},0)" stroke="{color}" stroke-width="1" stroke-linecap="round"><line x1="0" y1="{ns:.1}" x2="0" y2="{s:.1}"/><line x1="{ns:.1}" y1="0" x2="{s:.1}" y2="0"/><line x1="{nd:.1}" y1="{nd:.1}" x2="{d:.1}" y2="{d:.1}"/><line x1="{nd:.1}" y1="{d:.1}" x2="{d:.1}" y2="{nd:.1}"/></g></g>"#,
                ns = -s,
                d = s * 0.72,
                nd = -s * 0.72,
            );
        } else {
            let _ = write!(
                buf,
                r#"<circle class="flake" cx="{x}" cy="0" r="{r:.1}" fill="{color}" style="--op:{op:.2};--dur:{dur:.1}s;--delay:{delay:.1}s"/>"#
            );
        }
    }
    buf
}

fn build_equalizer_bars() -> String {
    let classes = [
        ("eq-a", 1.05, 0.00),
        ("eq-b", 1.25, 0.14),
        ("eq-c", 0.95, 0.28),
        ("eq-a", 1.38, 0.06),
        ("eq-b", 1.08, 0.34),
        ("eq-c", 1.30, 0.18),
        ("eq-a", 0.92, 0.42),
        ("eq-b", 1.44, 0.10),
        ("eq-c", 1.12, 0.24),
        ("eq-a", 1.28, 0.36),
        ("eq-b", 1.00, 0.04),
        ("eq-c", 1.34, 0.22),
        ("eq-a", 1.16, 0.30),
        ("eq-b", 1.22, 0.12),
    ];

    let mut buf = String::new();
    for (i, (cls, dur, delay)) in classes.iter().enumerate() {
        let x = i * 20;
        let _ = write!(
            buf,
            r#"<rect x="{x}" y="0" width="13" height="32" rx="3" fill="url(#eq-grad)" class="eq {cls}" style="--ed:{dur:.2}s;--el:-{delay:.2}s"/>"#
        );
    }
    buf
}

fn build_season_icon(season: Season, blue: &str, red: &str) -> String {
    match season {
        Season::Winter => format!(
            r#"<g stroke="{blue}" stroke-width="1.2" stroke-linecap="round"><line x1="0" y1="-5" x2="0" y2="5"/><line x1="-5" y1="0" x2="5" y2="0"/><line x1="-3.5" y1="-3.5" x2="3.5" y2="3.5"/><line x1="-3.5" y1="3.5" x2="3.5" y2="-3.5"/></g>"#
        ),
        Season::Summer => format!(r#"<circle cx="0" cy="0" r="4.2" fill="{red}"/>"#),
        Season::Spring => format!(
            r#"<circle cx="0" cy="0" r="4" fill="none" stroke="{blue}" stroke-width="1.4"/><circle cx="0" cy="0" r="1.6" fill="{red}"/>"#
        ),
        Season::Autumn => format!(r#"<path d="M-4 3 Q0 -5 4 0 Q1 5 -4 3Z" fill="{red}"/>"#),
    }
}
