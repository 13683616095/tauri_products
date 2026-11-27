use std::io;
use tauri::Url;

/// Only hand web URLs to the OS. The caller always cancels the WebView popup.
pub fn open_requested_url(
    url: &Url,
    launch: impl FnOnce(&str) -> io::Result<()>,
) -> io::Result<bool> {
    if !matches!(url.scheme(), "http" | "https") {
        return Ok(false);
    }
    launch(url.as_str())?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opens_web_urls_without_losing_query_or_fragment() {
        for address in [
            "https://ijarxpcwej.feishu.cn/wiki/PJSkwlhd2iDcHWkZyX3c8EDandc?fromScene=spaceOverview",
            "https://example.com/pay?source=360&return=%2Forders#result",
            "http://example.com/help",
        ] {
            let url = Url::parse(address).unwrap();
            let mut received = None;
            let opened = open_requested_url(&url, |address| {
                received = Some(address.to_owned());
                Ok(())
            })
            .unwrap();
            assert!(opened);
            assert_eq!(received.as_deref(), Some(address));
        }
    }

    #[test]
    fn does_not_launch_non_web_protocols() {
        for address in [
            "file:///C:/Windows/System32/calc.exe",
            "javascript:alert(1)",
            "data:text/html,hello",
            "about:blank",
            "mailto:support@example.com",
            "alipays://platformapi/startapp",
        ] {
            let url = Url::parse(address).unwrap();
            let opened = open_requested_url(&url, |_| {
                panic!("non-web URL must not reach the system launcher")
            })
            .unwrap();
            assert!(!opened, "unexpected launch for {address}");
        }
    }

    #[test]
    fn reports_browser_launch_failure() {
        let url = Url::parse("https://example.com/help").unwrap();
        let error = open_requested_url(&url, |_| {
            Err(io::Error::new(
                io::ErrorKind::NotFound,
                "browser unavailable",
            ))
        })
        .unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::NotFound);
    }
}
