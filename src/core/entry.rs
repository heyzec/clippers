use std::hash::{Hash, Hasher};
use std::mem::discriminant;
use std::{collections::HashMap, hash::DefaultHasher};

use base64::{engine::general_purpose, Engine};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::core::store;

const EXTERNALIZE_THRESHOLD: usize = 1024; // 1KB

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(tag = "type", content = "value")]
pub enum ContentRef {
    #[serde(rename = "inline")]
    Inline(String), // plain text (valid UTF-8)
    #[serde(rename = "inlinebase64")]
    InlineBase64(String), // base64-encoded content (binary or non-UTF-8)
    #[serde(rename = "external")]
    External(String), // content hash for lookup
}

impl Hash for ContentRef {
    fn hash<H: Hasher>(&self, state: &mut H) {
        // Hash the enum variant discriminant automatically
        discriminant(self).hash(state);

        match self {
            ContentRef::Inline(s) | ContentRef::InlineBase64(s) | ContentRef::External(s) => {
                s.hash(state);
            }
        }
    }
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Entry {
    pub id: u32,
    pub timestamp: std::time::SystemTime, // TODO: no need to use such a heavy type
    #[serde(rename = "types")]
    pub contents: HashMap<String, ContentRef>,
}

impl Entry {
    pub fn new() -> Self {
        Entry {
            id: 0,
            timestamp: std::time::SystemTime::now(),
            contents: HashMap::new(),
        }
    }

    pub fn hash(&self) -> u32 {
        let mut items: Vec<_> = self.contents.iter().collect();
        items.sort_by(|a, b| a.0.cmp(b.0)); // sort to ensure consistent key order

        let mut hasher = DefaultHasher::new();
        items.hash(&mut hasher);
        hasher.finish() as u32
    }

    pub fn get_content(&self, mime: String) -> Option<Vec<u8>> {
        let content_ref = self.contents.get(&mime);
        if content_ref.is_none() {
            return None;
        }

        let bytes = match content_ref.unwrap() {
            ContentRef::Inline(text) => <std::string::String as Clone>::clone(&text).into_bytes(),
            ContentRef::InlineBase64(encoded) => general_purpose::STANDARD
                .decode(encoded)
                .expect("invalid base64"),
            ContentRef::External(hash) => match store::read_blob(&hash) {
                Ok(it) => it,
                Err(_) => Vec::new(),
            },
        };
        Some(bytes)
    }

    pub fn set_content(&mut self, mime: &str, content: Vec<u8>) -> () {
        let bytes = content.as_slice();
        let content_ref = if content.len() > EXTERNALIZE_THRESHOLD {
            // Externalize: compute hash and write blob
            let hash = compute_hash(bytes);
            if let Err(e) = store::write_blob(&hash, bytes) {
                println!("Error writing blob: {}", e);
                return ();
            }
            ContentRef::External(hash)
        } else {
            // Check if content is valid UTF-8 text
            match std::str::from_utf8(bytes) {
                Ok(text) => {
                    // Valid UTF-8: store as plain text
                    ContentRef::Inline(text.to_string())
                }
                Err(_) => {
                    // Invalid UTF-8 or binary: use base64
                    let encoded = general_purpose::STANDARD.encode(bytes);
                    ContentRef::InlineBase64(encoded)
                }
            }
        };
        self.contents.insert(mime.to_string(), content_ref);
    }

    pub fn get_text_content(&self) -> Option<String> {
        #[cfg(target_os = "linux")]
        let mime = "text/plain";

        #[cfg(target_os = "macos")]
        let mime = "public.utf8-plain-text";

        let bytes = self.get_content(mime.to_string());
        if bytes.is_none() {
            return None;
        }
        String::from_utf8(bytes.unwrap()).ok()
    }

    pub fn get_binary_info(&self) -> String {
        for (mime_type, _content) in &self.contents {
            let bytes = self.get_content(mime_type.clone());
            if bytes.is_none() {
                continue;
            }

            let bytes = bytes.unwrap();
            if mime_type == "public.utf8-plain-text" || bytes.len() == 0 {
                continue;
            }

            let size = bytes.len();
            let size_str = if size < 1024 {
                format!("{} B", size)
            } else if size < 1024 * 1024 {
                format!("{} KiB", size / 1024)
            } else {
                format!("{:.1} MiB", size as f64 / (1024.0 * 1024.0))
            };

            // Try to detect image format and dimensions using imagesize crate
            let (format, dims) = match imagesize::blob_size(&bytes) {
                Ok(size) => {
                    // Get format from image type
                    let format_str = match imagesize::image_type(&bytes) {
                        Ok(img_type) => {
                            use imagesize::ImageType;
                            match img_type {
                                ImageType::Png => "png",
                                ImageType::Jpeg => "jpg",
                                ImageType::Gif => "gif",
                                ImageType::Webp => "webp",
                                ImageType::Bmp => "bmp",
                                ImageType::Ico => "ico",
                                ImageType::Tiff => "tiff",
                                ImageType::Heif(_) => "heic",
                                ImageType::Qoi => "qoi",
                                ImageType::Tga => "tga",
                                ImageType::Pnm => "pnm",
                                ImageType::Hdr => "hdr",
                                ImageType::Exr => "exr",
                                ImageType::Farbfeld => "farbfeld",
                                ImageType::Psd => "psd",
                                ImageType::Aseprite => "ase",
                                ImageType::Ilbm => "ilbm",
                                ImageType::Vtf => "vtf",
                                _ => "image",
                            }
                        }
                        Err(_) => "image",
                    };
                    (format_str, Some((size.width, size.height)))
                }
                Err(_) => ("binary", None),
            };

            let dims_str = dims.map(|(w, h)| format!("{}x{}", w, h));

            let info = if let Some(dims) = dims_str {
                format!("[[ binary data {} {} {} ]]", size_str, format, dims)
            } else {
                format!("[[ binary data {} {} ]]", size_str, format)
            };
            return info;
        }
        "[no content available]".to_string()
    }
}

fn compute_hash(content: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(content);
    hex::encode(hasher.finalize())
}
