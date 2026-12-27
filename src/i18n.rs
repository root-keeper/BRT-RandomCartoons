use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, sync::LazyLock};
type Catalog = BTreeMap<&'static str, &'static str>;
static EN: LazyLock<Catalog> =
    LazyLock::new(|| serde_json::from_str(include_str!("../locales/en.json")).unwrap());
static RU: LazyLock<Catalog> =
    LazyLock::new(|| serde_json::from_str(include_str!("../locales/ru.json")).unwrap());

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    En,
    Ru,
}
impl Default for Language {
    fn default() -> Self {
        Self::detect(&sys_locale::get_locale().unwrap_or_default())
    }
}
impl Language {
    pub fn detect(locale: &str) -> Self {
        if locale
            .split(['-', '_', '.'])
            .next()
            .is_some_and(|s| s.eq_ignore_ascii_case("ru"))
        {
            Self::Ru
        } else {
            Self::En
        }
    }
    pub fn t(self, key: &str) -> &'static str {
        let catalog = match self {
            Self::En => &EN,
            Self::Ru => &RU,
        };
        catalog
            .get(key)
            .or_else(|| EN.get(key))
            .copied()
            .unwrap_or("⁇")
    }
    fn plural(self, n: usize) -> &'static str {
        match self {
            Self::En if n == 1 => "one",
            Self::Ru if n % 10 == 1 && n % 100 != 11 => "one",
            Self::Ru if (2..=4).contains(&(n % 10)) && !(12..=14).contains(&(n % 100)) => "few",
            _ => "many",
        }
    }
}

// Keep keys and arguments separate so existing activity follows language changes.
#[derive(Debug, Clone, Default)]
pub struct Message {
    pub key: String,
    args: Vec<String>,
    detail: Option<Box<Message>>,
}
impl From<&str> for Message {
    fn from(s: &str) -> Self {
        Self {
            key: s.to_owned(),
            ..Default::default()
        }
    }
}
impl From<String> for Message {
    fn from(s: String) -> Self {
        Self::new("", vec![s])
    }
}
impl Message {
    pub fn new(key: &str, args: Vec<String>) -> Self {
        Self {
            key: key.into(),
            args: args
                .into_iter()
                .map(|s| s.chars().take(512).collect())
                .collect(),
            detail: None,
        }
    }
    pub fn caused(mut self, e: &anyhow::Error) -> Self {
        self.detail = Some(Box::new(Self::error(e)));
        self
    }
    pub fn error(e: &anyhow::Error) -> Self {
        if let Some(m) = e.downcast_ref::<Self>() {
            return m.clone();
        }
        let key = e.to_string();
        if EN.contains_key(key.as_str()) {
            return key.as_str().into();
        }
        if let Some(io) = e.downcast_ref::<std::io::Error>() {
            return match io.kind() {
                std::io::ErrorKind::PermissionDenied => "permission",
                _ => "io",
            }
            .into();
        }
        "error".into()
    }
    pub fn render(&self, l: Language) -> String {
        if self.key.is_empty() {
            return self.args.first().cloned().unwrap_or_default();
        }
        let template = if matches!(self.key.as_str(), "devices" | "video_count") {
            l.t(&format!(
                "{}.{}",
                self.key,
                l.plural(self.args[0].parse().unwrap_or(0))
            ))
        } else {
            l.t(&self.key)
        };
        let mut parts = template.split('{');
        let mut out = parts.next().unwrap().to_string();
        for part in parts {
            let (i, tail) = part.split_once('}').unwrap();
            out.push_str(&self.args[i.parse::<usize>().unwrap()]);
            out.push_str(tail);
        }
        if let Some(cause) = &self.detail {
            out.push_str(" · ");
            out.push_str(&cause.render(l));
        }
        out
    }
}
impl std::fmt::Display for Message {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.render(Language::En))
    }
}
impl std::error::Error for Message {}
macro_rules! msg {
 ($key:literal $(,$arg:expr)* $(,)?)=>{crate::i18n::Message::new($key,vec![$($arg.to_string()),*])};
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn catalogs_match() {
        assert_eq!(EN.keys().collect::<Vec<_>>(), RU.keys().collect::<Vec<_>>());
        for (k, v) in EN.iter() {
            for n in 0..4 {
                let token = format!("{{{n}}}");
                assert_eq!(v.contains(&token), RU[k].contains(&token), "{k}");
            }
        }
    }
    #[test]
    fn languages_and_plurals() {
        assert_eq!(Language::detect("ru_RU.UTF-8"), Language::Ru);
        assert_eq!(Language::detect("fr-FR"), Language::En);
        for (n, form) in [
            (0, "many"),
            (1, "one"),
            (2, "few"),
            (5, "many"),
            (11, "many"),
            (14, "many"),
            (21, "one"),
            (22, "few"),
            (112, "many"),
        ] {
            assert_eq!(Language::Ru.plural(n), form);
        }
        let text = msg!("devices", 22);
        assert_eq!(text.render(Language::En), "ADB · 22 devices");
        assert!(text.render(Language::Ru).ends_with("устройства"));
    }
}
