//! Manager's addresses (master plan §5 AD.1).

/// The prefilled server address (09D §4).
pub const DEFAULT_SERVER: &str = "https://api-manager.beyoworkaroundtheclock.com";
/// The prefilled wake address (wake §3.1).
pub const DEFAULT_WAKE_SERVER: &str = "https://manager.beyoworkaroundtheclock.com";

/// AD.1: trimmed; `https`, or `http` only to this Mac (`localhost`, `127.0.0.1`, `[::1]`); no
/// path other than `/`, no query, fragment or user info. Answers the address as given without a
/// trailing `/`, or `None`.
pub fn checked_server(text: &str) -> Option<String> {
    let trimmed = text.trim();
    let url = reqwest::Url::parse(trimmed).ok()?;
    let host = url.host_str()?;
    let loopback = matches!(host, "localhost" | "127.0.0.1" | "[::1]");
    if !(url.scheme() == "https" || (url.scheme() == "http" && loopback)) {
        return None;
    }
    if !url.username().is_empty()
        || url.password().is_some()
        || !matches!(url.path(), "" | "/")
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return None;
    }
    Some(trimmed.trim_end_matches('/').to_owned())
}
