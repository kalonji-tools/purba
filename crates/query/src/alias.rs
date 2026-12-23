//! The aliases of the project's file, and their expansion into a tree with no
//! call.

use std::collections::BTreeMap;
use std::io;

use crate::{DEPTH, Query, Refused, Why, parse};

/// Where the project's file declares the aliases, as its words name it.
const TABLE: &str = "[tool.purba.queries]";

/// The words that a term of a query takes, so that no alias may.
const TERMS: [&str; 3] = ["name", "path", "tag"];

/// Each name nearest to a word among names, by edits, in the order of names.
pub type Nearest = for<'a> fn(&str, &[&'a str]) -> Vec<&'a str>;

/// The aliases that the project's file declares, each sound: each parses,
/// names itself through none, and nests at most 255 levels.
#[derive(Debug, Clone)]
pub struct Aliases {
    declared: BTreeMap<String, Alias>,
    nearest: Nearest,
}

#[derive(Debug, Clone)]
struct Alias {
    /// The key that declares it, such as `stable(x)`.
    form: String,
    parameter: Option<String>,
    body: Query,
}

impl Default for Aliases {
    /// No alias.
    fn default() -> Self {
        Self {
            declared: BTreeMap::new(),
            nearest: |_, _| Vec::new(),
        }
    }
}

/// Why an expansion stops.
enum Stop {
    /// The aliases, in the order the expansion entered them, that lead back to
    /// the first.
    Loop(Vec<String>),
    /// The expansion nests deeper than [`DEPTH`] levels.
    Deep,
    /// A call or a bare word that the aliases refuse, and the alias whose body
    /// holds it, if any.
    Refused(Refused, Option<String>),
}

impl Aliases {
    /// The aliases that `declared` declares, each as its key and the text of
    /// its query. `nearest` names the alias nearest to a word.
    ///
    /// # Errors
    ///
    /// The words of each alias that the project's file cannot hold, sorted by
    /// key.
    pub fn new<'t>(
        declared: impl IntoIterator<Item = (&'t str, &'t str)>,
        nearest: Nearest,
    ) -> Result<Self, Vec<String>> {
        let mut entries: Vec<(&str, &str)> = declared.into_iter().collect();
        entries.sort_unstable();
        let mut errors = Vec::new();
        let mut aliases = Self {
            declared: BTreeMap::new(),
            nearest,
        };
        for (key, text) in entries {
            let Some((name, parameter)) = declaration(key) else {
                errors.push(format!(
                    "{key} under {TABLE} is no name of an alias; \
                     a name holds letters, digits, _ and -, as fast or stable(x)"
                ));
                continue;
            };
            if TERMS.contains(&name) {
                errors.push(format!(
                    "{key} under {TABLE} is a term of a query; give the alias another name"
                ));
                continue;
            }
            if let Some(other) = aliases.declared.get(name) {
                errors.push(format!(
                    "{} and {key} under {TABLE} share a name; keep one",
                    other.form
                ));
                continue;
            }
            match parse(text) {
                Ok(body) => {
                    aliases.declared.insert(
                        name.to_owned(),
                        Alias {
                            form: key.to_owned(),
                            parameter: parameter.map(str::to_owned),
                            body,
                        },
                    );
                }
                Err(refusal) => errors.push(format!("{key} under {TABLE} is no query: {refusal}")),
            }
        }
        for (name, alias) in &aliases.declared {
            let argument = alias.parameter.as_ref().map(|it| Query::Id(it.clone()));
            let placeholder = argument.as_ref().map(|argument| (argument, 0));
            let Err(stop) = Walk::new(&aliases).enter(name, placeholder, 1) else {
                continue;
            };
            match stop {
                Stop::Loop(names) if names[0] == *name => {
                    let line = format!("{} under {TABLE} names itself", alias.form);
                    errors.push(match names.get(1..) {
                        Some(others) if !others.is_empty() => {
                            format!("{line} through {}", listed(others))
                        }
                        _ => line,
                    });
                }
                Stop::Deep => errors.push(format!(
                    "{} under {TABLE} nests deeper than {DEPTH} levels",
                    alias.form
                )),
                Stop::Refused(refusal, Some(owner)) if owner == *name => {
                    errors.push(format!("{} under {TABLE}: {refusal}", alias.form));
                }
                // The line of another alias names the fault.
                Stop::Loop(_) | Stop::Refused(..) => {}
            }
        }
        errors.sort();
        if errors.is_empty() {
            Ok(aliases)
        } else {
            Err(errors)
        }
    }

    /// The tree of `tree` with each alias expanded, and each `@` replaced by
    /// the tree that the text of its file holds, so that it holds no call and
    /// no `@`. `read` gives the text of the file at a path.
    ///
    /// # Errors
    ///
    /// A call names no alias, hands an alias the wrong count of arguments, or
    /// the expansion nests deeper than 255 levels. A file of `@` cannot be
    /// read, its text does not parse, or its text holds `@`.
    pub fn expand(
        &self,
        tree: &Query,
        mut read: impl FnMut(&str) -> io::Result<String>,
    ) -> Result<Query, Refused> {
        let mut walk = Walk::new(self);
        walk.read = Some(&mut read);
        walk.node(tree, 0, false, None).map_err(|stop| match stop {
            Stop::Refused(refusal, _) => refusal,
            // `new` refuses each loop, so a loop here runs through a file, and
            // could only nest without end.
            Stop::Loop(_) | Stop::Deep => Refused {
                column: 0,
                why: walk.outermost,
            },
        })
    }

    /// The key that declares each alias, sorted by name.
    #[must_use]
    pub fn forms(&self) -> Vec<&str> {
        self.declared
            .values()
            .map(|alias| alias.form.as_str())
            .collect()
    }

    /// The name and the key of each alias nearest to `word`, by the `nearest`
    /// that [`Aliases::new`] took, sorted by name.
    #[must_use]
    pub fn nearest(&self, word: &str) -> Vec<(&str, &str)> {
        let names: Vec<&str> = self.declared.keys().map(String::as_str).collect();
        (self.nearest)(word, &names)
            .into_iter()
            .filter_map(|name| self.declared.get_key_value(name))
            .map(|(name, alias)| (name.as_str(), alias.form.as_str()))
            .collect()
    }
}

/// `forms` joined as `a`, `a or b`, or `a, b or c`, or `None` when there is no
/// form: the words of `purba_errors::either`, which query does not use, so that
/// a test of the grammar builds no crate of errors.
fn either(forms: &[&str]) -> Option<String> {
    let (last, rest) = forms.split_last()?;
    if rest.is_empty() {
        return Some((*last).to_owned());
    }
    Some(format!("{} or {last}", rest.join(", ")))
}

/// The name and the parameter, if any, that `key` declares: `fast` or
/// `stable(x)`.
fn declaration(key: &str) -> Option<(&str, Option<&str>)> {
    let is_name = |text: &str| !text.is_empty() && text.chars().all(crate::is_tag);
    let (name, parameter) = match key.strip_suffix(')') {
        Some(call) => {
            let (name, parameter) = call.split_once('(')?;
            (name, Some(parameter))
        }
        None => (key, None),
    };
    (is_name(name) && parameter.is_none_or(is_name)).then_some((name, parameter))
}

/// The words that `items` hold, joined by `, ` and a last ` and `.
fn listed(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// The parameter of the alias whose body the walk is in, its argument, already
/// expanded, and the levels that the argument opened as it expanded.
type Bound<'t> = Option<(&'t str, &'t Query, usize)>;

/// One expansion, with the aliases and the files of `@` it is inside, the
/// depth error of the last alias or file it entered from outside every other,
/// the deepest level it reached, and what reads the file of an `@`. With no
/// reader, an `@` stays as it is.
struct Walk<'a> {
    aliases: &'a Aliases,
    inside: Vec<String>,
    outermost: Why,
    deepest: usize,
    read: Option<Read<'a>>,
}

/// What gives the text of the file at a path.
type Read<'a> = &'a mut dyn FnMut(&str) -> io::Result<String>;

impl<'a> Walk<'a> {
    const fn new(aliases: &'a Aliases) -> Self {
        Self {
            aliases,
            inside: Vec::new(),
            outermost: Why::Through(String::new()),
            deepest: 0,
            read: None,
        }
    }

    /// Notes that the expansion reached `level`.
    ///
    /// # Errors
    ///
    /// `level` is deeper than [`DEPTH`].
    fn reach(&mut self, level: usize) -> Result<(), Stop> {
        if level > DEPTH {
            return Err(Stop::Deep);
        }
        self.deepest = self.deepest.max(level);
        Ok(())
    }

    /// The refusal `why` at `column`, from the body of the alias the walk is
    /// in.
    fn refused(&self, column: usize, why: Why) -> Stop {
        Stop::Refused(Refused { column, why }, self.inside.last().cloned())
    }

    /// `tree`, expanded, at `level`. `in_operator` says whether it sits under
    /// `!`, `&` or `|`, where an `&` or a `|` needs a group. `bound` is the
    /// parameter of the alias whose body holds `tree`.
    fn node(
        &mut self,
        tree: &Query,
        level: usize,
        in_operator: bool,
        bound: Bound<'_>,
    ) -> Result<Query, Stop> {
        match tree {
            Query::Id(word) => {
                if let Some((parameter, argument, levels)) = bound
                    && parameter == word
                {
                    let group = in_operator && matches!(argument, Query::And(_) | Query::Or(_));
                    self.reach(level + levels + usize::from(group))?;
                    return Ok(argument.clone());
                }
                match self.aliases.declared.get(word) {
                    None => Ok(tree.clone()),
                    Some(alias) if alias.parameter.is_some() => {
                        Err(self.refused(0, Why::OneArgument(word.clone(), alias.form.clone())))
                    }
                    Some(_) => self.enter(word, None, level + 1),
                }
            }
            Query::Name(_) | Query::Path(_) | Query::Tag(_) => Ok(tree.clone()),
            Query::At(path) => self
                .file(path, level + 1)
                .map(|read| read.unwrap_or_else(|| tree.clone())),
            Query::Not(term) => {
                self.reach(level + 1)?;
                Ok(Query::Not(Box::new(self.node(
                    term,
                    level + 1,
                    true,
                    bound,
                )?)))
            }
            Query::And(terms) | Query::Or(terms) => {
                let level = level + usize::from(in_operator);
                self.reach(level)?;
                let terms = terms
                    .iter()
                    .map(|term| self.node(term, level, true, bound))
                    .collect::<Result<Vec<_>, _>>()?;
                Ok(if matches!(tree, Query::And(_)) {
                    Query::And(terms)
                } else {
                    Query::Or(terms)
                })
            }
            Query::Call {
                name,
                argument,
                column,
            } => match self.aliases.declared.get(name) {
                None => {
                    let forms: Vec<&str> = self
                        .aliases
                        .nearest(name)
                        .into_iter()
                        .map(|(_, form)| form)
                        .collect();
                    Err(self.refused(*column, Why::Call(name.clone(), either(&forms))))
                }
                Some(alias) if alias.parameter.is_none() => {
                    Err(self.refused(*column, Why::NoArgument(name.clone())))
                }
                Some(_) => {
                    // The argument expands once, from level 0, so that each
                    // place of the parameter adds the levels it opened.
                    let outer = std::mem::take(&mut self.deepest);
                    let argument = self.node(argument, 0, false, bound)?;
                    let levels = std::mem::replace(&mut self.deepest, outer);
                    self.enter(name, Some((&argument, levels)), level + 1)
                }
            },
        }
    }

    /// The body of the alias `name`, expanded at `level`, with `argument` in
    /// place of its parameter, and the levels that the argument opened.
    fn enter(
        &mut self,
        name: &str,
        argument: Option<(&Query, usize)>,
        level: usize,
    ) -> Result<Query, Stop> {
        if self.inside.is_empty() {
            self.outermost = Why::Through(name.to_owned());
        }
        self.reach(level)?;
        if let Some(at) = self.inside.iter().position(|inside| inside == name) {
            return Err(Stop::Loop(self.inside[at..].to_vec()));
        }
        let Some(alias) = self.aliases.declared.get(name) else {
            return Ok(Query::Id(name.to_owned()));
        };
        self.inside.push(name.to_owned());
        let bound = alias
            .parameter
            .as_deref()
            .zip(argument)
            .map(|(parameter, (argument, levels))| (parameter, argument, levels));
        let expanded = self.node(&alias.body, level, false, bound);
        self.inside.pop();
        expanded
    }

    /// The tree that the text of the file at `path` holds, expanded at
    /// `level`, or `None` with no reader. A refusal inside the text names the
    /// file.
    fn file(&mut self, path: &str, level: usize) -> Result<Option<Query>, Stop> {
        let Some(read) = self.read.as_mut() else {
            return Ok(None);
        };
        let text = read(path)
            .map_err(|error| self.refused(0, Why::Unread(path.to_owned(), error.to_string())))?;
        let in_file = |refusal: Refused| Why::InFile(path.to_owned(), Box::new(refusal));
        let tree = parse(&text).map_err(|refusal| self.refused(0, in_file(refusal)))?;
        // `@` stands in no other term, so the first `@` of a text that parses
        // is the first `@` term.
        if let Some(at) = text.chars().position(|c| c == '@') {
            let refusal = Refused {
                column: at + 1,
                why: Why::AtInFile,
            };
            return Err(self.refused(0, in_file(refusal)));
        }
        if self.inside.is_empty() {
            self.outermost = Why::ThroughFile(path.to_owned());
        }
        self.reach(level)?;
        // An alias's name holds no `@`, so this entry never meets one.
        self.inside.push(format!("@{path}"));
        let expanded = self.node(&tree, level, false, None);
        self.inside.pop();
        expanded.map(Some).map_err(|stop| match stop {
            Stop::Refused(refusal, owner) => Stop::Refused(
                Refused {
                    column: 0,
                    why: in_file(refusal),
                },
                owner,
            ),
            other => other,
        })
    }
}
