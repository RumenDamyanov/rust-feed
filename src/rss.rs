use crate::error::Error;
use crate::escape::escape_xml;
use crate::model::{Feed, Image, Item, item_rss_description};

impl Feed {
    /// Render RSS 2.0.
    ///
    /// The channel needs a title, a description, and a link. Each item needs a
    /// title or a description. Dates use RFC 1123 in UTC.
    pub fn to_rss(&self) -> Result<String, Error> {
        self.require_channel()?;
        let mut out = String::from(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<rss version=\"2.0\">\n  <channel>\n",
        );
        xml_element(&mut out, 2, "title", self.title());
        xml_element(&mut out, 2, "description", self.description());
        xml_element(&mut out, 2, "link", self.link());
        if let Some(language) = self.language() {
            xml_element(&mut out, 2, "language", language);
        }
        if let Some(copyright) = self.copyright() {
            xml_element(&mut out, 2, "copyright", copyright);
        }
        if let Some(editor) = self.managing_editor() {
            xml_element(&mut out, 2, "managingEditor", editor);
        }
        if let Some(webmaster) = self.webmaster() {
            xml_element(&mut out, 2, "webMaster", webmaster);
        }
        if let Some(updated) = self.updated() {
            xml_element(&mut out, 2, "lastBuildDate", &format_rfc1123(updated));
        }
        if let Some(ttl) = self.ttl() {
            xml_element(&mut out, 2, "ttl", &ttl.to_string());
        }
        if let Some(image) = self.image() {
            write_image(&mut out, image);
        }
        for item in self.items() {
            write_item(&mut out, item);
        }
        out.push_str("  </channel>\n</rss>\n");
        Ok(out)
    }
}

fn write_image(out: &mut String, image: &Image) {
    out.push_str("    <image>\n");
    xml_element(out, 3, "url", &image.url);
    xml_element(out, 3, "title", &image.title);
    xml_element(out, 3, "link", &image.link);
    if let Some(width) = image.width {
        xml_element(out, 3, "width", &width.to_string());
    }
    if let Some(height) = image.height {
        xml_element(out, 3, "height", &height.to_string());
    }
    out.push_str("    </image>\n");
}

fn write_item(out: &mut String, item: &Item) {
    let description = item_rss_description(item);
    out.push_str("    <item>\n");
    if !item.title.is_empty() {
        xml_element(out, 3, "title", &item.title);
    }
    if !description.is_empty() {
        xml_element(out, 3, "description", &description);
    }
    if let Some(link) = &item.link {
        xml_element(out, 3, "link", link);
    }
    if let Some(author) = &item.author {
        xml_element(out, 3, "author", author);
    }
    for category in &item.categories {
        xml_element(out, 3, "category", category);
    }
    if let Some(comments) = &item.comments {
        xml_element(out, 3, "comments", comments);
    }
    if let Some(enclosure) = &item.enclosure {
        out.push_str("      <enclosure url=\"");
        out.push_str(&escape_xml(&enclosure.url));
        out.push_str("\" length=\"");
        out.push_str(&enclosure.length.to_string());
        out.push_str("\" type=\"");
        out.push_str(&escape_xml(&enclosure.mime_type));
        out.push_str("\"/>\n");
    }
    if let Some(guid) = &item.guid {
        xml_element(out, 3, "guid", guid);
    }
    if let Some(published) = item.published {
        xml_element(out, 3, "pubDate", &format_rfc1123(published));
    }
    if let Some(source) = &item.source {
        out.push_str("      <source url=\"");
        out.push_str(&escape_xml(&source.url));
        out.push_str("\">");
        out.push_str(&escape_xml(source.title.as_deref().unwrap_or("")));
        out.push_str("</source>\n");
    }
    out.push_str("    </item>\n");
}

fn xml_element(out: &mut String, depth: usize, name: &str, value: &str) {
    for _ in 0..depth {
        out.push_str("  ");
    }
    out.push('<');
    out.push_str(name);
    out.push('>');
    out.push_str(&escape_xml(value));
    out.push_str("</");
    out.push_str(name);
    out.push_str(">\n");
}

pub(crate) fn format_rfc1123(value: chrono::DateTime<chrono::Utc>) -> String {
    value.format("%a, %d %b %Y %H:%M:%S GMT").to_string()
}
