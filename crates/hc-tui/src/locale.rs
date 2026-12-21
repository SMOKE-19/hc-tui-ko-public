//! Process-wide client language. Reattaching reloads local preferences and
//! overrides without touching the core, its protocol, or terminal contents.

mod labels;

use std::collections::HashMap;
use std::fmt::{Display, Write};
use std::path::Path;
use std::sync::LazyLock;

const EMBEDDED: &str = include_str!("../../../i18n/ko.toml");
type Catalog = HashMap<String, String>;

fn language(tag: &str) -> Option<bool> {
    let primary = tag.trim().split(['-', '_', '.', '@']).next()?;
    if primary.eq_ignore_ascii_case("ko") {
        Some(true)
    } else if primary.eq_ignore_ascii_case("en") {
        Some(false)
    } else {
        None
    }
}

fn resolve(env: impl Fn(&str) -> Option<String>, config: &Path) -> bool {
    #[derive(serde::Deserialize)]
    struct Preferences {
        language: String,
    }
    ["HC_TUI_LANG", "HERDR_LANG", "LC_ALL", "LC_MESSAGES", "LANG"]
        .into_iter()
        .filter_map(env)
        .find_map(|tag| language(&tag))
        .or_else(|| {
            if !config.is_file() {
                return None;
            }
            let raw = std::fs::read_to_string(config).ok()?;
            let prefs = toml::from_str::<Preferences>(raw.trim_start_matches('\u{feff}')).ok()?;
            language(&prefs.language)
        })
        .unwrap_or(false)
}

static KOREAN: LazyLock<bool> =
    LazyLock::new(|| resolve(|key| std::env::var(key).ok(), &crate::config::config_path()));

/// The fork launcher takes precedence over Herdr and system preferences.
pub fn korean() -> bool {
    *KOREAN
}

fn parse(raw: &str) -> Option<Catalog> {
    let mut root = raw.parse::<toml::Table>().ok()?;
    if root
        .get("version")
        .is_some_and(|v| v.as_integer() != Some(1))
    {
        return None;
    }
    let toml::Value::Table(entries) = root.remove("translations")? else {
        return None;
    };
    Some(
        entries
            .into_iter()
            .filter_map(|(id, value)| match value {
                toml::Value::String(s) => Some((id, s)),
                _ => None,
            })
            .collect(),
    )
}

// Only named fields are supported. Check the multiset once when loading a
// pack, not the contents of terminal names, errors or other inserted values.
fn fields(mut text: &str) -> Option<Vec<&str>> {
    let mut names = Vec::new();
    while let Some((before, tail)) = text.split_once('{') {
        let (name, after) = tail.split_once('}')?;
        if before.contains('}') || name.is_empty() || name.contains('{') {
            return None;
        }
        names.push(name);
        text = after;
    }
    names.sort_unstable();
    (!text.contains('}')).then_some(names)
}

fn compatible(reference: &str, value: &str) -> bool {
    !value.trim().is_empty()
        && !value.chars().any(|c| c.is_control() && c != '\n')
        && reference.matches('\n').count() == value.matches('\n').count()
        && fields(reference).is_some_and(|required| fields(value) == Some(required))
}

fn catalog(overrides: Option<&str>) -> Catalog {
    let mut entries = parse(EMBEDDED).unwrap_or_default();
    if let Some(custom) = overrides.and_then(parse) {
        for (key, value) in custom {
            if let Some(base) = entries.get_mut(&key)
                && compatible(base, &value)
            {
                *base = value;
            }
        }
    }
    entries
}

static MESSAGES: LazyLock<Catalog> = LazyLock::new(|| {
    let path = crate::config::config_path()
        .with_file_name("i18n")
        .join("ko.toml");
    let custom = std::fs::metadata(&path)
        .ok()
        .filter(|m| m.is_file() && m.len() <= 1024 * 1024)
        .and_then(|_| std::fs::read_to_string(path).ok());
    catalog(custom.as_deref())
});

/// Translate only a built-in UI label. Do not pass user or server text here.
pub fn text(english: &str) -> &str {
    if korean()
        && let Some(key) = labels::key(english)
    {
        return MESSAGES.get(key).map_or(english, String::as_str);
    }
    english
}

pub(crate) fn message(key: &'static str, english: &'static str) -> &'static str {
    if korean() {
        MESSAGES.get(key).map_or(english, String::as_str)
    } else {
        english
    }
}

fn render(mut template: &str, args: &[(&str, &dyn Display)]) -> Option<String> {
    let mut out = String::with_capacity(template.len());
    while let Some((before, tail)) = template.split_once('{') {
        let (name, after) = tail.split_once('}')?;
        let (_, value) = args.iter().find(|(key, _)| *key == name)?;
        out.push_str(before);
        write!(out, "{value}").ok()?;
        template = after;
    }
    out.push_str(template);
    Some(out)
}

pub(crate) fn format(
    key: &'static str,
    english: &'static str,
    args: &[(&str, &dyn Display)],
) -> String {
    render(message(key, english), args)
        .or_else(|| render(english, args))
        .expect("English UI template must match its arguments")
}
