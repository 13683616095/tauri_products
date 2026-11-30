use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TabInfo {
    pub id: String,
    pub title: String,
    pub url: String,
    pub loading: bool,
    pub home: bool,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub tabs: Vec<TabInfo>,
    pub active_id: String,
    pub error: Option<String>,
}

pub struct Registry {
    pub tabs: Vec<TabInfo>,
    pub active_id: String,
    pub error: Option<String>,
    next: u64,
    max_extra: usize,
}

impl Registry {
    pub fn new(title: String, url: String, max_extra: usize) -> Self {
        Self {
            tabs: vec![TabInfo {
                id: "tab-home".into(),
                title,
                url,
                loading: true,
                home: true,
            }],
            active_id: "tab-home".into(),
            error: None,
            next: 0,
            max_extra,
        }
    }

    pub fn reserve(&mut self, opener: &str) -> Result<String, String> {
        if !self.tabs.iter().any(|tab| tab.id == opener) {
            return Err("原页面已关闭，无法创建新标签页".into());
        }
        if self.tabs.len().saturating_sub(1) >= self.max_extra {
            return Err(format!(
                "最多同时打开 {} 个新页面，请先关闭部分标签",
                self.max_extra
            ));
        }
        self.next += 1;
        let id = format!("tab-{}", self.next);
        self.tabs.push(TabInfo {
            id: id.clone(),
            title: "新页面".into(),
            url: "about:blank".into(),
            loading: true,
            home: false,
        });
        self.error = None;
        Ok(id)
    }

    pub fn select(&mut self, id: &str) -> Result<(), String> {
        if !self.tabs.iter().any(|tab| tab.id == id) {
            return Err("标签页不存在".into());
        }
        self.active_id = id.into();
        self.error = None;
        Ok(())
    }

    pub fn remove(&mut self, id: &str) -> Result<(), String> {
        let index = self
            .tabs
            .iter()
            .position(|tab| tab.id == id)
            .ok_or("标签页不存在")?;
        if self.tabs[index].home {
            return Err("主页面不能通过标签栏关闭".into());
        }
        self.tabs.remove(index);
        if self.active_id == id {
            self.active_id = self.tabs[index.saturating_sub(1)].id.clone();
        }
        Ok(())
    }

    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            tabs: self.tabs.clone(),
            active_id: self.active_id.clone(),
            error: self.error.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn registry() -> Registry {
        Registry::new("主页".into(), "https://example.com".into(), 2)
    }

    #[test]
    fn limit_is_released_on_close_and_ids_are_never_reused() {
        let mut r = registry();
        let a = r.reserve("tab-home").unwrap();
        let b = r.reserve(&a).unwrap();
        assert!(r.reserve("tab-home").is_err());
        r.remove(&a).unwrap();
        let c = r.reserve("tab-home").unwrap();
        assert_ne!(c, a);
        assert_ne!(c, b);
    }
    #[test]
    fn switching_keeps_page_state_and_closing_active_selects_neighbor() {
        let mut r = registry();
        let a = r.reserve("tab-home").unwrap();
        r.tabs[1].title = "订单".into();
        r.tabs[1].url = "https://example.com/order?id=1".into();
        r.select(&a).unwrap();
        r.select("tab-home").unwrap();
        r.select(&a).unwrap();
        assert_eq!(r.tabs[1].url, "https://example.com/order?id=1");
        r.remove(&a).unwrap();
        assert_eq!(r.active_id, "tab-home");
    }
    #[test]
    fn stale_openers_and_home_close_are_rejected() {
        let mut r = registry();
        assert!(r.reserve("missing").is_err());
        assert!(r.remove("tab-home").is_err());
        assert!(r.select("missing").is_err());
    }
}
