use serde::Deserialize;
use std::collections::BTreeMap;
use std::io::Write;
use std::process::{Command, Stdio};

pub const FEATURED_REPOS: [&str; 4] = [
    "snow-overlay",
    "rust-manager",
    "rs-input-overlay",
    "rs-music-overlay",
];

#[derive(Debug, Clone, Deserialize)]
pub struct UserProfile {
    pub login: String,
    pub public_repos: u32,
    #[allow(dead_code)]
    pub followers: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RepoInfo {
    pub name: String,
    pub language: Option<String>,
    pub stargazers_count: u32,
    #[serde(default)]
    pub fork: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct EventInfo {
    #[serde(rename = "type")]
    pub event_type: Option<String>,
}

#[allow(dead_code)]
#[derive(Debug, Clone, PartialEq)]
pub struct LanguageShare {
    pub name: String,
    pub count: u32,
    pub percent: f32,
    pub color: &'static str,
}

#[derive(Debug, Clone)]
pub struct ProfileStats {
    pub username: String,
    pub public_repos: u32,
    #[allow(dead_code)]
    pub followers: u32,
    pub total_stars: u32,
    pub repo_stars: BTreeMap<String, u32>,
    #[allow(dead_code)]
    pub languages: Vec<LanguageShare>,
    /// 12 normalized activity points in range 18..=92 for smooth sparkline plotting.
    #[allow(dead_code)]
    pub sparkline: Vec<u32>,
    #[allow(dead_code)]
    pub recent_events: usize,
    pub is_live: bool,
}

impl ProfileStats {
    pub fn fallback(username: &str) -> Self {
        let mut repo_stars = BTreeMap::new();
        for name in FEATURED_REPOS {
            repo_stars.insert(name.to_string(), 0);
        }

        Self {
            username: username.to_string(),
            public_repos: 5,
            followers: 4,
            total_stars: 0,
            repo_stars,
            languages: vec![LanguageShare {
                name: "Rust".to_string(),
                count: 4,
                percent: 100.0,
                color: "#f97316",
            }],
            sparkline: vec![28, 36, 42, 34, 58, 52, 66, 48, 74, 62, 82, 76],
            recent_events: 12,
            is_live: false,
        }
    }

    pub fn stars_for(&self, repo_name: &str) -> u32 {
        self.repo_stars.get(repo_name).copied().unwrap_or(0)
    }
}

pub fn fetch_profile_stats(username: &str, token: Option<&str>) -> Result<ProfileStats, String> {
    let user_url = format!("https://api.github.com/users/{username}");
    let repos_url =
        format!("https://api.github.com/users/{username}/repos?sort=updated&per_page=100");
    let events_url = format!("https://api.github.com/users/{username}/events/public?per_page=30");

    let user: UserProfile = fetch_json(&user_url, token)?;
    let repos: Vec<RepoInfo> = fetch_json(&repos_url, token)?;
    let events: Vec<EventInfo> = fetch_json(&events_url, token).unwrap_or_default();

    Ok(build_stats(user, &repos, &events))
}

fn build_curl_header_config(token: Option<&str>) -> String {
    let mut cfg = String::from(
        "header = \"User-Agent: herkunftrlx-profile-gen/0.1\"\n\
         header = \"Accept: application/vnd.github+json\"\n",
    );
    if let Some(tok) = token {
        let sanitized: String = tok
            .trim()
            .chars()
            .filter(|c| !matches!(c, '\r' | '\n' | '"' | '\\'))
            .collect();
        if !sanitized.is_empty() {
            cfg.push_str(&format!("header = \"Authorization: Bearer {sanitized}\"\n"));
        }
    }
    cfg
}

fn fetch_json<T: for<'de> Deserialize<'de>>(url: &str, token: Option<&str>) -> Result<T, String> {
    let curl_bin = if cfg!(windows) { "curl.exe" } else { "curl" };
    let mut child = Command::new(curl_bin)
        .args(["-fsSL", "--max-time", "15", "-K", "-", url])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("failed to spawn {curl_bin}: {e}"))?;

    let header_cfg = build_curl_header_config(token);
    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(header_cfg.as_bytes())
            .map_err(|e| format!("failed writing headers to {curl_bin}: {e}"))?;
    }

    let output = child
        .wait_with_output()
        .map_err(|e| format!("waiting for {curl_bin} failed for {url}: {e}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "{curl_bin} failed for {url} (status {}): {}",
            output.status,
            stderr.trim()
        ));
    }

    let body = String::from_utf8(output.stdout)
        .map_err(|e| format!("invalid UTF-8 response from {url}: {e}"))?;
    serde_json::from_str(&body).map_err(|e| format!("invalid JSON from {url}: {e}"))
}

pub fn build_stats(user: UserProfile, repos: &[RepoInfo], events: &[EventInfo]) -> ProfileStats {
    let mut total_stars = 0_u32;
    let mut repo_stars = BTreeMap::new();
    for name in FEATURED_REPOS {
        repo_stars.insert(name.to_string(), 0);
    }

    let mut lang_counts: BTreeMap<String, u32> = BTreeMap::new();
    for repo in repos {
        total_stars = total_stars.saturating_add(repo.stargazers_count);
        if FEATURED_REPOS.contains(&repo.name.as_str()) {
            repo_stars.insert(repo.name.clone(), repo.stargazers_count);
        }
        if !repo.fork
            && let Some(lang) = repo.language.as_deref().filter(|s| !s.is_empty())
        {
            *lang_counts.entry(lang.to_string()).or_insert(0) += 1;
        }
    }

    let languages = compute_languages(&lang_counts);
    let sparkline = compute_sparkline(events, repos);

    ProfileStats {
        username: user.login,
        public_repos: user.public_repos,
        followers: user.followers,
        total_stars,
        repo_stars,
        languages,
        sparkline,
        recent_events: events.len(),
        is_live: true,
    }
}

pub fn compute_languages(counts: &BTreeMap<String, u32>) -> Vec<LanguageShare> {
    let total: u32 = counts.values().sum();
    if total == 0 {
        return vec![LanguageShare {
            name: "Rust".to_string(),
            count: 1,
            percent: 100.0,
            color: language_color("Rust"),
        }];
    }

    let mut list: Vec<LanguageShare> = counts
        .iter()
        .map(|(name, &count)| LanguageShare {
            name: name.clone(),
            count,
            percent: (count as f32 / total as f32) * 100.0,
            color: language_color(name),
        })
        .collect();

    list.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.name.cmp(&b.name)));
    list.truncate(4);
    list
}

fn language_color(lang: &str) -> &'static str {
    match lang {
        "Rust" => "#f97316",
        "Python" => "#38bdf8",
        "Shell" => "#34d399",
        "TypeScript" => "#60a5fa",
        "JavaScript" => "#fbbf24",
        "HTML" | "CSS" => "#c084fc",
        _ => "#94a3b8",
    }
}

pub fn compute_sparkline(events: &[EventInfo], repos: &[RepoInfo]) -> Vec<u32> {
    let mut raw = [0_u32; 12];

    for (idx, ev) in events.iter().take(36).enumerate() {
        let weight = match ev.event_type.as_deref() {
            Some("PushEvent") => 3,
            Some("CreateEvent" | "PullRequestEvent" | "ReleaseEvent") => 2,
            _ => 1,
        };
        let bucket = 11 - (idx * 12 / 36).min(11);
        raw[bucket] = raw[bucket].saturating_add(weight);
    }

    if raw.iter().all(|&v| v == 0) {
        // Gentle aesthetic wave seeded by repo count when public event window is quiet.
        let seed = (repos.len() as u32).max(1);
        return (0..12).map(|i| 28 + ((i * 13 + seed * 7) % 44)).collect();
    }

    let max_val = raw.iter().copied().max().unwrap_or(1).max(1);
    raw.iter()
        .enumerate()
        .map(|(i, &v)| {
            // Keep a readable aesthetic floor while faithfully emphasizing real activity spikes.
            let baseline = 18 + ((i as u32 * 5) % 14);
            let scaled = (v * 68) / max_val;
            (baseline + scaled).clamp(18, 92)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_github_payload_and_computes_stats() {
        let user_json = r#"{
            "login": "herkunftrlx",
            "name": "Deniz Ilgaz",
            "public_repos": 5,
            "followers": 4,
            "following": 1
        }"#;
        let repos_json = r#"[
            {"name": "snow-overlay", "language": "Rust", "stargazers_count": 3, "fork": false, "updated_at": "2026-12-03T22:05:12Z"},
            {"name": "rust-manager", "language": "Rust", "stargazers_count": 5, "fork": false, "updated_at": "2026-12-03T22:40:15Z"},
            {"name": "herkunftrlx", "language": null, "stargazers_count": 1, "fork": false, "updated_at": "2026-12-03T23:11:28Z"},
            {"name": "ml-notes", "language": "Python", "stargazers_count": 2, "fork": false, "updated_at": "2026-12-01T10:00:00Z"}
        ]"#;
        let events_json = r#"[
            {"type": "PushEvent", "created_at": "2026-12-23T12:00:00Z"},
            {"type": "CreateEvent", "created_at": "2026-12-22T12:00:00Z"}
        ]"#;

        let user: UserProfile = serde_json::from_str(user_json).unwrap();
        let repos: Vec<RepoInfo> = serde_json::from_str(repos_json).unwrap();
        let events: Vec<EventInfo> = serde_json::from_str(events_json).unwrap();

        let stats = build_stats(user, &repos, &events);
        assert_eq!(stats.username, "herkunftrlx");
        assert_eq!(stats.total_stars, 11);
        assert_eq!(stats.stars_for("rust-manager"), 5);
        assert_eq!(stats.stars_for("snow-overlay"), 3);
        assert_eq!(stats.languages[0].name, "Rust");
        assert_eq!(stats.languages[0].count, 2);
        assert_eq!(stats.languages[1].name, "Python");
        assert_eq!(stats.sparkline.len(), 12);
        assert!(stats.sparkline.iter().all(|&p| (18..=92).contains(&p)));
    }

    #[test]
    fn sparkline_normalizes_quiet_event_windows() {
        let s = compute_sparkline(&[], &[]);
        assert_eq!(s.len(), 12);
        assert!(s.iter().all(|&v| (18..=92).contains(&v)));
    }

    #[test]
    fn language_breakdown_defaults_to_rust_when_empty() {
        let langs = compute_languages(&BTreeMap::new());
        assert_eq!(langs.len(), 1);
        assert_eq!(langs[0].name, "Rust");
        assert_eq!(langs[0].percent, 100.0);
    }

    #[test]
    fn curl_header_config_sanitizes_tokens_against_injection() {
        let without_tok = build_curl_header_config(None);
        assert!(without_tok.contains("User-Agent: herkunftrlx-profile-gen/0.1"));
        assert!(without_tok.contains("Accept: application/vnd.github+json"));
        assert!(!without_tok.contains("Authorization"));

        let blank_tok = build_curl_header_config(Some("   \n\r  "));
        assert!(!blank_tok.contains("Authorization"));

        let injected = build_curl_header_config(Some("tok\r\nheader=\"evil\"\\123"));
        assert_eq!(injected.lines().count(), 3);
        assert!(injected.contains("header = \"Authorization: Bearer tokheader=evil123\""));
    }
}
