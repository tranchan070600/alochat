//! Zalo GIPHY responses use data_list and nested normal/preview media records.
use crate::{
    error::{Result, ZaloError},
    models::GifItem,
};
use serde_json::Value;

pub(super) fn parse(mut value: Value) -> Result<Vec<GifItem>> {
    for _ in 0..5 {
        if let Some(raw) = value.as_str() {
            if raw.trim().is_empty() {
                return Ok(vec![]);
            }
            value = serde_json::from_str(raw)?;
        }
        if value.is_null() {
            return Ok(vec![]);
        }
        if let Some(items) = value.as_array() {
            let parsed: Vec<_> = items.iter().filter_map(normalize).collect();
            return if !items.is_empty() && parsed.is_empty() {
                Err(ZaloError::api(
                    None,
                    "GIF response contains no usable media",
                ))
            } else {
                Ok(parsed)
            };
        }
        value = ["data_list", "gifs", "items", "data"]
            .iter()
            .find_map(|key| value.get(*key).cloned())
            .ok_or_else(|| ZaloError::api(None, "Unexpected GIF response format"))?;
    }
    Err(ZaloError::api(None, "GIF response nesting exceeds limit"))
}

fn media_url(value: &Value) -> Option<&str> {
    value
        .as_str()
        .or_else(|| value.get("url")?.as_str())
        .filter(|url| !url.trim().is_empty())
}

fn normalize(value: &Value) -> Option<GifItem> {
    let mut object = value.as_object()?.clone();
    let media = ["gifUrl", "gif_url", "url", "normal", "original", "hd"]
        .iter()
        .filter_map(|key| value.get(*key))
        .find(|media| media_url(media).is_some())?;
    let url = media_url(media)?.to_owned();
    let thumb = ["thumbUrl", "thumb_url", "thumb", "preview"]
        .iter()
        .filter_map(|key| value.get(*key))
        .find_map(media_url)
        .unwrap_or(&url)
        .to_owned();
    for key in [
        "gifUrl",
        "gif_url",
        "url",
        "normal",
        "thumbUrl",
        "thumb_url",
        "thumb",
    ] {
        object.remove(key);
    }
    object.insert("gifUrl".into(), Value::String(url));
    object.insert("thumbUrl".into(), Value::String(thumb));
    for dimension in ["width", "height"] {
        if !object.contains_key(dimension) {
            if let Some(size) = media.get(dimension) {
                object.insert(dimension.into(), size.clone());
            }
        }
    }
    serde_json::from_value(Value::Object(object)).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn wrappers_legacy_urls_and_empty_pages_are_supported() {
        let legacy = json!({"id": "one", "normal": "https://cdn.test/one.gif", "thumb": "https://cdn.test/thumb.png", "width": "200"});
        for wrapper in [
            json!([legacy.clone()]),
            json!({"gifs": [legacy.clone()]}),
            json!({"data": {"data_list": [legacy.clone()]}}),
            Value::String(json!({"items": [legacy]}).to_string()),
        ] {
            let parsed = parse(wrapper).unwrap();
            assert_eq!(parsed.len(), 1);
            assert_eq!(parsed[0].url, "https://cdn.test/one.gif");
            assert_eq!(parsed[0].width, 200);
        }
        assert!(
            parse(json!({"data_list": [], "has_more": 0}))
                .unwrap()
                .is_empty()
        );
        assert!(parse(json!({"unexpected": []})).is_err());
        assert!(parse(json!({"data_list": [{"id": "missing-media"}]})).is_err());
    }

    #[test]
    fn original_media_fallback_and_mixed_malformed_rows() {
        let parsed = parse(
            json!({"data_list": [null, {"id":"bad"}, {"id":"ok", "normal":null,
            "original":{"url":"https://cdn.test/original.gif","width":"640","height":"480"}}]}),
        )
        .unwrap();
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].thumb, parsed[0].url);
        assert_eq!((parsed[0].width, parsed[0].height), (640, 480));
    }
}
