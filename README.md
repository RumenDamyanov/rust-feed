# rumenx-feed

[![CI](https://github.com/RumenDamyanov/rust-feed/actions/workflows/ci.yml/badge.svg)](https://github.com/RumenDamyanov/rust-feed/actions/workflows/ci.yml)
[![CodeQL](https://github.com/RumenDamyanov/rust-feed/actions/workflows/github-code-scanning/codeql/badge.svg)](https://github.com/RumenDamyanov/rust-feed/actions/workflows/github-code-scanning/codeql)
[![Dependabot](https://github.com/RumenDamyanov/rust-feed/actions/workflows/dependabot/dependabot-updates/badge.svg)](https://github.com/RumenDamyanov/rust-feed/actions/workflows/dependabot/dependabot-updates)
[![codecov](https://codecov.io/gh/RumenDamyanov/rust-feed/branch/master/graph/badge.svg)](https://codecov.io/gh/RumenDamyanov/rust-feed)
[![crates.io](https://img.shields.io/crates/v/rumenx-feed.svg)](https://crates.io/crates/rumenx-feed)
[![docs.rs](https://docs.rs/rumenx-feed/badge.svg)](https://docs.rs/rumenx-feed)

`rumenx-feed` builds syndication documents in Rust. It writes RSS 2.0, Atom 1.0, and JSON Feed 1.1. It checks every URL when you set the field. It does not open sockets and it does not depend on a web framework. Your application writes the HTTP response.

This is a beta. It needs use in real projects before a stable 0.1.0. The crate targets Rust 1.85. Guides live in the [project wiki](https://github.com/RumenDamyanov/rust-feed/wiki).

## Feed family

These packages generate feeds. Their call shapes differ, and this README says where.

- [php-feed](https://github.com/RumenDamyanov/php-feed) — PHP 8.3+, with Laravel and Symfony adapters
- [npm-feed](https://github.com/RumenDamyanov/npm-feed) — TypeScript for Node.js
- [go-feed](https://github.com/RumenDamyanov/go-feed) — Go module, with Gin, Echo, Fiber, and Chi adapters
- [rust-feed](https://github.com/RumenDamyanov/rust-feed) — this crate

## Rust crates

These crates build documents. Each one has its own API.

- [rust-sitemap](https://github.com/RumenDamyanov/rust-sitemap) — XML, text, HTML, and Google News sitemaps
- [rust-calendar](https://github.com/RumenDamyanov/rust-calendar) — iCalendar events
- [rust-vcard](https://github.com/RumenDamyanov/rust-vcard) — vCard 3.0 and 4.0
- [rust-seo](https://github.com/RumenDamyanov/rust-seo) — meta tags, JSON-LD, and a deterministic score
- [rust-geolocation](https://github.com/RumenDamyanov/rust-geolocation) — Cloudflare country headers and language choice
- [rust-chatbot](https://github.com/RumenDamyanov/rust-chatbot) — conversation state and a model trait

## Differences from the other feed packages

- `0.1.0-beta.1` is a prerelease. `cargo add rumenx-feed` will not select it. Pin the beta version below.
- There is no Laravel, Symfony, Axum, Gin, Echo, Fiber, or Chi adapter. The caller owns the response.
- URLs must be absolute `http` or `https`. A bad URL returns `Error` and does not change the feed. PHP and npm can be looser about the strings they store.
- Blank text is rejected. The updated time stays unset until you set it. Rendering does not call the clock. The Go package fills `lastBuildDate` with the current time when the feed is created.
- RSS and Atom require a title, a description, and a home-page link. Atom also requires `set_updated`. JSON Feed requires a title. A description and a home page are optional there.
- The Atom self link is the feed URL, and only when you set one. The Go package builds a self link by appending `/feed.xml` to the site link.
- RSS dates are RFC 1123 in UTC, such as `Sun, 01 Mar 2026 15:04:05 GMT`. The Go package uses its `time.RFC822` layout.
- `set_expired(false)` writes `false`. `set_ttl(0)` writes `0`. The Go package omits a zero TTL.
- RSS writes one enclosure. Further files in `enclosures` are JSON Feed attachments.
- JSON Feed extension values are strings. The Go package can attach other JSON values. iTunes and Dublin Core fields are not in this beta.
- `next_url` must differ from `feed_url`.

## Install

`cargo add` skips prereleases, so pin the beta:

```toml
[dependencies]
rumenx-feed = "0.1.0-beta.1"
```

## RSS

```rust
use chrono::Utc;
use rumenx_feed::{Feed, Item, RSS_MIME};

let mut feed = Feed::new();
feed.set_title("Blog")
    .unwrap()
    .set_description("Latest posts")
    .unwrap()
    .set_link("https://example.com")
    .unwrap()
    .set_updated(Utc::now());

let mut item = Item::new("Hello");
item.description = "A post".to_owned();
item.link = Some("https://example.com/hello".to_owned());
item.published = Some(Utc::now());
feed.add_item(item).unwrap();

let body = feed.to_rss().unwrap();
let _mime = RSS_MIME;
```

`to_atom` needs the same channel fields, including `set_updated`. `to_json` needs a title, plus an id and HTML or plain text on every item.

## Authors

An author string is `email (name)`, a bare email, or a name.

```rust
feed.set_managing_editor("ada@example.com (Ada Lovelace)").unwrap();
```

A bare email is also used as the Atom name, so the entry stays valid.

## JSON Feed

```rust
use rumenx_feed::{Feed, Item, JSON_FEED_MIME};

let mut item = Item::new("Hello");
item.guid = Some("https://example.com/hello".to_owned());
item.content_html = Some("<p>A post</p>".to_owned());

let mut feed = Feed::new();
feed.set_title("Blog").unwrap().add_item(item).unwrap();
let body = feed.to_json().unwrap();
let _mime = JSON_FEED_MIME;
```

Serve JSON Feed as `application/feed+json`. The document version is `https://jsonfeed.org/version/1.1`.

## Development

```bash
make quality
make coverage
```

`make quality` checks formatting, runs Clippy with warnings denied, and runs the tests. Coverage uses `cargo-tarpaulin`. `make audit` uses `cargo-audit`.

Publishing happens from a GitHub Release. The tag is `v0.1.0-beta.1` or `0.1.0-beta.1`, and the version after an optional `v` must match `Cargo.toml`. A bare tag push does not publish the crate. If the release was saved as a pre-release and the workflow did not start, open Actions, choose **Publish to crates.io**, run it from branch `master`, and enter that tag.

## License

MIT. See [LICENSE.md](LICENSE.md).
