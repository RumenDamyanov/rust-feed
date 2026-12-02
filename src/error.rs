/// Errors returned while building or rendering a feed.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum Error {
    /// The value is not an absolute `http` or `https` URL.
    #[error("{context} is not an absolute http(s) URL: {value}")]
    InvalidUrl {
        /// Which field failed.
        context: &'static str,
        /// The rejected value.
        value: String,
    },

    /// A required text field was empty.
    #[error("{0} is required")]
    Required(&'static str),

    /// A JSON Feed extension key does not match `_` plus a letter.
    #[error("invalid JSON Feed extension key: {0}")]
    InvalidExtension(String),

    /// Two JSON Feed items resolved to the same id.
    #[error("item id must be unique: {0}")]
    DuplicateItemId(String),

    /// `next_url` and `feed_url` are the same address.
    #[error("next_url must not equal feed_url")]
    NextUrlMatchesFeedUrl,
}
