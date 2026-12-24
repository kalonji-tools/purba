//! A query: the tree that its text holds, and the expansion of its aliases.

use std::fmt;
use std::io;

pub use purba_query::{Aliases, any_of};

/// A query that parses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Query {
    pub(crate) tree: purba_query::Query,
}

impl Query {
    /// The query with each alias of `aliases` expanded, and each `@` replaced
    /// by the query of its file, whose text `read` gives.
    ///
    /// # Errors
    ///
    /// A call names no alias, hands an alias the wrong count of arguments, or
    /// the expansion nests deeper than 255 levels. A file of `@` cannot be
    /// read, its text does not parse, or its text holds `@`.
    pub(crate) fn expand(
        &self,
        aliases: &Aliases,
        read: impl FnMut(&str) -> io::Result<String>,
    ) -> Result<Self, Unparsed> {
        let tree = aliases.expand(&self.tree, read).map_err(Unparsed)?;
        Ok(Self { tree })
    }
}

/// Why the text of a query is no query, or why its aliases do not expand, in
/// the words of query.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unparsed(purba_query::Refused);

impl fmt::Display for Unparsed {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

/// The query that `text` holds. Each call of an alias and each `@` stay until
/// [`reach`](crate::reach) expands them.
///
/// # Errors
///
/// Why the text is no query.
pub fn query(text: &str) -> Result<Query, Unparsed> {
    purba_query::parse(text)
        .map(|tree| Query { tree })
        .map_err(Unparsed)
}
