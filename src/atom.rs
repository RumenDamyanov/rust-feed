use crate::error::Error;
use crate::escape::{escape_xml, looks_like_html};
use crate::model::{Author, Feed, Item, item_html_and_text, item_id, parse_author};

const ATOM_NS: &str = "http://www.w3.org/2005/Atom";

impl Feed {
    /// Render Atom 1.0.
    ///
    /// The channel needs a title, a description, a link, and an updated time.
    /// Each item needs a title and an id (`guid` or `link`). The self link is
    /// written only when a feed URL was set.
    pub fn to_atom(&self) -> Result<String, Error> {
        self.require_channel()?;
        let updated = self.updated().ok_or(Error::Required("updated"))?;
        let mut out = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<feed xmlns=\"");
        out.push_str(ATOM_NS);
        out.push_str("\">\n");
        xml_text(&mut out, "title", self.title());
        xml_text(&mut out, "subtitle", self.description());
        xml_text(&mut out, "id", self.link());
        out.push_str("  <link href=\"");
        out.push_str(&escape_xml(self.link()));
        out.push_str("\" rel=\"alternate\" type=\"text/html\"/>\n");
        if let Some(feed_url) = self.feed_url() {
            out.push_str("  <link href=\"");
            out.push_str(&escape_xml(feed_url));
            out.push_str("\" rel=\"self\" type=\"application/atom+xml\"/>\n");
        }
        xml_text(&mut out, "updated", &format_rfc3339(updated));
        if let Some(copyright) = self.copyright() {
            xml_text(&mut out, "rights", copyright);
        }
        if let Some(editor) = self.managing_editor() {
            write_author(&mut out, &parse_author(editor), 1);
        }
        out.push_str("  <generator uri=\"https://github.com/RumenDamyanov/rust-feed\" version=\"");
        out.push_str(env!("CARGO_PKG_VERSION"));
        out.push_str("\">rumenx-feed</generator>\n");
        for item in self.items() {
            write_entry(&mut out, item, updated)?;
        }
        out.push_str("</feed>\n");
        Ok(out)
    }
}

fn write_entry(
    out: &mut String,
    item: &Item,
    feed_updated: chrono::DateTime<chrono::Utc>,
) -> Result<(), Error> {
    if item.title.trim().is_empty() {
        return Err(Error::Required("item title"));
    }
    let id = item_id(item).ok_or(Error::Required("item id"))?;
    let updated = item.updated.or(item.published).unwrap_or(feed_updated);
    out.push_str("  <entry>\n");
    xml_text(out, "title", &item.title);
    xml_text(out, "id", id);
    if let Some(link) = &item.link {
        out.push_str("    <link href=\"");
        out.push_str(&escape_xml(link));
        out.push_str("\" rel=\"alternate\" type=\"text/html\"/>\n");
    }
    xml_text(out, "updated", &format_rfc3339(updated));
    if let Some(published) = item.published {
        xml_text(out, "published", &format_rfc3339(published));
    }
    if let Some(summary) = item.summary.as_deref().filter(|value| !value.is_empty()) {
        xml_text(out, "summary", summary);
    } else if !item.description.is_empty() && !looks_like_html(&item.description) {
        xml_text(out, "summary", &item.description);
    }
    let (html, text) = item_html_and_text(item);
    if let Some(html) = html {
        out.push_str("    <content type=\"html\">");
        out.push_str(&escape_xml(html));
        out.push_str("</content>\n");
    } else if let Some(text) = text {
        out.push_str("    <content type=\"text\">");
        out.push_str(&escape_xml(text));
        out.push_str("</content>\n");
    }
    if let Some(author) = &item.author {
        write_author(out, &parse_author(author), 2);
    }
    for category in &item.categories {
        out.push_str("    <category term=\"");
        out.push_str(&escape_xml(category));
        out.push_str("\"/>\n");
    }
    if let Some(source) = &item.source {
        out.push_str("    <source>\n      <id>");
        out.push_str(&escape_xml(&source.url));
        out.push_str("</id>\n");
        if let Some(title) = &source.title {
            out.push_str("      <title>");
            out.push_str(&escape_xml(title));
            out.push_str("</title>\n");
        }
        out.push_str("    </source>\n");
    }
    out.push_str("  </entry>\n");
    Ok(())
}

fn write_author(out: &mut String, author: &Author, depth: usize) {
    let pad = if depth == 1 { "  " } else { "    " };
    out.push_str(pad);
    out.push_str("<author>\n");
    out.push_str(pad);
    out.push_str("  <name>");
    out.push_str(&escape_xml(&author.name));
    out.push_str("</name>\n");
    if let Some(email) = &author.email {
        out.push_str(pad);
        out.push_str("  <email>");
        out.push_str(&escape_xml(email));
        out.push_str("</email>\n");
    }
    out.push_str(pad);
    out.push_str("</author>\n");
}

fn xml_text(out: &mut String, name: &str, value: &str) {
    out.push_str("  <");
    out.push_str(name);
    out.push('>');
    out.push_str(&escape_xml(value));
    out.push_str("</");
    out.push_str(name);
    out.push_str(">\n");
}

pub(crate) fn format_rfc3339(value: chrono::DateTime<chrono::Utc>) -> String {
    value.to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}
