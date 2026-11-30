use serde::Deserialize;
use tauri::Url;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Mode {
    ExternalBrowser,
    Window,
    Tab,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Policy {
    pub mode: Mode,
    pub max_open_pages: usize,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RuntimePolicy {
    new_window: Policy,
}

impl Policy {
    pub fn embedded() -> Result<Self, String> {
        let value: RuntimePolicy = serde_json::from_str(include_str!(concat!(
            env!("OUT_DIR"),
            "/runtime-policy.json"
        )))
        .map_err(|e| e.to_string())?;
        if !(1..=32).contains(&value.new_window.max_open_pages) {
            return Err("newWindow.maxOpenPages 必须为 1–32".into());
        }
        Ok(value.new_window)
    }
}

pub fn internal_url_allowed(url: &Url) -> bool {
    matches!(url.scheme(), "http" | "https") || url.as_str() == "about:blank"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn internal_popup_allows_blank_but_not_files_or_arbitrary_about_pages() {
        for value in [
            "https://example.com/pay",
            "http://example.com/",
            "about:blank",
        ] {
            assert!(internal_url_allowed(&Url::parse(value).unwrap()));
        }
        for value in [
            "about:config",
            "file:///C:/secret",
            "javascript:alert(1)",
            "alipays://pay",
        ] {
            assert!(!internal_url_allowed(&Url::parse(value).unwrap()));
        }
    }

    #[test]
    fn unknown_mode_and_unknown_fields_are_rejected() {
        assert!(serde_json::from_str::<Policy>(r#"{"mode":"tabs","maxOpenPages":8}"#).is_err());
        assert!(
            serde_json::from_str::<Policy>(r#"{"mode":"tab","maxOpenPages":8,"unsafe":true}"#)
                .is_err()
        );
    }
}
