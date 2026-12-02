use chrono::{TimeZone, Utc};

use crate::{
    ATOM_MIME, Enclosure, Error, Feed, Hub, Image, Item, JSON_FEED_MIME, JSON_FEED_VERSION,
    RSS_MIME, Source,
};

fn time() -> chrono::DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 3, 1, 15, 4, 5).unwrap()
}

fn later() -> chrono::DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 3, 2, 8, 0, 0).unwrap()
}

fn channel(feed: &mut Feed) {
    feed.set_title("Blog & news")
        .unwrap()
        .set_description("Posts")
        .unwrap()
        .set_link("https://example.com")
        .unwrap()
        .set_updated(time());
}

fn rich_item() -> Item {
    let mut item = Item::new("Hello <world>");
    item.description = "A \"post\"".to_owned();
    item.summary = Some("Short".to_owned());
    item.link = Some("https://example.com/hello".to_owned());
    item.guid = Some("https://example.com/hello".to_owned());
    item.author = Some("ada@example.com (Ada Lovelace)".to_owned());
    item.published = Some(time());
    item.updated = Some(later());
    item.categories = vec!["rust".to_owned(), "feed".to_owned()];
    item.comments = Some("https://example.com/hello/comments".to_owned());
    item.language = Some("en".to_owned());
    item.external_url = Some("https://example.com/topic".to_owned());
    item.banner_image = Some("https://example.com/banner.jpg".to_owned());
    item.image = Some("https://example.com/hero.jpg".to_owned());
    item.enclosure = Some(Enclosure {
        url: "https://example.com/audio.mp3".to_owned(),
        mime_type: "audio/mpeg".to_owned(),
        length: 128,
        title: Some("Audio".to_owned()),
        duration: Some(90),
    });
    item.enclosures.push(Enclosure {
        url: "https://example.com/audio.mp3".to_owned(),
        mime_type: "audio/mpeg".to_owned(),
        length: 128,
        title: None,
        duration: Some(0),
    });
    item.enclosures.push(Enclosure {
        url: "https://example.com/notes.txt".to_owned(),
        mime_type: "text/plain".to_owned(),
        length: 0,
        title: Some(String::new()),
        duration: None,
    });
    item.source = Some(Source {
        url: "https://source.example/feed".to_owned(),
        title: Some("Source".to_owned()),
    });
    item.extensions
        .push(("_rumenx".to_owned(), "beta".to_owned()));
    item
}

#[test]
fn renders_rss_atom_and_json() {
    let mut feed = Feed::default();
    assert!(feed.is_empty());
    channel(&mut feed);
    feed.set_language("en")
        .unwrap()
        .set_copyright("Ada's notes")
        .unwrap()
        .set_managing_editor("ada@example.com (Ada Lovelace)")
        .unwrap()
        .set_webmaster("web@example.com")
        .unwrap()
        .set_ttl(0)
        .set_image(Image {
            url: "https://example.com/icon.png".to_owned(),
            title: "Icon".to_owned(),
            link: "https://example.com".to_owned(),
            width: Some(32),
            height: Some(32),
        })
        .unwrap()
        .set_feed_url("https://example.com/feed.xml")
        .unwrap()
        .set_favicon("https://example.com/favicon.ico")
        .unwrap()
        .set_user_comment("Preview")
        .unwrap()
        .set_next_url("https://example.com/feed?page=2")
        .unwrap()
        .set_expired(false)
        .set_hubs(vec![Hub {
            hub_type: "websub".to_owned(),
            url: "https://example.com/hub".to_owned(),
        }])
        .unwrap()
        .add_extension("_blog", "1")
        .unwrap()
        .add_item(rich_item())
        .unwrap();

    assert_eq!(feed.title(), "Blog & news");
    assert_eq!(feed.description(), "Posts");
    assert_eq!(feed.link(), "https://example.com");
    assert_eq!(feed.len(), 1);
    assert_eq!(feed.items()[0].title, "Hello <world>");
    assert_eq!(RSS_MIME, "application/rss+xml");
    assert_eq!(ATOM_MIME, "application/atom+xml");
    assert_eq!(JSON_FEED_MIME, "application/feed+json");
    assert_eq!(JSON_FEED_VERSION, "https://jsonfeed.org/version/1.1");

    let rss = feed.to_rss().unwrap();
    assert!(rss.contains("<rss version=\"2.0\">"));
    assert!(rss.contains("Ada&apos;s notes"));
    assert!(rss.contains("Blog &amp; news"));
    assert!(rss.contains("Hello &lt;world&gt;"));
    assert!(rss.contains("A &quot;post&quot;"));
    assert!(rss.contains("<ttl>0</ttl>"));
    assert!(rss.contains("<width>32</width>"));
    assert!(rss.contains("<height>32</height>"));
    assert!(rss.contains("Sun, 01 Mar 2026 15:04:05 GMT"));
    assert!(rss.contains("length=\"128\""));
    assert!(rss.contains("<category>rust</category>"));
    assert!(rss.contains("<source url=\"https://source.example/feed\">Source</source>"));

    let atom = feed.to_atom().unwrap();
    assert!(atom.contains("http://www.w3.org/2005/Atom"));
    assert!(atom.contains("rel=\"self\""));
    assert!(atom.contains("rumenx-feed"));
    assert!(atom.contains("<name>Ada Lovelace</name>"));
    assert!(atom.contains("<email>ada@example.com</email>"));
    assert!(atom.contains("<summary>Short</summary>"));
    assert!(atom.contains("type=\"text\""));
    assert!(atom.contains("<published>"));
    assert!(atom.contains("2026-03-02T08:00:00Z"));

    let json = feed.to_json().unwrap();
    assert!(json.contains("\"version\": \"https://jsonfeed.org/version/1.1\""));
    assert!(json.contains("\"expired\": false"));
    assert!(json.contains("\"_blog\": \"1\""));
    assert!(json.contains("\"_rumenx\": \"beta\""));
    assert!(json.contains("mailto:ada@example.com"));
    assert!(json.contains("\"duration_in_seconds\": 90"));
    assert!(json.contains("https://example.com/notes.txt"));
    assert_eq!(json.matches("audio.mp3").count(), 1);
    assert!(!json.contains("\"size_in_bytes\": 0"));
    assert!(json.contains("\"tags\""));
}

#[test]
fn plain_channel_omits_optional_fields() {
    let mut feed = Feed::new();
    channel(&mut feed);
    let mut item = Item::new("Only title");
    item.description = "Note".to_owned();
    item.link = Some("http://example.com/only".to_owned());
    item.author = Some("Ada Lovelace".to_owned());
    item.source = Some(Source {
        url: "https://source.example".to_owned(),
        title: None,
    });
    feed.add_item(item).unwrap();

    let rss = feed.to_rss().unwrap();
    assert!(!rss.contains("<language>"));
    assert!(!rss.contains("<ttl>"));
    assert!(!rss.contains("<image>"));
    assert!(rss.contains("<source url=\"https://source.example\"></source>"));
    let atom = feed.to_atom().unwrap();
    assert!(!atom.contains("rel=\"self\""));
    assert!(!atom.contains("<email>"));
    assert!(atom.contains("<updated>2026-03-01T15:04:05Z</updated>"));
    let json = feed.to_json().unwrap();
    assert!(json.contains("\"items\": []") || json.contains("\"id\""));
    assert!(!json.contains("\"expired\""));
    assert!(!json.contains("mailto:"));
    assert!(!json.contains("\"content_text\": \"\""));
}

#[test]
fn description_fallbacks_and_authors() {
    let mut html = Item::new("Html");
    html.description = "<p>Body</p>".to_owned();
    html.guid = Some("html".to_owned());
    html.content_text = Some("plain".to_owned());
    html.author = Some("ada@example.com".to_owned());
    html.published = Some(time());

    let mut html_only = Item::new("Markup");
    html_only.content_html = Some("<b>x</b>".to_owned());
    html_only.guid = Some("markup".to_owned());

    let mut text = Item::new("Text");
    text.content_text = Some("Just text".to_owned());
    text.guid = Some("text".to_owned());
    text.content_html = Some(String::new());
    text.summary = Some(String::new());

    let mut comparison = Item::new("Compare");
    comparison.description = "3 < 4".to_owned();
    comparison.link = Some("https://example.com/compare".to_owned());

    let mut feed = Feed::new();
    channel(&mut feed);
    feed.set_managing_editor("Ada Lovelace").unwrap();
    feed.add_item(html).unwrap();
    feed.add_item(html_only).unwrap();
    feed.add_item(text).unwrap();
    feed.add_item(comparison).unwrap();

    let json = feed.to_json().unwrap();
    assert!(json.contains("\"content_html\": \"<p>Body</p>\""));
    assert!(json.contains("\"content_text\": \"plain\""));
    assert!(json.contains("\"content_text\": \"Just text\""));
    assert!(json.contains("\"content_text\": \"3 < 4\""));
    assert!(json.contains("\"name\": \"ada@example.com\""));
    let rss = feed.to_rss().unwrap();
    assert!(rss.contains("<description>&lt;p&gt;Body&lt;/p&gt;</description>"));
    assert!(rss.contains("<description>&lt;b&gt;x&lt;/b&gt;</description>"));
    assert!(rss.contains("<description>Just text</description>"));
    let atom = feed.to_atom().unwrap();
    assert!(atom.contains("type=\"html\""));
    assert!(atom.contains("<name>Ada Lovelace</name>"));
    assert!(!atom.contains("<email>Ada Lovelace</email>"));
}

#[test]
fn json_accepts_a_title_without_a_channel_description() {
    let mut feed = Feed::new();
    feed.set_title("Only").unwrap();
    let mut item = Item::new(String::new());
    item.content_html = Some("<em>Hi</em>".to_owned());
    item.guid = Some("id-1".to_owned());
    item.image = Some("https://example.com/a.jpg".to_owned());
    feed.add_item(item).unwrap();
    let json = feed.to_json().unwrap();
    assert!(json.contains("\"items\": ["));
    assert!(!json.contains("\"description\""));
    assert!(feed.to_rss().is_err());
    assert!(feed.to_atom().is_err());
}

#[test]
fn escapes_control_characters_in_json() {
    let mut feed = Feed::new();
    feed.set_title("Line\n\r\t\"\\end\u{1}").unwrap();
    let json = feed.to_json().unwrap();
    assert!(json.contains("\\n"));
    assert!(json.contains("\\r"));
    assert!(json.contains("\\t"));
    assert!(json.contains("\\\""));
    assert!(json.contains("\\\\"));
    assert!(json.contains("\\u0001"));
    assert!(json.contains("\"items\": []"));
}

#[test]
fn rejects_bad_channel_fields() {
    let mut feed = Feed::new();
    assert_eq!(feed.set_title("  "), Err(Error::Required("title")));
    assert_eq!(
        feed.set_description(""),
        Err(Error::Required("description"))
    );
    assert!(matches!(
        feed.set_link("not a url"),
        Err(Error::InvalidUrl {
            context: "link",
            ..
        })
    ));
    assert!(matches!(
        feed.set_link("ftp://example.com"),
        Err(Error::InvalidUrl { .. })
    ));
    assert_eq!(feed.set_language(" "), Err(Error::Required("language")));
    assert_eq!(feed.set_copyright(""), Err(Error::Required("copyright")));
    assert_eq!(
        feed.set_managing_editor(" "),
        Err(Error::Required("managing editor"))
    );
    assert_eq!(feed.set_webmaster(""), Err(Error::Required("webmaster")));
    assert!(matches!(
        feed.set_feed_url("relative"),
        Err(Error::InvalidUrl {
            context: "feed URL",
            ..
        })
    ));
    assert!(matches!(
        feed.set_favicon("/favicon.ico"),
        Err(Error::InvalidUrl {
            context: "favicon",
            ..
        })
    ));
    assert_eq!(
        feed.set_user_comment(" "),
        Err(Error::Required("user comment"))
    );
    assert!(matches!(
        feed.set_next_url("next"),
        Err(Error::InvalidUrl {
            context: "next URL",
            ..
        })
    ));
    assert_eq!(feed.to_json(), Err(Error::Required("title")));
    assert_eq!(feed.to_rss(), Err(Error::Required("title")));
    assert_eq!(feed.to_atom(), Err(Error::Required("title")));
    feed.set_title("Blog").unwrap();
    assert_eq!(feed.to_rss(), Err(Error::Required("description")));
    feed.set_description("Posts").unwrap();
    assert_eq!(feed.to_rss(), Err(Error::Required("link")));
    feed.set_link("https://example.com").unwrap();
    assert_eq!(feed.to_atom(), Err(Error::Required("updated")));
}

#[test]
fn rejects_bad_items_images_and_hubs() {
    let mut feed = Feed::new();
    channel(&mut feed);
    assert_eq!(
        feed.add_item(Item::new("  ")),
        Err(Error::Required("item title or content"))
    );
    let mut relative = Item::new("Title");
    relative.link = Some("/hello".to_owned());
    assert!(matches!(
        feed.add_item(relative),
        Err(Error::InvalidUrl {
            context: "item link",
            ..
        })
    ));
    let mut guid = Item::new("Title");
    guid.guid = Some("  ".to_owned());
    assert_eq!(feed.add_item(guid), Err(Error::Required("item id")));
    let mut author = Item::new("Title");
    author.author = Some(" ".to_owned());
    assert_eq!(feed.add_item(author), Err(Error::Required("item author")));
    let mut comments = Item::new("Title");
    comments.comments = Some("comments".to_owned());
    assert!(matches!(
        feed.add_item(comments),
        Err(Error::InvalidUrl {
            context: "comments URL",
            ..
        })
    ));
    let mut language = Item::new("Title");
    language.language = Some(" ".to_owned());
    assert_eq!(
        feed.add_item(language),
        Err(Error::Required("item language"))
    );
    let mut external = Item::new("Title");
    external.external_url = Some("topic".to_owned());
    assert!(matches!(
        feed.add_item(external),
        Err(Error::InvalidUrl {
            context: "external URL",
            ..
        })
    ));
    let mut banner = Item::new("Title");
    banner.banner_image = Some("banner".to_owned());
    assert!(matches!(
        feed.add_item(banner),
        Err(Error::InvalidUrl {
            context: "banner image",
            ..
        })
    ));
    let mut image = Item::new("Title");
    image.image = Some("image".to_owned());
    assert!(matches!(
        feed.add_item(image),
        Err(Error::InvalidUrl {
            context: "item image",
            ..
        })
    ));
    let mut enclosure = Item::new("Title");
    enclosure.enclosure = Some(Enclosure {
        url: "file".to_owned(),
        mime_type: "audio/mpeg".to_owned(),
        length: 1,
        title: None,
        duration: None,
    });
    assert!(matches!(
        feed.add_item(enclosure),
        Err(Error::InvalidUrl {
            context: "enclosure URL",
            ..
        })
    ));
    let mut typed = Item::new("Title");
    typed.enclosures.push(Enclosure {
        url: "https://example.com/a.mp3".to_owned(),
        mime_type: " ".to_owned(),
        length: 1,
        title: None,
        duration: None,
    });
    assert_eq!(feed.add_item(typed), Err(Error::Required("enclosure type")));
    let mut source = Item::new("Title");
    source.source = Some(Source {
        url: "source".to_owned(),
        title: None,
    });
    assert!(matches!(
        feed.add_item(source),
        Err(Error::InvalidUrl {
            context: "source URL",
            ..
        })
    ));
    let mut extension = Item::new("Title");
    extension
        .extensions
        .push(("plain".to_owned(), "x".to_owned()));
    assert!(matches!(
        feed.add_item(extension),
        Err(Error::InvalidExtension(_))
    ));
    let mut category = Item::new("Title");
    category.categories.push(" ".to_owned());
    assert_eq!(feed.add_item(category), Err(Error::Required("category")));

    assert_eq!(
        feed.set_image(Image {
            url: "https://example.com/icon.png".to_owned(),
            title: " ".to_owned(),
            link: "https://example.com".to_owned(),
            width: None,
            height: Some(0),
        }),
        Err(Error::Required("image title"))
    );
    assert!(matches!(
        feed.set_image(Image {
            url: "icon".to_owned(),
            title: "Icon".to_owned(),
            link: "https://example.com".to_owned(),
            width: Some(0),
            height: None,
        }),
        Err(Error::InvalidUrl {
            context: "image URL",
            ..
        })
    ));
    assert!(matches!(
        feed.set_image(Image {
            url: "https://example.com/icon.png".to_owned(),
            title: "Icon".to_owned(),
            link: "link".to_owned(),
            width: None,
            height: None,
        }),
        Err(Error::InvalidUrl {
            context: "image link",
            ..
        })
    ));
    assert_eq!(
        feed.set_hubs(vec![Hub {
            hub_type: " ".to_owned(),
            url: "https://example.com/hub".to_owned(),
        }]),
        Err(Error::Required("hub type"))
    );
    assert!(matches!(
        feed.set_hubs(vec![Hub {
            hub_type: "websub".to_owned(),
            url: "hub".to_owned(),
        }]),
        Err(Error::InvalidUrl {
            context: "hub URL",
            ..
        })
    ));
    assert_eq!(
        feed.add_extension("_", "x"),
        Err(Error::InvalidExtension("_".to_owned()))
    );
    assert_eq!(
        feed.add_extension("_1", "x"),
        Err(Error::InvalidExtension("_1".to_owned()))
    );
    assert!(feed.add_extension("_A", "x").is_ok());
}

#[test]
fn json_rules_for_ids_content_and_next_url() {
    let mut feed = Feed::new();
    channel(&mut feed);
    let missing_id = Item::new("Hello");
    assert_eq!(
        {
            feed.add_item(missing_id).unwrap();
            feed.to_json().unwrap_err()
        },
        Error::Required("item id")
    );
    feed = Feed::new();
    channel(&mut feed);
    let mut missing_content = Item::new("Untitled body");
    missing_content.guid = Some("id".to_owned());
    feed.add_item(missing_content).unwrap();
    assert_eq!(feed.to_json().unwrap_err(), Error::Required("item content"));

    feed = Feed::new();
    channel(&mut feed);
    let mut first = Item::new("One");
    first.description = "First".to_owned();
    first.guid = Some("same".to_owned());
    let mut second = Item::new("Two");
    second.description = "Second".to_owned();
    second.link = Some("https://example.com/two".to_owned());
    second.guid = Some("same".to_owned());
    feed.add_item(first).unwrap();
    feed.add_item(second).unwrap();
    assert_eq!(
        feed.to_json().unwrap_err(),
        Error::DuplicateItemId("same".to_owned())
    );

    feed = Feed::new();
    feed.set_title("Blog").unwrap();
    feed.set_feed_url("https://example.com/feed.json").unwrap();
    feed.set_next_url("https://example.com/feed.json").unwrap();
    assert_eq!(feed.to_json().unwrap_err(), Error::NextUrlMatchesFeedUrl);
    feed.set_next_url("https://example.com/feed?page=2")
        .unwrap();
    assert!(feed.to_json().unwrap().contains("\"next_url\""));

    let mut untitled = Item::new(String::new());
    untitled.description = "Body".to_owned();
    untitled.guid = Some("body".to_owned());
    feed.set_description("Posts").unwrap();
    feed.set_link("https://example.com").unwrap();
    feed.set_updated(time());
    feed.add_item(untitled).unwrap();
    assert_eq!(feed.to_atom().unwrap_err(), Error::Required("item title"));
}

#[test]
fn error_messages_name_the_field() {
    let error = Error::InvalidUrl {
        context: "link",
        value: "nope".to_owned(),
    };
    assert!(error.to_string().contains("link"));
    assert!(error.to_string().contains("nope"));
    assert!(Error::Required("title").to_string().contains("title"));
    assert!(
        Error::DuplicateItemId("a".to_owned())
            .to_string()
            .contains('a')
    );
    assert!(
        Error::NextUrlMatchesFeedUrl
            .to_string()
            .contains("next_url")
    );
    assert!(
        Error::InvalidExtension("_".to_owned())
            .to_string()
            .contains('_')
    );
}

#[test]
fn image_can_set_one_dimension() {
    let mut feed = Feed::new();
    channel(&mut feed);
    feed.set_image(Image {
        url: "https://example.com/icon.png".to_owned(),
        title: "Icon".to_owned(),
        link: "https://example.com".to_owned(),
        width: Some(10),
        height: None,
    })
    .unwrap();
    assert!(feed.to_rss().unwrap().contains("<width>10</width>"));
    assert!(!feed.to_rss().unwrap().contains("<height>"));
    feed.set_expired(true);
    assert!(feed.to_json().unwrap().contains("\"expired\": true"));
    assert!(feed.to_json().unwrap().contains("\"icon\""));
}

#[test]
fn atom_uses_the_item_published_date() {
    let mut feed = Feed::new();
    channel(&mut feed);
    let mut item = Item::new("Dated");
    item.link = Some("https://example.com/dated".to_owned());
    item.published = Some(later());
    item.description = "3 > 4".to_owned();
    feed.add_item(item).unwrap();
    let atom = feed.to_atom().unwrap();
    assert!(atom.contains("<published>2026-03-02T08:00:00Z</published>"));
    assert!(atom.contains("<summary>3 &gt; 4</summary>"));
}

#[test]
fn email_with_empty_parentheses_uses_the_mailbox_as_the_name() {
    let mut feed = Feed::new();
    feed.set_title("Blog").unwrap();
    feed.set_managing_editor("ada@example.com ()").unwrap();
    let json = feed.to_json().unwrap();
    assert!(json.contains("\"name\": \"ada@example.com\""));
    assert!(json.contains("mailto:ada@example.com"));
}
