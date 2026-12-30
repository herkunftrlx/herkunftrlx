#![forbid(unsafe_code)]

mod github;
mod svg;
mod theme;
mod time_ist;

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use github::{ProfileStats, fetch_profile_stats};
use svg::bento::{PROJECTS, render_project_card};
use svg::hero::render_hero;
use svg::misc::{render_divider, render_snake_placeholder};
use svg::socials::{SOCIALS, render_social_pill};
use theme::ThemeMode;
use time_ist::IstanbulTime;

struct Config {
    output_dir: PathBuf,
    username: String,
    offline: bool,
}

fn parse_args() -> Result<Config, String> {
    let mut output_dir = PathBuf::from("../assets");
    let mut username = String::from("herkunftrlx");
    let mut offline = false;

    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--output" => {
                let val = args
                    .next()
                    .ok_or_else(|| "missing path after --output".to_string())?;
                output_dir = PathBuf::from(val);
            }
            "--username" => {
                let val = args
                    .next()
                    .ok_or_else(|| "missing value after --username".to_string())?;
                username = val;
            }
            "--offline" => {
                offline = true;
            }
            other => {
                return Err(format!("unknown argument: {other}"));
            }
        }
    }

    Ok(Config {
        output_dir,
        username,
        offline,
    })
}

fn write_file(dir: &Path, filename: &str, content: &str) -> Result<(), String> {
    let target = dir.join(filename);
    fs::write(&target, content).map_err(|e| format!("failed to write {}: {e}", target.display()))
}

fn main() {
    let cfg = match parse_args() {
        Ok(c) => c,
        Err(err) => {
            eprintln!("error: {err}");
            eprintln!("usage: profile-gen [--output <dir>] [--username <name>] [--offline]");
            std::process::exit(2);
        }
    };

    if let Err(err) = fs::create_dir_all(&cfg.output_dir) {
        eprintln!(
            "error: cannot create output directory {}: {err}",
            cfg.output_dir.display()
        );
        std::process::exit(1);
    }

    let now = IstanbulTime::now();
    let token = env::var("GITHUB_TOKEN").ok();

    let stats = if cfg.offline {
        eprintln!("info: --offline mode enabled, using baseline stats");
        ProfileStats::fallback(&cfg.username)
    } else {
        match fetch_profile_stats(&cfg.username, token.as_deref()) {
            Ok(s) => s,
            Err(err) => {
                eprintln!("warn: GitHub API fetch failed ({err}); falling back to baseline stats");
                ProfileStats::fallback(&cfg.username)
            }
        }
    };

    let mut written = 0_usize;

    for theme in ThemeMode::ALL {
        let sfx = theme.suffix();

        write_file(
            &cfg.output_dir,
            &format!("hero-{sfx}.svg"),
            &render_hero(&stats, &now, theme),
        )
        .expect("write hero svg");
        written += 1;

        write_file(
            &cfg.output_dir,
            &format!("divider-{sfx}.svg"),
            &render_divider(theme),
        )
        .expect("write divider svg");
        written += 1;

        for card in &PROJECTS {
            write_file(
                &cfg.output_dir,
                &format!("card-{}-{sfx}.svg", card.slug),
                &render_project_card(card, &stats, theme),
            )
            .expect("write bento card svg");
            written += 1;
        }

        for platform in &SOCIALS {
            write_file(
                &cfg.output_dir,
                &format!("social-{}-{sfx}.svg", platform.id),
                &render_social_pill(platform, theme),
            )
            .expect("write social pill svg");
            written += 1;
        }

        // Only write initial snake placeholder if Platane/snk has not generated one yet.
        let snake_name = format!("snake-{sfx}.svg");
        if !cfg.output_dir.join(&snake_name).exists() {
            write_file(
                &cfg.output_dir,
                &snake_name,
                &render_snake_placeholder(theme),
            )
            .expect("write snake placeholder svg");
            written += 1;
        }
    }

    println!(
        "generated {written} SVG files into {} (user={}, live={}, repos={}, stars={}, time={})",
        cfg.output_dir.display(),
        stats.username,
        stats.is_live,
        stats.public_repos,
        stats.total_stars,
        now.format_short(),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_safe_svg(name: &str, svg: &str) {
        assert!(
            svg.starts_with(r#"<svg xmlns="http://www.w3.org/2000/svg""#),
            "{name} missing svg root xmlns"
        );
        assert!(
            svg.trim_end().ends_with("</svg>"),
            "{name} missing closing </svg>"
        );
        assert!(!svg.contains("<script"), "{name} must not contain <script>");
        assert!(!svg.contains("@import"), "{name} must not contain @import");
        assert!(
            !svg.contains("https://"),
            "{name} must not contain external https URLs"
        );
        // Only the root xmlns attribute may contain http://.
        let http_count = svg.matches("http://").count();
        assert_eq!(
            http_count, 1,
            "{name} has unexpected http:// count: {http_count}"
        );
    }

    #[test]
    fn all_generated_svgs_satisfy_safety_and_structure_invariants() {
        let stats = ProfileStats::fallback("herkunftrlx");
        let now = IstanbulTime::from_unix_secs(1_798_029_000);

        for theme in ThemeMode::ALL {
            let sfx = theme.suffix();
            assert_safe_svg(&format!("hero-{sfx}"), &render_hero(&stats, &now, theme));
            assert_safe_svg(&format!("divider-{sfx}"), &render_divider(theme));
            assert_safe_svg(&format!("snake-{sfx}"), &render_snake_placeholder(theme));

            for card in &PROJECTS {
                assert_safe_svg(
                    &format!("card-{}-{sfx}", card.slug),
                    &render_project_card(card, &stats, theme),
                );
            }
            for platform in &SOCIALS {
                assert_safe_svg(
                    &format!("social-{}-{sfx}", platform.id),
                    &render_social_pill(platform, theme),
                );
            }
        }
    }

    #[test]
    fn tricolor_palette_present_and_legacy_orange_removed() {
        let stats = ProfileStats::fallback("herkunftrlx");
        let now = IstanbulTime::from_unix_secs(1_798_029_000);

        for theme in ThemeMode::ALL {
            let sfx = theme.suffix();
            let mut items = vec![
                (format!("hero-{sfx}"), render_hero(&stats, &now, theme)),
                (format!("divider-{sfx}"), render_divider(theme)),
            ];
            for card in &PROJECTS {
                items.push((
                    format!("card-{}-{sfx}", card.slug),
                    render_project_card(card, &stats, theme),
                ));
            }
            for (name, svg) in items {
                let lower = svg.to_ascii_lowercase();
                assert!(lower.contains("#ffffff"), "{name} missing #ffffff");
                assert!(lower.contains("#0032a0"), "{name} missing #0032a0");
                assert!(lower.contains("#da291c"), "{name} missing #da291c");
                assert!(
                    !lower.contains("#f97316"),
                    "{name} still contains legacy #f97316"
                );
                assert!(
                    !lower.contains("#ea580c"),
                    "{name} still contains legacy #ea580c"
                );
            }
        }
    }

    #[test]
    fn hero_and_bento_hide_zero_stars_and_show_nonzero_stars() {
        let now = IstanbulTime::from_unix_secs(1_798_029_000);
        let zero_stats = ProfileStats::fallback("herkunftrlx");

        let hero_zero = render_hero(&zero_stats, &now, ThemeMode::Dark);
        assert!(hero_zero.contains("EDITION: 2024"));
        assert!(!hero_zero.contains("STARS: 0"));

        let card_zero = render_project_card(&PROJECTS[0], &zero_stats, ThemeMode::Dark);
        assert!(card_zero.contains("Rust  •  MIT"));
        assert!(!card_zero.contains(">0</text>"));

        let mut starred = ProfileStats::fallback("herkunftrlx");
        starred.total_stars = 7;
        starred.repo_stars.insert("guardrail-rs".to_string(), 4);

        let hero_starred = render_hero(&starred, &now, ThemeMode::Dark);
        assert!(hero_starred.contains("STARS: 7"));

        let card_starred = render_project_card(&PROJECTS[0], &starred, ThemeMode::Dark);
        assert!(card_starred.contains(">4</text>"));
        assert!(!card_starred.contains("Rust  •  MIT"));
    }

    #[test]
    fn hero_omits_exact_os_build_and_misleading_unsafe_claim() {
        let stats = ProfileStats::fallback("herkunftrlx");
        let now = IstanbulTime::from_unix_secs(1_798_029_000);

        for theme in ThemeMode::ALL {
            let hero = render_hero(&stats, &now, theme);
            assert!(hero.contains("[OK] Zero GC • 0 C++"));
            assert!(hero.contains("OS: Windows 11 x64"));
            assert!(!hero.contains("0 unsafe"));
            assert!(!hero.contains("26300.9974"));
        }
    }
}
