pub const FLAG_WHITE: &str = "#ffffff";
pub const FLAG_BLUE: &str = "#0032a0";
pub const FLAG_RED: &str = "#da291c";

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
                bg_start: "#0b0f19",
                bg_end: "#11192e",
                surface: "#131a29",
                surface_alt: "#192338",
                well_bg: "#0c1322",
                border: "#27344f",
                border_accent: FLAG_RED,
                text_primary: FLAG_WHITE,
                text_secondary: "#cbd5e1",
                text_muted: "#7e90b0",
                flag_white: FLAG_WHITE,
                flag_blue: FLAG_BLUE,
                flag_red: FLAG_RED,
                blue_bright: "#2563eb",
                blue_text: "#6ba0ff",
                red_text: "#f25f55",
                snow_color: FLAG_WHITE,
                keycap_bg: "#1b253b",
                track_bg: "#1e2940",
                grid_dot: "#2b3b5c",
                glass_fill: "#121928",
                glass_opacity: "0.82",
                glow_white_opacity: "0.07",
                glow_blue_opacity: "0.34",
                glow_red_opacity: "0.19",
            },
            Self::Light => Palette {
                bg_start: FLAG_WHITE,
                bg_end: "#eef3fb",
                surface: FLAG_WHITE,
                surface_alt: "#edf2fa",
                well_bg: "#e3ecf9",
                border: "#cbd7ec",
                border_accent: FLAG_RED,
                text_primary: "#0f172a",
                text_secondary: "#3b4c6b",
                text_muted: "#617394",
                flag_white: FLAG_WHITE,
                flag_blue: FLAG_BLUE,
                flag_red: FLAG_RED,
                blue_bright: "#1d56d8",
                blue_text: FLAG_BLUE,
                red_text: FLAG_RED,
                snow_color: "#4a80f0",
                keycap_bg: "#e4ecf8",
                track_bg: "#dce6f5",
                grid_dot: "#c3d2ea",
                glass_fill: FLAG_WHITE,
                glass_opacity: "0.90",
                glow_white_opacity: "0.25",
                glow_blue_opacity: "0.13",
                glow_red_opacity: "0.09",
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
    pub well_bg: &'static str,
    pub border: &'static str,
    pub border_accent: &'static str,
    pub text_primary: &'static str,
    pub text_secondary: &'static str,
    pub text_muted: &'static str,
    pub flag_white: &'static str,
    pub flag_blue: &'static str,
    pub flag_red: &'static str,
    pub blue_bright: &'static str,
    pub blue_text: &'static str,
    pub red_text: &'static str,
    pub snow_color: &'static str,
    pub keycap_bg: &'static str,
    pub track_bg: &'static str,
    pub grid_dot: &'static str,
    pub glass_fill: &'static str,
    pub glass_opacity: &'static str,
    pub glow_white_opacity: &'static str,
    pub glow_blue_opacity: &'static str,
    pub glow_red_opacity: &'static str,
}
