use crate::error::Error;
use crate::escape::escape_json;
use crate::model::{Feed, Item, JSON_FEED_VERSION, item_html_and_text, item_id, parse_author};

impl Feed {
    /// Render JSON Feed 1.1.
    ///
    /// The feed needs a title. Each item needs an id and HTML or plain text.
    /// `false` for `expired` is written. Extension values are JSON strings.
    pub fn to_json(&self) -> Result<String, Error> {
        if self.title().is_empty() {
            return Err(Error::Required("title"));
        }
        if let (Some(next_url), Some(feed_url)) = (self.next_url(), self.feed_url()) {
            if next_url == feed_url {
                return Err(Error::NextUrlMatchesFeedUrl);
            }
        }

        let mut fields = Vec::new();
        fields.push(("version", Json::string(JSON_FEED_VERSION)));
        fields.push(("title", Json::string(self.title())));
        push_text(&mut fields, "home_page_url", self.link());
        push_opt(&mut fields, "feed_url", self.feed_url());
        push_text(&mut fields, "description", self.description());
        push_opt(&mut fields, "user_comment", self.user_comment());
        push_opt(&mut fields, "next_url", self.next_url());
        if let Some(image) = self.image() {
            fields.push(("icon", Json::string(&image.url)));
        }
        push_opt(&mut fields, "favicon", self.favicon());
        if let Some(editor) = self.managing_editor() {
            fields.push((
                "authors",
                Json::Array(vec![author_json(&parse_author(editor))]),
            ));
        }
        push_opt(&mut fields, "language", self.language());
        if let Some(expired) = self.expired() {
            fields.push(("expired", Json::Bool(expired)));
        }
        if !self.hubs().is_empty() {
            let hubs = self
                .hubs()
                .iter()
                .map(|hub| {
                    Json::Object(owned_fields(vec![
                        ("type", Json::string(&hub.hub_type)),
                        ("url", Json::string(&hub.url)),
                    ]))
                })
                .collect();
            fields.push(("hubs", Json::Array(hubs)));
        }
        let mut seen = Vec::new();
        let mut items = Vec::new();
        for item in self.items() {
            let (id, rendered) = render_item(item)?;
            if seen.iter().any(|existing: &String| existing == &id) {
                return Err(Error::DuplicateItemId(id));
            }
            seen.push(id);
            items.push(rendered);
        }
        fields.push(("items", Json::Array(items)));
        for (key, value) in self.extensions() {
            fields.push((key.as_str(), Json::string(value)));
        }
        Ok(write_json(&Json::Object(owned_fields(fields))))
    }
}

fn render_item(item: &Item) -> Result<(String, Json), Error> {
    let id = item_id(item).ok_or(Error::Required("item id"))?;
    let (html, text) = item_html_and_text(item);
    if html.is_none() && text.is_none() {
        return Err(Error::Required("item content"));
    }
    let mut fields = vec![("id", Json::string(id))];
    if let Some(link) = &item.link {
        fields.push(("url", Json::string(link)));
    }
    let external = item
        .external_url
        .as_deref()
        .or(item.source.as_ref().map(|source| source.url.as_str()));
    push_opt(&mut fields, "external_url", external);
    if !item.title.is_empty() {
        fields.push(("title", Json::string(&item.title)));
    }
    push_opt(&mut fields, "content_html", html);
    push_opt(&mut fields, "content_text", text);
    push_opt(
        &mut fields,
        "summary",
        item.summary.as_deref().filter(|value| !value.is_empty()),
    );
    push_opt(&mut fields, "image", item.image.as_deref());
    push_opt(&mut fields, "banner_image", item.banner_image.as_deref());
    if let Some(published) = item.published {
        fields.push((
            "date_published",
            Json::string(crate::atom::format_rfc3339(published)),
        ));
    }
    if let Some(updated) = item.updated {
        fields.push((
            "date_modified",
            Json::string(crate::atom::format_rfc3339(updated)),
        ));
    }
    if let Some(author) = &item.author {
        fields.push((
            "authors",
            Json::Array(vec![author_json(&parse_author(author))]),
        ));
    }
    if !item.categories.is_empty() {
        fields.push((
            "tags",
            Json::Array(item.categories.iter().map(Json::string).collect()),
        ));
    }
    push_opt(&mut fields, "language", item.language.as_deref());
    let attachments = attachments(item);
    if !attachments.is_empty() {
        fields.push(("attachments", Json::Array(attachments)));
    }
    for (key, value) in &item.extensions {
        fields.push((key.as_str(), Json::string(value)));
    }
    Ok((id.to_owned(), Json::Object(owned_fields(fields))))
}

fn attachments(item: &Item) -> Vec<Json> {
    let mut files = Vec::new();
    if let Some(enclosure) = &item.enclosure {
        files.push(enclosure);
    }
    for enclosure in &item.enclosures {
        if files.iter().any(|existing| existing.url == enclosure.url) {
            continue;
        }
        files.push(enclosure);
    }
    files
        .into_iter()
        .map(|enclosure| {
            let mut fields = vec![
                ("url", Json::string(&enclosure.url)),
                ("mime_type", Json::string(&enclosure.mime_type)),
            ];
            if let Some(title) = &enclosure.title {
                if !title.is_empty() {
                    fields.push(("title", Json::string(title)));
                }
            }
            if enclosure.length > 0 {
                fields.push(("size_in_bytes", Json::Number(enclosure.length)));
            }
            if let Some(duration) = enclosure.duration.filter(|seconds| *seconds > 0) {
                fields.push(("duration_in_seconds", Json::Number(u64::from(duration))));
            }
            Json::Object(owned_fields(fields))
        })
        .collect()
}

fn author_json(author: &crate::model::Author) -> Json {
    let mut fields = vec![("name", Json::string(&author.name))];
    if let Some(email) = &author.email {
        fields.push(("url", Json::string(format!("mailto:{email}"))));
    }
    Json::Object(owned_fields(fields))
}

fn push_text(fields: &mut Vec<(&str, Json)>, key: &'static str, value: &str) {
    push_opt(fields, key, Some(value));
}

fn push_opt(fields: &mut Vec<(&str, Json)>, key: &'static str, value: Option<&str>) {
    if let Some(value) = value.filter(|value| !value.is_empty()) {
        fields.push((key, Json::string(value)));
    }
}

fn owned_fields(fields: Vec<(&str, Json)>) -> Vec<(String, Json)> {
    fields
        .into_iter()
        .map(|(key, value)| (key.to_owned(), value))
        .collect()
}

enum Json {
    Bool(bool),
    Number(u64),
    String(String),
    Array(Vec<Json>),
    Object(Vec<(String, Json)>),
}

impl Json {
    fn string(value: impl Into<String>) -> Self {
        Self::String(value.into())
    }
}

fn write_json(value: &Json) -> String {
    let mut out = String::new();
    write_value(&mut out, value, 0);
    out.push('\n');
    out
}

fn write_value(out: &mut String, value: &Json, indent: usize) {
    match value {
        Json::Bool(true) => out.push_str("true"),
        Json::Bool(false) => out.push_str("false"),
        Json::Number(number) => out.push_str(&number.to_string()),
        Json::String(value) => {
            out.push('"');
            out.push_str(&escape_json(value));
            out.push('"');
        }
        Json::Array(items) if items.is_empty() => out.push_str("[]"),
        Json::Array(items) => {
            out.push_str("[\n");
            for (index, item) in items.iter().enumerate() {
                pad(out, indent + 1);
                write_value(out, item, indent + 1);
                if index + 1 != items.len() {
                    out.push(',');
                }
                out.push('\n');
            }
            pad(out, indent);
            out.push(']');
        }
        Json::Object(fields) => {
            out.push_str("{\n");
            for (index, (key, child)) in fields.iter().enumerate() {
                pad(out, indent + 1);
                out.push('"');
                out.push_str(&escape_json(key));
                out.push_str("\": ");
                write_value(out, child, indent + 1);
                if index + 1 != fields.len() {
                    out.push(',');
                }
                out.push('\n');
            }
            pad(out, indent);
            out.push('}');
        }
    }
}

fn pad(out: &mut String, indent: usize) {
    for _ in 0..indent {
        out.push_str("  ");
    }
}
