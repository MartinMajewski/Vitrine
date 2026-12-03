//! A finished Meshy model and the parsing of one list page.
use crate::Error;
use serde_json::Value;

/// The Meshy task types whose results are 3D models.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Text,
    Image,
    MultiImage,
    Remesh,
    Retexture,
}

impl Kind {
    pub const ALL: [Kind; 5] = [
        Kind::Text,
        Kind::Image,
        Kind::MultiImage,
        Kind::Remesh,
        Kind::Retexture,
    ];

    /// Path under `https://api.meshy.ai/openapi/`.
    pub fn path(self) -> &'static str {
        match self {
            Kind::Text => "v2/text-to-3d",
            Kind::Image => "v1/image-to-3d",
            Kind::MultiImage => "v1/multi-image-to-3d",
            Kind::Remesh => "v1/remesh",
            Kind::Retexture => "v1/retexture",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Kind::Text => "Text to 3D",
            Kind::Image => "Image to 3D",
            Kind::MultiImage => "Multi-image to 3D",
            Kind::Remesh => "Remesh",
            Kind::Retexture => "Retexture",
        }
    }
}

/// One finished model in the account.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub id: String,
    pub kind: Kind,
    /// Name, else prompt, else kind and short id.
    pub title: String,
    /// Milliseconds since the epoch; 0 when Meshy didn't say.
    pub created_at: i64,
    pub thumbnail_url: Option<String>,
    pub glb_url: Option<String>,
}

/// One list page: its finished models and whether Meshy may have more.
#[derive(Debug, PartialEq)]
pub struct Page {
    pub items: Vec<Item>,
    /// The page was full, so the next page may hold more tasks.
    pub more: bool,
}

/// Parses one list answer. Accepts a bare array (documented) or an object wrapping it in
/// `result`, `items` or `data`. Only `SUCCEEDED` tasks with an `id` become items.
pub fn parse_page(kind: Kind, json: &str, page_size: usize) -> Result<Page, Error> {
    let v: Value = serde_json::from_str(json).map_err(|e| Error::Parse(e.to_string()))?;
    let tasks = match &v {
        Value::Array(a) => a,
        Value::Object(o) => ["result", "items", "data"]
            .iter()
            .find_map(|k| o.get(*k).and_then(Value::as_array))
            .ok_or_else(|| Error::Parse("no task list in the answer".into()))?,
        _ => return Err(Error::Parse("no task list in the answer".into())),
    };
    let text = |t: &Value, k: &str| {
        t.get(k)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(String::from)
    };
    let items = tasks
        .iter()
        .filter(|t| t.get("status").and_then(Value::as_str) == Some("SUCCEEDED"))
        .filter_map(|t| {
            let id = text(t, "id")?;
            let title = ["name", "prompt", "texture_prompt"]
                .iter()
                .find_map(|k| text(t, k))
                .unwrap_or_else(|| format!("{} {}", kind.label(), &id[..id.len().min(8)]));
            Some(Item {
                kind,
                title,
                created_at: t.get("created_at").and_then(Value::as_i64).unwrap_or(0),
                thumbnail_url: text(t, "thumbnail_url"),
                glb_url: t.get("model_urls").and_then(|m| text(m, "glb")),
                id,
            })
        })
        .collect();
    Ok(Page {
        items,
        more: tasks.len() >= page_size,
    })
}

/// Adds `new` to `list`: one entry per id (the newer copy wins), newest first.
pub fn merge(list: &mut Vec<Item>, new: Vec<Item>) {
    for item in new {
        match list.iter_mut().find(|i| i.id == item.id) {
            Some(old) => *old = item,
            None => list.push(item),
        }
    }
    list.sort_by_key(|a| std::cmp::Reverse(a.created_at));
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &str = include_str!("../tests/fixtures/text-to-3d.json");

    #[test]
    fn fixture_parses_to_finished_items() {
        let page = parse_page(Kind::Text, FIXTURE, 100).unwrap();
        assert!(!page.items.is_empty());
        for i in &page.items {
            assert!(!i.id.is_empty() && !i.title.is_empty());
            assert!(i.created_at > 0);
        }
        assert!(page.items.iter().any(|i| i.glb_url.is_some()));
        assert!(page.items.iter().any(|i| i.thumbnail_url.is_some()));
    }

    #[test]
    fn only_succeeded_tasks_count_and_titles_fall_back() {
        let json = r#"[
            {"id":"a1","status":"SUCCEEDED","prompt":"a red car","created_at":2,
             "thumbnail_url":"https://t/a.png","model_urls":{"glb":"https://m/a.glb"}},
            {"id":"b2","status":"FAILED","prompt":"broken","created_at":3},
            {"id":"c3","status":"IN_PROGRESS","created_at":4},
            {"id":"d4abcdefghij","status":"SUCCEEDED","created_at":1},
            {"status":"SUCCEEDED","prompt":"no id"}
        ]"#;
        let page = parse_page(Kind::Remesh, json, 5).unwrap();
        assert!(page.more);
        let ids: Vec<_> = page.items.iter().map(|i| i.id.as_str()).collect();
        assert_eq!(ids, ["a1", "d4abcdefghij"]);
        assert_eq!(page.items[0].title, "a red car");
        assert_eq!(page.items[0].glb_url.as_deref(), Some("https://m/a.glb"));
        assert_eq!(page.items[1].title, "Remesh d4abcdef");
        assert_eq!(page.items[1].glb_url, None);
    }

    #[test]
    fn wrapped_answers_and_short_pages() {
        let json = r#"{"result":[{"id":"x","status":"SUCCEEDED","name":"Named"}]}"#;
        let page = parse_page(Kind::Image, json, 24).unwrap();
        assert!(!page.more);
        assert_eq!(page.items[0].title, "Named");
        assert!(
            parse_page(Kind::Image, r#"{"items":[]}"#, 24)
                .unwrap()
                .items
                .is_empty()
        );
        assert!(matches!(
            parse_page(Kind::Image, r#"{"message":"nope"}"#, 24),
            Err(Error::Parse(_))
        ));
        assert!(matches!(
            parse_page(Kind::Image, "not json", 24),
            Err(Error::Parse(_))
        ));
    }

    fn item(id: &str, t: i64) -> Item {
        Item {
            id: id.into(),
            kind: Kind::Text,
            title: id.into(),
            created_at: t,
            thumbnail_url: None,
            glb_url: None,
        }
    }

    #[test]
    fn merge_sorts_newest_first_and_drops_duplicates() {
        let mut list = vec![item("a", 5), item("b", 1)];
        merge(&mut list, vec![item("c", 3), item("a", 5), item("d", 9)]);
        let ids: Vec<_> = list.iter().map(|i| i.id.as_str()).collect();
        assert_eq!(ids, ["d", "a", "c", "b"]);
        merge(&mut list, Vec::new());
        assert_eq!(list.len(), 4);
        let mut empty = Vec::new();
        merge(&mut empty, Vec::new());
        assert!(empty.is_empty());
    }
}
