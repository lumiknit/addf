/// Utility functions used across the codebase

pub fn escape_shell(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

pub fn url_encode(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            // Unreserved characters (RFC 3986)
            'A'..='Z' | 'a'..='z' | '0'..='9' | '-' | '_' | '.' | '~' => c.to_string(),
            // Everything else gets percent-encoded
            _ => format!("%{:02X}", c as u8),
        })
        .collect()
}

/// Check if a token looks like a URL
pub fn is_url(token: &str) -> bool {
    token.contains("://") || token.contains('.') || token.contains('/')
}

/// Normalize URL by adding protocol if needed
pub fn normalize_url(url: &str) -> String {
    if url.starts_with("http://") || url.starts_with("https://") || url.starts_with("$") {
        url.to_string()
    } else {
        format!("http://{}", url)
    }
}

/// Check if a token is an HTTP method
pub fn is_method(token: &str) -> bool {
    matches!(
        token.to_uppercase().as_str(),
        "GET" | "POST" | "PUT" | "DELETE" | "PATCH" | "HEAD" | "OPTIONS"
    )
}

/// Convert string to proper Header-Case
pub fn to_header_case(s: &str) -> String {
    s.split('-')
        .map(|word| {
            let mut chars: Vec<char> = word.chars().collect();
            if !chars.is_empty() {
                chars[0] = chars[0].to_ascii_uppercase();
                for i in 1..chars.len() {
                    chars[i] = chars[i].to_ascii_lowercase();
                }
            }
            chars.into_iter().collect::<String>()
        })
        .collect::<Vec<String>>()
        .join("-")
}

/// Normalize header name with common abbreviations
pub fn normalize_header(header: &str) -> String {
    let lower = header.to_lowercase();

    // Handle X- headers - use proper case
    if lower.starts_with("x-") {
        return to_header_case(header);
    }

    let normalized = match lower.as_str() {
        s if s.contains("auth") => "Authorization".to_string(),
        s if s.contains("content") && s.contains("type") => "Content-Type".to_string(),
        s if s.contains("accept") && !s.contains("encoding") && !s.contains("language") => {
            "Accept".to_string()
        }
        s if s.contains("user") && s.contains("agent") => "User-Agent".to_string(),
        s if s.contains("host") => "Host".to_string(),
        s if s.contains("referer") => "Referer".to_string(),
        s if s.contains("origin") => "Origin".to_string(),
        s if s.contains("cookie") => "Cookie".to_string(),
        s if s.contains("ua") => "User-Agent".to_string(),
        s if s.contains("lang") || s.contains("al") => "Accept-Language".to_string(),
        s if s.contains("ae") || (s.contains("accept") && s.contains("encoding")) => {
            "Accept-Encoding".to_string()
        }
        s if s.contains("cache") && s.contains("control") => "Cache-Control".to_string(),
        s if s.contains("if") && s.contains("modified") => "If-Modified-Since".to_string(),
        s if s.contains("if") && s.contains("match") => "If-None-Match".to_string(),
        s if s.contains("range") => "Range".to_string(),
        _ => to_header_case(header),
    };

    normalized
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_escape_shell() {
        assert_eq!(escape_shell("hello"), "hello");
        assert_eq!(escape_shell("hello \"world\""), "hello \\\"world\\\"");
        assert_eq!(escape_shell("path\\to\\file"), "path\\\\to\\\\file");
    }

    #[test]
    fn test_url_encode() {
        assert_eq!(url_encode("hello world"), "hello%20world");
        assert_eq!(url_encode("test@example.com"), "test%40example.com");
        assert_eq!(url_encode("abc123"), "abc123");
    }

    #[test]
    fn test_is_url() {
        assert!(is_url("http://example.com"));
        assert!(is_url("example.com"));
        assert!(is_url("api/endpoint"));
        assert!(!is_url("GET"));
        assert!(!is_url("POST"));
    }

    #[test]
    fn test_normalize_url() {
        assert_eq!(normalize_url("http://example.com"), "http://example.com");
        assert_eq!(normalize_url("https://example.com"), "https://example.com");
        assert_eq!(normalize_url("example.com"), "http://example.com");
        assert_eq!(normalize_url("$API_URL"), "$API_URL");
    }

    #[test]
    fn test_is_method() {
        assert!(is_method("GET"));
        assert!(is_method("post"));
        assert!(is_method("Put"));
        assert!(!is_method("example.com"));
        assert!(!is_method("hello"));
    }

    #[test]
    fn test_to_header_case() {
        assert_eq!(to_header_case("content-type"), "Content-Type");
        assert_eq!(to_header_case("X-CUSTOM-HEADER"), "X-Custom-Header");
        assert_eq!(to_header_case("accept"), "Accept");
    }

    #[test]
    fn test_normalize_header() {
        assert_eq!(normalize_header("auth"), "Authorization");
        assert_eq!(normalize_header("content-type"), "Content-Type");
        assert_eq!(normalize_header("accept"), "Accept");
        assert_eq!(normalize_header("ua"), "User-Agent");
        assert_eq!(normalize_header("x-custom"), "X-Custom");
    }
}
