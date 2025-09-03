use std::collections::HashMap;

pub struct MimeMapper {
    mappings: HashMap<String, String>,
}

impl MimeMapper {
    pub fn new() -> Self {
        let mut mappings = HashMap::new();

        // Text formats
        mappings.insert("json".to_string(), "application/json".to_string());
        mappings.insert("xml".to_string(), "application/xml".to_string());
        mappings.insert("html".to_string(), "text/html".to_string());
        mappings.insert("css".to_string(), "text/css".to_string());
        mappings.insert("js".to_string(), "application/javascript".to_string());
        mappings.insert(
            "javascript".to_string(),
            "application/javascript".to_string(),
        );
        mappings.insert("txt".to_string(), "text/plain".to_string());
        mappings.insert("text".to_string(), "text/plain".to_string());
        mappings.insert("csv".to_string(), "text/csv".to_string());
        mappings.insert("yaml".to_string(), "application/x-yaml".to_string());
        mappings.insert("yml".to_string(), "application/x-yaml".to_string());

        // Form data
        mappings.insert(
            "form".to_string(),
            "application/x-www-form-urlencoded".to_string(),
        );
        mappings.insert(
            "urlencoded".to_string(),
            "application/x-www-form-urlencoded".to_string(),
        );
        mappings.insert("multipart".to_string(), "multipart/form-data".to_string());

        // Images
        mappings.insert("png".to_string(), "image/png".to_string());
        mappings.insert("jpg".to_string(), "image/jpeg".to_string());
        mappings.insert("jpeg".to_string(), "image/jpeg".to_string());
        mappings.insert("gif".to_string(), "image/gif".to_string());
        mappings.insert("svg".to_string(), "image/svg+xml".to_string());
        mappings.insert("webp".to_string(), "image/webp".to_string());
        mappings.insert("bmp".to_string(), "image/bmp".to_string());
        mappings.insert("ico".to_string(), "image/x-icon".to_string());

        // Audio
        mappings.insert("mp3".to_string(), "audio/mpeg".to_string());
        mappings.insert("wav".to_string(), "audio/wav".to_string());
        mappings.insert("ogg".to_string(), "audio/ogg".to_string());
        mappings.insert("m4a".to_string(), "audio/mp4".to_string());

        // Video
        mappings.insert("mp4".to_string(), "video/mp4".to_string());
        mappings.insert("avi".to_string(), "video/x-msvideo".to_string());
        mappings.insert("mov".to_string(), "video/quicktime".to_string());
        mappings.insert("webm".to_string(), "video/webm".to_string());

        // Documents
        mappings.insert("pdf".to_string(), "application/pdf".to_string());
        mappings.insert("doc".to_string(), "application/msword".to_string());
        mappings.insert(
            "docx".to_string(),
            "application/vnd.openxmlformats-officedocument.wordprocessingml.document".to_string(),
        );
        mappings.insert("xls".to_string(), "application/vnd.ms-excel".to_string());
        mappings.insert(
            "xlsx".to_string(),
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet".to_string(),
        );
        mappings.insert(
            "ppt".to_string(),
            "application/vnd.ms-powerpoint".to_string(),
        );
        mappings.insert(
            "pptx".to_string(),
            "application/vnd.openxmlformats-officedocument.presentationml.presentation".to_string(),
        );

        // Archives
        mappings.insert("zip".to_string(), "application/zip".to_string());
        mappings.insert("tar".to_string(), "application/x-tar".to_string());
        mappings.insert("gz".to_string(), "application/gzip".to_string());
        mappings.insert("7z".to_string(), "application/x-7z-compressed".to_string());
        mappings.insert("rar".to_string(), "application/vnd.rar".to_string());

        // Binary
        mappings.insert("bin".to_string(), "application/octet-stream".to_string());
        mappings.insert("exe".to_string(), "application/octet-stream".to_string());

        // Fonts
        mappings.insert("woff".to_string(), "font/woff".to_string());
        mappings.insert("woff2".to_string(), "font/woff2".to_string());
        mappings.insert("ttf".to_string(), "font/ttf".to_string());
        mappings.insert("otf".to_string(), "font/otf".to_string());

        Self { mappings }
    }

    pub fn get_mime_type(&self, extension_or_type: &str) -> Option<&String> {
        self.mappings.get(&extension_or_type.to_lowercase())
    }

    pub fn expand_mime_if_needed(&self, value: &str) -> String {
        // If the value already contains '/', assume it's already a full MIME type
        if value.contains('/') {
            value.to_string()
        } else {
            // Try to expand from mapping
            self.get_mime_type(value)
                .map(|mime| mime.clone())
                .unwrap_or_else(|| value.to_string())
        }
    }
}

impl Default for MimeMapper {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mime_expansion() {
        let mapper = MimeMapper::new();

        // Test expansion
        assert_eq!(mapper.expand_mime_if_needed("json"), "application/json");
        assert_eq!(mapper.expand_mime_if_needed("xml"), "application/xml");
        assert_eq!(mapper.expand_mime_if_needed("png"), "image/png");

        // Test already full MIME types
        assert_eq!(
            mapper.expand_mime_if_needed("application/json"),
            "application/json"
        );
        assert_eq!(mapper.expand_mime_if_needed("text/html"), "text/html");

        // Test unknown types
        assert_eq!(mapper.expand_mime_if_needed("unknown"), "unknown");
        assert_eq!(mapper.expand_mime_if_needed("custom/type"), "custom/type");
    }
}
