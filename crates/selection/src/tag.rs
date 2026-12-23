//! The table of the project's file that registers each tag with its meaning,
//! and the faults of the tags that a test carries.

use std::fmt;

use purba_config::{Dial, kind};

/// The tags that `[tool.purba.tags]` registers.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Tags(Vec<String>);

/// `[tool.purba.tags]`: each tag that a test may carry, with its meaning.
pub static TAGS: Dial<Tags> = Dial::new("tags", read, Tags::default);

/// The tags that the value of `tags` registers, or the words of each error of
/// the value.
fn read(value: &toml::Value) -> Result<Tags, Vec<String>> {
    let toml::Value::Table(table) = value else {
        return Err(vec![format!(
            "tags under [tool.purba] is {}; write a table, such as [tool.purba.tags]",
            kind(value)
        )]);
    };
    let mut errors = Vec::new();
    let mut tags = Vec::new();
    for (key, value) in table {
        if key.is_empty() || !key.chars().all(purba_query::is_tag) {
            errors.push(format!("{key} under [tool.purba.tags] is no tag"));
            continue;
        }
        match value {
            toml::Value::String(meaning) if !meaning.trim().is_empty() => tags.push(key.clone()),
            toml::Value::String(_) => errors.push(format!(
                "the tag \"{key}\" in [tool.purba.tags] has no meaning"
            )),
            _ => errors.push(format!(
                "{key} under [tool.purba.tags] is {}; write its meaning in a string, \
                 such as slow = \"takes over a second\"",
                kind(value)
            )),
        }
    }
    if errors.is_empty() {
        Ok(Tags(tags))
    } else {
        Err(errors)
    }
}

impl Tags {
    /// Each registered tag, by its name.
    pub(crate) fn registered(&self) -> &[String] {
        &self.0
    }

    /// Whether the table holds `tag`.
    ///
    /// # Errors
    ///
    /// The tag, and each registered tag near it.
    pub(crate) fn hold(&self, tag: &str) -> Result<(), Unheld> {
        if self.0.iter().any(|held| held == tag) {
            return Ok(());
        }
        let names: Vec<&str> = self.0.iter().map(String::as_str).collect();
        let quoted: Vec<String> = purba_errors::near(tag, &names)
            .into_iter()
            .map(|near| format!("\"{near}\""))
            .collect();
        Err(Unheld {
            tag: tag.to_owned(),
            near: purba_errors::either(&quoted),
        })
    }
}

/// A tag that `[tool.purba.tags]` does not hold, and each registered tag near
/// it, quoted and joined, if any.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unheld {
    tag: String,
    near: Option<String>,
}

impl fmt::Display for Unheld {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "[tool.purba.tags] holds no tag \"{}\"", self.tag)?;
        if let Some(near) = &self.near {
            write!(formatter, "; did you mean {near}?")?;
        }
        Ok(())
    }
}

/// The words of each fault of `tags` on one test: a tag that `registered` does
/// not hold, and a tag that the test carries twice, once each.
pub fn faults(tags: &[String], registered: &Tags) -> Vec<String> {
    let mut faults = Vec::new();
    for (at, tag) in tags.iter().enumerate() {
        match tags[..at].iter().filter(|before| *before == tag).count() {
            0 => faults.extend(registered.hold(tag).err().map(|unheld| unheld.to_string())),
            1 => faults.push(format!("the tag \"{tag}\" stands twice on the test")),
            _ => {}
        }
    }
    faults
}
