#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeMode {
    Dark,
    Light,
}

impl ThemeMode {
    pub const ALL: [Self; 2] = [Self::Dark, Self::Light];

    pub fn suffix(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
        }
    }

    pub fn palette(self) -> Palette {
        match self {
            Self::Dark => Palette {
                bg_start: "#0d1117",
                bg_end: "#111827",
                surface: "#161b22",
                surface_alt: "#1c2330",
                border: "#30363d",
                border_accent: "#f97316",
                text_primary: "#f0f6fc",
                text_secondary: "#94a3b8",
                text_muted: "#64748b",
                accent_rust: "#f97316",
                accent_rust_soft: "#fb923c",
                accent_frost: "#38bdf8",
                accent_ai: "#c084fc",
                status_ok: "#34d399",
                status_danger: "#f87171",
                snow_color: "#e0f2fe",
                keycap_bg: "#1f2937",
                keycap_active: "#f97316",
                track_bg: "#21262d",
                grid_dot: "#263142",
                glass_fill: "#161b22",
                glass_opacity: "0.78",
                glow_opacity: "0.18",
            },
            Self::Light => Palette {
                bg_start: "#f8fafc",
                bg_end: "#eef2f7",
                surface: "#ffffff",
                surface_alt: "#f1f5f9",
                border: "#d0d7de",
                border_accent: "#ea580c",
                text_primary: "#0f172a",
                text_secondary: "#475569",
                text_muted: "#64748b",
                accent_rust: "#ea580c",
                accent_rust_soft: "#f97316",
                accent_frost: "#0284c7",
                accent_ai: "#9333ea",
                status_ok: "#059669",
                status_danger: "#dc2626",
                snow_color: "#7dd3fc",
                keycap_bg: "#e2e8f0",
                keycap_active: "#ea580c",
                track_bg: "#e2e8f0",
                grid_dot: "#cbd5e1",
                glass_fill: "#ffffff",
                glass_opacity: "0.86",
                glow_opacity: "0.12",
            },
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub bg_start: &'static str,
    pub bg_end: &'static str,
    pub surface: &'static str,
    pub surface_alt: &'static str,
    pub border: &'static str,
    pub border_accent: &'static str,
    pub text_primary: &'static str,
    pub text_secondary: &'static str,
    pub text_muted: &'static str,
    pub accent_rust: &'static str,
    pub accent_rust_soft: &'static str,
    pub accent_frost: &'static str,
    pub accent_ai: &'static str,
    pub status_ok: &'static str,
    #[allow(dead_code)]
    pub status_danger: &'static str,
    pub snow_color: &'static str,
    pub keycap_bg: &'static str,
    pub keycap_active: &'static str,
    pub track_bg: &'static str,
    pub grid_dot: &'static str,
    pub glass_fill: &'static str,
    pub glass_opacity: &'static str,
    pub glow_opacity: &'static str,
}
