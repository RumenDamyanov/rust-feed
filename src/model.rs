use chrono::{DateTime, Utc};
use url::Url;

use crate::error::Error;

/// Media type for an RSS 2.0 document.
pub const RSS_MIME: &str = "application/rss+xml";

/// Media type for an Atom 1.0 document.
pub const ATOM_MIME: &str = "application/atom+xml";

/// JSON Feed 1.1 version URL.
pub const JSON_FEED_VERSION: &str = "https://jsonfeed.org/version/1.1";

/// Media type for a JSON Feed document.
pub const JSON_FEED_MIME: &str = "application/feed+json";

/// A person attached to a feed or an item.
///
/// The stored author string may be `email (name)`, a bare email, or a name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Author {
    /// Display name. A bare email is used as the name when no name was given.
    pub name: String,
    /// Email address, when the source string contained one.
    pub email: Option<String>,
}

/// The channel image used by RSS, and as the JSON Feed icon.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Image {
    /// Absolute image URL.
    pub url: String,
    /// Image title. RSS requires this.
    pub title: String,
    /// Page URL for the image. RSS requires this.
    pub link: String,
    /// Width in pixels.
    pub width: Option<u32>,
    /// Height in pixels.
    pub height: Option<u32>,
}

/// A media file attached to an item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Enclosure {
    /// Absolute file URL.
    pub url: String,
    /// MIME type, such as `audio/mpeg`.
    pub mime_type: String,
    /// File size in bytes. RSS requires this.
    pub length: u64,
    /// Optional title used by JSON Feed.
    pub title: Option<String>,
    /// Duration in seconds. `0` is omitted from JSON Feed.
    pub duration: Option<u32>,
}

/// The feed or site an item came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source {
    /// Absolute source URL.
    pub url: String,
    /// Optional source title.
    pub title: Option<String>,
}

/// A JSON Feed 1.1 hub.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hub {
    /// Hub protocol, such as `rssCloud` or `websub`.
    pub hub_type: String,
    /// Absolute hub URL.
    pub url: String,
}

/// One entry in the feed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    /// Item title.
    pub title: String,
    /// Item summary or body.
    pub description: String,
    /// Explicit HTML body for JSON Feed and Atom.
    pub content_html: Option<String>,
    /// Explicit plain-text body.
    pub content_text: Option<String>,
    /// Short summary. Falls back to `description` when this is unset.
    pub summary: Option<String>,
    /// Absolute page URL.
    pub link: Option<String>,
    /// Stable id. JSON Feed uses this, then `link`.
    pub guid: Option<String>,
    /// Author string: `email (name)`, a bare email, or a name.
    pub author: Option<String>,
    /// Publication time.
    pub published: Option<DateTime<Utc>>,
    /// Modification time.
    pub updated: Option<DateTime<Utc>>,
    /// Categories. JSON Feed writes these as tags.
    pub categories: Vec<String>,
    /// Absolute URL of a comments page.
    pub comments: Option<String>,
    /// Item language.
    pub language: Option<String>,
    /// URL of a page this item is about, when it is not the item URL.
    pub external_url: Option<String>,
    /// Banner image URL.
    pub banner_image: Option<String>,
    /// Primary image URL.
    pub image: Option<String>,
    /// RSS enclosure. Also the first JSON Feed attachment.
    pub enclosure: Option<Enclosure>,
    /// Extra JSON Feed attachments. RSS writes only [`Self::enclosure`].
    pub enclosures: Vec<Enclosure>,
    /// Source feed for a copied item.
    pub source: Option<Source>,
    /// JSON Feed extension keys. Each key starts with `_` and a letter.
    pub extensions: Vec<(String, String)>,
}

impl Item {
    /// Create an item with a title and an empty body.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            description: String::new(),
            content_html: None,
            content_text: None,
            summary: None,
            link: None,
            guid: None,
            author: None,
            published: None,
            updated: None,
            categories: Vec::new(),
            comments: None,
            language: None,
            external_url: None,
            banner_image: None,
            image: None,
            enclosure: None,
            enclosures: Vec::new(),
            source: None,
            extensions: Vec::new(),
        }
    }
}

/// A syndication feed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Feed {
    title: String,
    description: String,
    link: String,
    language: Option<String>,
    copyright: Option<String>,
    managing_editor: Option<String>,
    webmaster: Option<String>,
    ttl: Option<u32>,
    updated: Option<DateTime<Utc>>,
    image: Option<Image>,
    feed_url: Option<String>,
    favicon: Option<String>,
    user_comment: Option<String>,
    next_url: Option<String>,
    expired: Option<bool>,
    hubs: Vec<Hub>,
    extensions: Vec<(String, String)>,
    items: Vec<Item>,
}

impl Default for Feed {
    fn default() -> Self {
        Self::new()
    }
}

impl Feed {
    /// Create an empty feed.
    ///
    /// The updated time stays unset. Rendering does not call the clock.
    pub fn new() -> Self {
        Self {
            title: String::new(),
            description: String::new(),
            link: String::new(),
            language: None,
            copyright: None,
            managing_editor: None,
            webmaster: None,
            ttl: None,
            updated: None,
            image: None,
            feed_url: None,
            favicon: None,
            user_comment: None,
            next_url: None,
            expired: None,
            hubs: Vec::new(),
            extensions: Vec::new(),
            items: Vec::new(),
        }
    }

    /// Channel title.
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Channel description.
    pub fn description(&self) -> &str {
        &self.description
    }

    /// Channel home page.
    pub fn link(&self) -> &str {
        &self.link
    }

    /// Number of items.
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Whether the feed has no items.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Items in insertion order.
    pub fn items(&self) -> &[Item] {
        &self.items
    }

    /// Set the channel title.
    pub fn set_title(&mut self, title: impl Into<String>) -> Result<&mut Self, Error> {
        self.title = require_text(title.into(), "title")?;
        Ok(self)
    }

    /// Set the channel description.
    pub fn set_description(&mut self, description: impl Into<String>) -> Result<&mut Self, Error> {
        self.description = require_text(description.into(), "description")?;
        Ok(self)
    }

    /// Set the channel home page. The URL must be absolute `http` or `https`.
    pub fn set_link(&mut self, link: impl Into<String>) -> Result<&mut Self, Error> {
        let link = link.into();
        validate_absolute_url(&link, "link")?;
        self.link = link;
        Ok(self)
    }

    /// Set the channel language, such as `en`.
    pub fn set_language(&mut self, language: impl Into<String>) -> Result<&mut Self, Error> {
        self.language = Some(require_text(language.into(), "language")?);
        Ok(self)
    }

    /// Set the copyright line.
    pub fn set_copyright(&mut self, copyright: impl Into<String>) -> Result<&mut Self, Error> {
        self.copyright = Some(require_text(copyright.into(), "copyright")?);
        Ok(self)
    }

    /// Set the managing editor. Use `email (name)`, a bare email, or a name.
    pub fn set_managing_editor(&mut self, editor: impl Into<String>) -> Result<&mut Self, Error> {
        self.managing_editor = Some(require_text(editor.into(), "managing editor")?);
        Ok(self)
    }

    /// Set the webmaster.
    pub fn set_webmaster(&mut self, webmaster: impl Into<String>) -> Result<&mut Self, Error> {
        self.webmaster = Some(require_text(webmaster.into(), "webmaster")?);
        Ok(self)
    }

    /// Set the RSS time to live, in minutes. `0` is stored and written.
    pub fn set_ttl(&mut self, minutes: u32) -> &mut Self {
        self.ttl = Some(minutes);
        self
    }

    /// Set the channel update time.
    pub fn set_updated(&mut self, updated: DateTime<Utc>) -> &mut Self {
        self.updated = Some(updated);
        self
    }

    /// Set the channel image.
    pub fn set_image(&mut self, image: Image) -> Result<&mut Self, Error> {
        validate_image(&image)?;
        self.image = Some(image);
        Ok(self)
    }

    /// Set the URL of this feed document.
    pub fn set_feed_url(&mut self, feed_url: impl Into<String>) -> Result<&mut Self, Error> {
        let feed_url = feed_url.into();
        validate_absolute_url(&feed_url, "feed URL")?;
        self.feed_url = Some(feed_url);
        Ok(self)
    }

    /// Set the favicon URL.
    pub fn set_favicon(&mut self, favicon: impl Into<String>) -> Result<&mut Self, Error> {
        let favicon = favicon.into();
        validate_absolute_url(&favicon, "favicon")?;
        self.favicon = Some(favicon);
        Ok(self)
    }

    /// Set the JSON Feed user comment.
    pub fn set_user_comment(&mut self, comment: impl Into<String>) -> Result<&mut Self, Error> {
        self.user_comment = Some(require_text(comment.into(), "user comment")?);
        Ok(self)
    }

    /// Set the JSON Feed next URL.
    pub fn set_next_url(&mut self, next_url: impl Into<String>) -> Result<&mut Self, Error> {
        let next_url = next_url.into();
        validate_absolute_url(&next_url, "next URL")?;
        self.next_url = Some(next_url);
        Ok(self)
    }

    /// Set the JSON Feed expired flag. `false` is written, not omitted.
    pub fn set_expired(&mut self, expired: bool) -> &mut Self {
        self.expired = Some(expired);
        self
    }

    /// Replace the JSON Feed hubs.
    pub fn set_hubs(&mut self, hubs: Vec<Hub>) -> Result<&mut Self, Error> {
        for hub in &hubs {
            require_nonempty(&hub.hub_type, "hub type")?;
            validate_absolute_url(&hub.url, "hub URL")?;
        }
        self.hubs = hubs;
        Ok(self)
    }

    /// Add a JSON Feed extension. The key must start with `_` and a letter.
    ///
    /// The value is written as a JSON string.
    pub fn add_extension(
        &mut self,
        key: impl Into<String>,
        value: impl Into<String>,
    ) -> Result<&mut Self, Error> {
        let key = key.into();
        validate_extension_key(&key)?;
        self.extensions.push((key, value.into()));
        Ok(self)
    }

    /// Add an item.
    ///
    /// # Examples
    ///
    /// ```
    /// use rumenx_feed::{Feed, Item};
    ///
    /// let mut item = Item::new("Hello");
    /// item.description = "A post".to_owned();
    /// item.link = Some("https://example.com/hello".to_owned());
    ///
    /// let mut feed = Feed::new();
    /// feed.set_title("Blog")
    ///     .unwrap()
    ///     .set_description("Posts")
    ///     .unwrap()
    ///     .set_link("https://example.com")
    ///     .unwrap()
    ///     .add_item(item)
    ///     .unwrap();
    /// assert!(feed.to_rss().unwrap().contains("<title>Hello</title>"));
    /// ```
    pub fn add_item(&mut self, item: Item) -> Result<&mut Self, Error> {
        validate_item(&item)?;
        self.items.push(item);
        Ok(self)
    }

    pub(crate) fn language(&self) -> Option<&str> {
        self.language.as_deref()
    }

    pub(crate) fn copyright(&self) -> Option<&str> {
        self.copyright.as_deref()
    }

    pub(crate) fn managing_editor(&self) -> Option<&str> {
        self.managing_editor.as_deref()
    }

    pub(crate) fn webmaster(&self) -> Option<&str> {
        self.webmaster.as_deref()
    }

    pub(crate) fn ttl(&self) -> Option<u32> {
        self.ttl
    }

    pub(crate) fn updated(&self) -> Option<DateTime<Utc>> {
        self.updated
    }

    pub(crate) fn image(&self) -> Option<&Image> {
        self.image.as_ref()
    }

    pub(crate) fn feed_url(&self) -> Option<&str> {
        self.feed_url.as_deref()
    }

    pub(crate) fn favicon(&self) -> Option<&str> {
        self.favicon.as_deref()
    }

    pub(crate) fn user_comment(&self) -> Option<&str> {
        self.user_comment.as_deref()
    }

    pub(crate) fn next_url(&self) -> Option<&str> {
        self.next_url.as_deref()
    }

    pub(crate) fn expired(&self) -> Option<bool> {
        self.expired
    }

    pub(crate) fn hubs(&self) -> &[Hub] {
        &self.hubs
    }

    pub(crate) fn extensions(&self) -> &[(String, String)] {
        &self.extensions
    }

    pub(crate) fn require_channel(&self) -> Result<(), Error> {
        if self.title.is_empty() {
            return Err(Error::Required("title"));
        }
        if self.description.is_empty() {
            return Err(Error::Required("description"));
        }
        if self.link.is_empty() {
            return Err(Error::Required("link"));
        }
        Ok(())
    }
}

pub(crate) fn require_nonempty(value: &str, context: &'static str) -> Result<(), Error> {
    if value.trim().is_empty() {
        Err(Error::Required(context))
    } else {
        Ok(())
    }
}

pub(crate) fn require_text(value: String, context: &'static str) -> Result<String, Error> {
    require_nonempty(&value, context)?;
    Ok(value)
}

pub(crate) fn validate_absolute_url(value: &str, context: &'static str) -> Result<(), Error> {
    let url = Url::parse(value).map_err(|_| Error::InvalidUrl {
        context,
        value: value.to_owned(),
    })?;
    if url.scheme() != "http" && url.scheme() != "https" {
        return Err(Error::InvalidUrl {
            context,
            value: value.to_owned(),
        });
    }
    Ok(())
}

pub(crate) fn validate_extension_key(key: &str) -> Result<(), Error> {
    let mut chars = key.chars();
    let underscore = chars.next() == Some('_');
    let letter = chars.next().is_some_and(|ch| ch.is_ascii_alphabetic());
    let rest_ok = chars.all(|ch| ch.is_ascii_alphanumeric() || ch == '_');
    if underscore && letter && rest_ok {
        Ok(())
    } else {
        Err(Error::InvalidExtension(key.to_owned()))
    }
}

fn validate_image(image: &Image) -> Result<(), Error> {
    validate_absolute_url(&image.url, "image URL")?;
    if image.title.trim().is_empty() {
        return Err(Error::Required("image title"));
    }
    validate_absolute_url(&image.link, "image link")?;
    Ok(())
}

fn validate_enclosure(enclosure: &Enclosure, context: &'static str) -> Result<(), Error> {
    validate_absolute_url(&enclosure.url, context)?;
    if enclosure.mime_type.trim().is_empty() {
        return Err(Error::Required("enclosure type"));
    }
    Ok(())
}

fn validate_item(item: &Item) -> Result<(), Error> {
    let has_body = !item.title.trim().is_empty()
        || !item.description.trim().is_empty()
        || item
            .content_html
            .as_ref()
            .is_some_and(|value| !value.trim().is_empty())
        || item
            .content_text
            .as_ref()
            .is_some_and(|value| !value.trim().is_empty());
    if !has_body {
        return Err(Error::Required("item title or content"));
    }
    if let Some(link) = &item.link {
        validate_absolute_url(link, "item link")?;
    }
    if let Some(guid) = &item.guid {
        if guid.trim().is_empty() {
            return Err(Error::Required("item id"));
        }
    }
    if let Some(author) = &item.author {
        if author.trim().is_empty() {
            return Err(Error::Required("item author"));
        }
    }
    if let Some(comments) = &item.comments {
        validate_absolute_url(comments, "comments URL")?;
    }
    if let Some(language) = &item.language {
        if language.trim().is_empty() {
            return Err(Error::Required("item language"));
        }
    }
    if let Some(url) = &item.external_url {
        validate_absolute_url(url, "external URL")?;
    }
    if let Some(url) = &item.banner_image {
        validate_absolute_url(url, "banner image")?;
    }
    if let Some(url) = &item.image {
        validate_absolute_url(url, "item image")?;
    }
    if let Some(enclosure) = &item.enclosure {
        validate_enclosure(enclosure, "enclosure URL")?;
    }
    for enclosure in &item.enclosures {
        validate_enclosure(enclosure, "enclosure URL")?;
    }
    if let Some(source) = &item.source {
        validate_absolute_url(&source.url, "source URL")?;
    }
    for (key, _) in &item.extensions {
        validate_extension_key(key)?;
    }
    for category in &item.categories {
        if category.trim().is_empty() {
            return Err(Error::Required("category"));
        }
    }
    Ok(())
}

pub(crate) fn parse_author(value: &str) -> Author {
    let value = value.trim();
    let email_token = value.split([' ', '(']).next().unwrap_or(value);
    if email_token.contains('@') {
        let name = value
            .split_once('(')
            .and_then(|(_, rest)| rest.split_once(')'))
            .map(|(name, _)| name.trim())
            .filter(|name| !name.is_empty())
            .unwrap_or(email_token);
        return Author {
            name: name.to_owned(),
            email: Some(email_token.to_owned()),
        };
    }
    Author {
        name: value.to_owned(),
        email: None,
    }
}

pub(crate) fn item_id(item: &Item) -> Option<&str> {
    item.guid
        .as_deref()
        .filter(|value| !value.is_empty())
        .or(item.link.as_deref())
}

pub(crate) fn item_html_and_text(item: &Item) -> (Option<&str>, Option<&str>) {
    if let Some(html) = item
        .content_html
        .as_deref()
        .filter(|value| !value.is_empty())
    {
        let text = item
            .content_text
            .as_deref()
            .filter(|value| !value.is_empty());
        return (Some(html), text);
    }
    if looks_like_html_description(item) {
        let text = item
            .content_text
            .as_deref()
            .filter(|value| !value.is_empty());
        return (Some(item.description.as_str()), text);
    }
    if let Some(text) = item
        .content_text
        .as_deref()
        .filter(|value| !value.is_empty())
    {
        return (None, Some(text));
    }
    if item.description.is_empty() {
        (None, None)
    } else {
        (None, Some(item.description.as_str()))
    }
}

fn looks_like_html_description(item: &Item) -> bool {
    crate::escape::looks_like_html(&item.description)
}

pub(crate) fn item_rss_description(item: &Item) -> String {
    if !item.description.is_empty() {
        return item.description.clone();
    }
    if let Some(html) = &item.content_html {
        if !html.is_empty() {
            return html.clone();
        }
    }
    item.content_text.clone().unwrap_or_default()
}
