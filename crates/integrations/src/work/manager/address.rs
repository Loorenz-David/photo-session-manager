pub const DEFAULT_SERVER: &str = "https://api-manager.beyoworkaroundtheclock.com";
pub const DEFAULT_WAKE_SERVER: &str = "https://manager.beyoworkaroundtheclock.com";

pub fn checked_server(text: &str) -> Option<String> {
    let url = reqwest::Url::parse(text.trim()).ok()?;
    let host = url.host_str()?;
    if url.scheme() != "https" && !(url.scheme() == "http" && matches!(host, "localhost" | "127.0.0.1" | "[::1]")) { return None; }
    if url.username() != "" || url.password().is_some() || !matches!(url.path(), "" | "/") || url.query().is_some() || url.fragment().is_some() { return None; }
    Some(text.trim().trim_end_matches('/').to_owned())
}
