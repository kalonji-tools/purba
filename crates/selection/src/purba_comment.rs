//! The `# purba:` comments of a module: what each test carries from them, and
//! their faults.

use std::collections::{HashMap, HashSet};

use purba_config::Seconds;
use purba_parsing::{Facts, Module};
use ruff_python_ast::{Expr, Stmt, StmtFunctionDef};
use ruff_text_size::{Ranged, TextSize};

use crate::strict_check::{Seen, Tier, by_name};
use crate::tag::{self, Tags};

/// A suppression that reaches a test: its check, its reason, its line, and the
/// test above it, or `None` for a module's suppression.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Suppression {
    pub check: &'static str,
    pub reason: String,
    pub line: usize,
    pub test: Option<String>,
}

impl Suppression {
    /// Whether execution sees its check, alone or beside selection.
    #[must_use]
    pub fn seen_by_execution(&self) -> bool {
        by_name(self.check).is_some_and(|check| check.seen != Seen::Selection)
    }

    /// Whether selection and execution both see its check.
    pub(crate) fn seen_by_both(&self) -> bool {
        by_name(self.check).is_some_and(|check| check.seen == Seen::Both)
    }
}

/// The suppressions of a module, by site, and the faults of each.
#[derive(Default)]
pub struct Sites {
    /// The suppressions above each `def` of a test, by the offset where it starts.
    tests: HashMap<TextSize, Vec<Suppression>>,
    /// The faults of the suppressions above each `def` of a test, by the offset
    /// where it starts: the line, and the words.
    test_faults: HashMap<TextSize, Vec<(usize, String)>>,
    /// The tags above each `def` of a test, by the offset where it starts: the
    /// line, and the word.
    tags: HashMap<TextSize, Vec<(usize, String)>>,
    /// The reason of each known failure above each `def` of a test, by the
    /// offset where it starts: the line, and the reason.
    known_failures: HashMap<TextSize, Vec<(usize, String)>>,
    /// The time limits above each `def` of a test, by the offset where it starts: the
    /// line, and the limit as the comment writes it.
    limits: HashMap<TextSize, Vec<(usize, String)>>,
    /// The suppressions of the module.
    module: Vec<Suppression>,
    /// The faults of the module's suppressions, and of each `# purba:` comment
    /// at no site: the line, and the words.
    module_faults: Vec<(usize, String)>,
}

/// What the `# purba:` comments above one test carry.
pub struct Carried {
    /// The words of each fault of its comments, by line.
    pub faults: Vec<String>,
    /// The words of each fault of its tags against `[tool.purba.tags]`.
    pub tag_faults: Vec<String>,
    /// The suppressions that reach it.
    pub suppressions: Vec<Suppression>,
    /// The word of each tag, by line.
    pub tags: Vec<String>,
    /// The reason of its known failure.
    pub known_failure: Option<String>,
    /// Its time limit.
    pub limit: Option<Seconds>,
}

impl Sites {
    /// What the comments above the test whose `def`s start at `defs` carry,
    /// with its tags checked against `registered`.
    pub fn carried(&self, defs: &[TextSize], registered: &Tags) -> Carried {
        let tags = self.tags_of(defs);
        Carried {
            faults: self.faults_of(defs),
            tag_faults: tag::faults(&tags, registered),
            suppressions: self.of(defs),
            tags,
            known_failure: self.known_failure_of(defs),
            limit: once(&self.limits, defs, text)
                .first()
                .and_then(|(_, limit)| Seconds::read(limit)),
        }
    }

    /// The suppressions that reach the test whose `def`s start at `defs`: its
    /// own, then the module's of a check that it does not name. A site names
    /// each check once, as [`fault`] holds, so [`once`] keeps one of each.
    fn of(&self, defs: &[TextSize]) -> Vec<Suppression> {
        let own = once(&self.tests, defs, |suppression| suppression.check);
        let module = self
            .module
            .iter()
            .filter(|suppression| !own.iter().any(|named| named.check == suppression.check))
            .cloned()
            .collect::<Vec<_>>();
        own.into_iter().chain(module).collect()
    }

    /// The words of each fault of the `# purba:` comments of the test whose
    /// `def`s start at `defs`, by its line. A second known failure is one.
    fn faults_of(&self, defs: &[TextSize]) -> Vec<String> {
        let defs = unique(defs);
        let mut faults: Vec<(usize, String)> = defs
            .iter()
            .filter_map(|at| self.test_faults.get(at))
            .flatten()
            .cloned()
            .collect();
        if let Some((line, _)) = once(&self.known_failures, &defs, text).get(1) {
            faults.push((*line, "a known failure stands twice on the test".to_owned()));
        }
        if let Some((line, _)) = once(&self.limits, &defs, text).get(1) {
            faults.push((*line, "a time limit stands twice on the test".to_owned()));
        }
        faults.sort_by_key(|(line, _)| *line);
        faults.into_iter().map(|(_, words)| words).collect()
    }

    /// The word of each `# purba: tag[…]` above the test whose `def`s start at
    /// `defs`, by its line, as [`once`] counts it.
    fn tags_of(&self, defs: &[TextSize]) -> Vec<String> {
        once(&self.tags, defs, text)
            .into_iter()
            .map(|(_, word)| word)
            .collect()
    }

    /// The reason of the first known failure above the test whose `def`s start
    /// at `defs`, as [`once`] counts it. [`Sites::faults_of`] names a second
    /// one.
    fn known_failure_of(&self, defs: &[TextSize]) -> Option<String> {
        once(&self.known_failures, defs, text)
            .into_iter()
            .next()
            .map(|(_, reason)| reason)
    }

    /// Each suppression in the module, above a test or of the module, in source
    /// order.
    pub fn all(&self) -> Vec<Suppression> {
        let mut all: Vec<Suppression> = self
            .tests
            .values()
            .flatten()
            .chain(&self.module)
            .cloned()
            .collect();
        all.sort_by_key(|suppression| suppression.line);
        all
    }

    /// The faults of the module's suppressions and of each `# purba:` comment
    /// at no site, by line, joined by `; `, or `None` when there is none.
    pub fn module_fault(&self) -> Option<String> {
        let mut faults = self.module_faults.clone();
        faults.sort_by_key(|(line, _)| *line);
        (!faults.is_empty()).then(|| {
            faults
                .into_iter()
                .map(|(_, words)| words)
                .collect::<Vec<_>>()
                .join("; ")
        })
    }
}

/// The rule that a test says a thing twice: each comment of `sites` above the
/// test whose `def`s start at `defs`, by its line, where `said` is what a
/// comment says. A later `def` drops its first comment of each thing that an
/// earlier `def` says, as the same comment again. So a thing twice above one
/// `def` still stands twice, and each kind gives that its own verdict.
fn once<T: Clone>(
    sites: &HashMap<TextSize, Vec<T>>,
    defs: &[TextSize],
    said: impl Fn(&T) -> &str,
) -> Vec<T> {
    let mut found: Vec<T> = Vec::new();
    let mut earlier: Vec<&str> = Vec::new();
    // The offsets rise, and each site's comments sit above its own `def`, so
    // `found` is in the order of the lines.
    for site in unique(defs).iter().filter_map(|at| sites.get(at)) {
        found.extend(
            site.iter()
                .enumerate()
                .filter(|(at, comment)| {
                    !earlier.contains(&said(comment))
                        || site[..*at]
                            .iter()
                            .any(|before| said(before) == said(comment))
                })
                .map(|(_, comment)| comment.clone()),
        );
        earlier.extend(site.iter().map(&said));
    }
    found
}

/// The text of a comment kept with its line.
fn text((_, text): &(usize, String)) -> &str {
    text
}

/// `defs` with each offset once, in order.
fn unique(defs: &[TextSize]) -> Vec<TextSize> {
    let mut defs = defs.to_vec();
    defs.sort_unstable();
    defs.dedup();
    defs
}

/// What a `# purba:` comment reads as.
enum Read<'a> {
    /// A suppression: of the module or of a test, the name of its check, and
    /// its reason, which can be empty.
    Suppress {
        module: bool,
        check: &'a str,
        reason: &'a str,
    },
    /// A tag, as `# purba: tag[<word>]`, with its word.
    Tag(&'a str),
    /// A known failure, as `# purba: known_failure[<reason>]`, with its
    /// reason, trimmed, which can be empty.
    KnownFailure(&'a str),
    /// A time limit, as `# purba: timeout[300 s]`, with what the brackets hold, trimmed.
    Timeout(&'a str),
    /// A comment whose prefix is near `purba:`, with the words of its fault.
    Near(String),
    /// No suppression, no tag, no known failure and no time limit.
    Unread,
}

/// What `text`, a comment, reads as, or `None` when it is not purba's.
fn read(text: &str) -> Option<Read<'_>> {
    let rest = text
        .strip_prefix('#')?
        .trim_start()
        .strip_prefix("purba:")?;
    let rest = rest.trim_start();
    let (module, rest) = if let Some(rest) = rest.strip_prefix("suppress-module[") {
        (true, rest)
    } else if let Some(rest) = rest.strip_prefix("suppress[") {
        (false, rest)
    } else if let Some(rest) = rest.strip_prefix("tag[") {
        return Some(match rest.trim_end().strip_suffix(']') {
            Some(word) if !word.is_empty() && !word.contains([']', ' ', '\t']) => Read::Tag(word),
            _ => Read::Unread,
        });
    } else if let Some(rest) = rest.strip_prefix("known_failure[") {
        return Some(
            rest.trim_end()
                .strip_suffix(']')
                .map_or(Read::Unread, |reason| Read::KnownFailure(reason.trim())),
        );
    } else if let Some(rest) = rest.strip_prefix("timeout[") {
        return Some(
            rest.trim_end()
                .strip_suffix(']')
                .map_or(Read::Unread, |limit| Read::Timeout(limit.trim())),
        );
    } else {
        return Some(Read::Unread);
    };
    let Some((check, after)) = rest.split_once(']') else {
        return Some(Read::Unread);
    };
    if check.is_empty() || check.contains(char::is_whitespace) {
        return Some(Read::Unread);
    }
    if !after.is_empty() && !after.starts_with(char::is_whitespace) {
        return Some(Read::Unread);
    }
    Some(Read::Suppress {
        module,
        check,
        reason: after.trim(),
    })
}

/// A `def` of the module, at any depth: its name, the line of its first
/// decorator or of its `def`, and whether it is a test.
struct Def<'a> {
    name: &'a str,
    at: TextSize,
    top: usize,
    test: bool,
}

/// The site of a `# purba:` comment.
enum Site {
    Test(TextSize),
    Module,
}

/// Reads each `# purba:` comment of the module of `facts`. `tests` names each
/// `def` that is a test, by the offset where it starts.
pub fn sites(facts: &Facts<'_>, tests: &[TextSize]) -> Sites {
    let module = facts.module();
    let body = &module.syntax().body;
    let first = body
        .get(usize::from(body.first().is_some_and(is_docstring)))
        .map(|statement| module.position(start(statement)).line());
    let defs: Vec<Def<'_>> = facts
        .defs()
        .iter()
        .map(|function| Def {
            name: function.name.as_str(),
            at: function.range.start(),
            top: module.position(start_of_def(function)).line(),
            test: tests.contains(&function.range.start()),
        })
        .collect();
    let comments = comments(module);
    let own_lines: HashSet<usize> = comments
        .iter()
        .filter(|(_, own_line, _)| *own_line)
        .map(|(line, _, _)| *line)
        .collect();
    let attached = |line: usize| -> Option<&Def<'_>> {
        defs.iter().find(|def| {
            def.top > line && (line + 1..def.top).all(|between| own_lines.contains(&between))
        })
    };
    let mut sites = Sites::default();
    let mut found: Vec<(Site, Option<&str>, usize, &str, &str)> = Vec::new();
    for (line, own_line, text) in comments {
        let Some(read) = read(text).or_else(|| near(line, text).map(Read::Near)) else {
            continue;
        };
        let def = if own_line { attached(line) } else { None };
        let test = def.filter(|def| def.test).map(|def| def.at);
        let in_header = first.is_none_or(|first| line < first);
        match (read, test) {
            (Read::Tag(word), test) => sites.tag(line, word, test, def.map(|def| def.name)),
            (Read::KnownFailure(reason), test) => {
                sites.known_failure(line, reason, test, def.map(|def| def.name));
            }
            (Read::Timeout(limit), test) => {
                sites.limit(line, limit, test, def.map(|def| def.name));
            }
            (Read::Near(words), Some(test)) => push(&mut sites.test_faults, test, line, words),
            (Read::Near(words), None) => sites.module_faults.push((line, words)),
            (Read::Unread, Some(test)) => push(&mut sites.test_faults, test, line, unread(line)),
            (Read::Unread, None) => sites.module_faults.push((line, unread(line))),
            (
                Read::Suppress {
                    module: true,
                    check,
                    reason,
                },
                _,
            ) if in_header => {
                found.push((Site::Module, None, line, check, reason));
            }
            (Read::Suppress { module: true, .. }, Some(test)) => {
                push(&mut sites.test_faults, test, line, below(line));
            }
            (Read::Suppress { module: true, .. }, None) => {
                sites.module_faults.push((line, below(line)));
            }
            (
                Read::Suppress {
                    module: false,
                    check,
                    reason,
                },
                Some(test),
            ) => {
                found.push((
                    Site::Test(test),
                    def.map(|def| def.name),
                    line,
                    check,
                    reason,
                ));
            }
            (Read::Suppress { module: false, .. }, None) => {
                let words = def.map_or_else(
                    || format!("line {line} suppresses above no test"),
                    |def| {
                        format!(
                            "line {line} suppresses above {}, which is no test",
                            def.name
                        )
                    },
                );
                sites.module_faults.push((line, words));
            }
        }
    }
    for (site, name, line, check, reason) in found {
        sites.settle(site, name, line, check, reason);
    }
    sites
}

impl Sites {
    /// Keeps the tag `word` of the comment at `line` above the test whose `def`
    /// starts at `test`. Above no test, the comment is a fault of the module,
    /// whose words name the function `name` below it, if any.
    fn tag(&mut self, line: usize, word: &str, test: Option<TextSize>, name: Option<&str>) {
        if let Some(test) = test {
            self.tags
                .entry(test)
                .or_default()
                .push((line, word.to_owned()));
            return;
        }
        let words = name.map_or_else(
            || format!("line {line} tags above no test"),
            |name| format!("line {line} tags above {name}, which is no test"),
        );
        self.module_faults.push((line, words));
    }

    /// Keeps the known failure with `reason` of the comment at `line` above the
    /// test whose `def` starts at `test`. An empty reason gives a fault in its
    /// place. Above no test, the comment is a fault of the module, whose words
    /// name the function `name` below it, if any.
    fn known_failure(
        &mut self,
        line: usize,
        reason: &str,
        test: Option<TextSize>,
        name: Option<&str>,
    ) {
        let Some(test) = test else {
            let words = name.map_or_else(
                || format!("line {line} marks a known failure above no test"),
                |name| format!("line {line} marks a known failure above {name}, which is no test"),
            );
            self.module_faults.push((line, words));
            return;
        };
        if reason.is_empty() {
            let words = format!(
                "line {line} marks a known failure with no reason, and a known failure gives one"
            );
            push(&mut self.test_faults, test, line, words);
        } else {
            push(&mut self.known_failures, test, line, reason.to_owned());
        }
    }

    /// Keeps the time limit `limit` of the comment at `line` above the test whose `def`
    /// starts at `test`. A wrong value gives a fault in its place. Above no test, the
    /// comment is a fault of the module, whose words name the function `name` below it, if
    /// any.
    fn limit(&mut self, line: usize, limit: &str, test: Option<TextSize>, name: Option<&str>) {
        let Some(test) = test else {
            let words = name.map_or_else(
                || format!("line {line} sets a time limit above no test"),
                |name| format!("line {line} sets a time limit above {name}, which is no test"),
            );
            self.module_faults.push((line, words));
            return;
        };
        if Seconds::read(limit).is_some() {
            push(&mut self.limits, test, line, limit.to_owned());
        } else {
            let not = if limit.is_empty() {
                String::new()
            } else {
                format!(", not {limit}")
            };
            let words = format!(
                "timeout at line {line} must be {}{not}: write # purba: timeout[{}]",
                Seconds::MUST_BE,
                Seconds::meant(limit)
            );
            push(&mut self.test_faults, test, line, words);
        }
    }

    /// Keeps the suppression of `check` with `reason` at `line` of `site`, above
    /// the test `name`, or the module's when `name` is `None`, or its fault.
    fn settle(&mut self, site: Site, name: Option<&str>, line: usize, check: &str, reason: &str) {
        let named = match &site {
            Site::Test(test) => self.tests.get(test).map_or(&[][..], Vec::as_slice),
            Site::Module => self.module.as_slice(),
        };
        match (site, fault(line, check, reason, named)) {
            (Site::Test(test), Some(words)) => push(&mut self.test_faults, test, line, words),
            (Site::Module, Some(words)) => self.module_faults.push((line, words)),
            (site, None) => {
                let check = by_name(check)
                    .filter(|check| check.tier == Tier::Practice)
                    .map_or("", |check| check.name);
                let suppression = Suppression {
                    check,
                    reason: reason.to_owned(),
                    line,
                    test: name.map(str::to_owned),
                };
                match site {
                    Site::Test(test) => self.tests.entry(test).or_default().push(suppression),
                    Site::Module => self.module.push(suppression),
                }
            }
        }
    }
}

/// Each comment of `module`: its line, whether it sits on a line of its own,
/// and its text.
fn comments(module: &Module) -> Vec<(usize, bool, &str)> {
    let source = module.source();
    module
        .trivia()
        .iter()
        .filter(|range| source[**range].starts_with('#'))
        .map(|range| {
            let line_start = source[..range.start().to_usize()]
                .rfind('\n')
                .map_or(0, |at| at + 1);
            let own_line = source[line_start..range.start().to_usize()]
                .trim()
                .is_empty();
            (
                module.position(range.start()).line(),
                own_line,
                &source[*range],
            )
        })
        .collect()
}

/// The words of the fault of a suppression of `check` with `reason` at
/// `line`, at a site that already holds `named`, or `None` when it has none.
fn fault(line: usize, check: &str, reason: &str, named: &[Suppression]) -> Option<String> {
    let tier = by_name(check).map(|check| check.tier);
    if tier == Some(Tier::Outcome) {
        Some(format!(
            "line {line} suppresses {check}, and an outcome cannot stand without that check"
        ))
    } else if tier == Some(Tier::NoExpectation) {
        Some(format!(
            "line {line} suppresses {check}, and a suppression cannot help: \
             purba reads no expectation of such a test"
        ))
    } else if tier == Some(Tier::AnotherModule) {
        Some(format!(
            "line {line} suppresses {check}, and a suppression cannot help: \
             another selection puts its line on another module"
        ))
    } else if tier.is_none() {
        Some(format!(
            "line {line} suppresses {check}, which is no strict check"
        ))
    } else if reason.is_empty() {
        Some(format!(
            "line {line} suppresses {check} with no reason, and a suppression gives one"
        ))
    } else if named.iter().any(|suppression| suppression.check == check) {
        Some(format!(
            "line {line} suppresses {check} again, and a site names each check once"
        ))
    } else {
        None
    }
}

/// The words of the fault of the comment `text` at `line`. Its prefix is
/// [`purba_errors::near`] `purba:`, in upper or lower case. Its rest reads as a
/// tag, a known failure, a time limit or a suppression. Any other comment gives `None`.
fn near(line: usize, text: &str) -> Option<String> {
    let body = text.strip_prefix('#')?.trim_start();
    let end = body.find(char::is_whitespace).unwrap_or(body.len());
    let (prefix, rest) = body[..end].find(':').map_or_else(
        || (&body[..end], &body[end..]),
        |colon| (&body[..=colon], &body[colon + 1..]),
    );
    if purba_errors::near(&prefix.to_lowercase(), &["purba:"]).is_empty() {
        return None;
    }
    let fixed = format!("# purba: {}", rest.trim());
    matches!(
        read(&fixed)?,
        Read::Tag(_) | Read::KnownFailure(_) | Read::Timeout(_) | Read::Suppress { .. }
    )
    .then(|| format!("line {line} starts # {prefix}; did you mean {fixed}?"))
}

/// The words of a `# purba:` comment at `line` that reads as no tag, no known
/// failure, no time limit and no suppression.
fn unread(line: usize) -> String {
    format!(
        "line {line} is a purba comment that reads as no tag, no known failure, no time limit \
         and no suppression; a tag reads # purba: tag[<word>], a known failure \
         # purba: known_failure[<reason>], a time limit # purba: timeout[<number> s], and a \
         suppression # purba: suppress[<check>] <reason>"
    )
}

/// The words of a suppression of the module at `line`, below its first
/// statement.
fn below(line: usize) -> String {
    format!("line {line} suppresses the module below its first statement")
}

fn push(
    faults: &mut HashMap<TextSize, Vec<(usize, String)>>,
    test: TextSize,
    line: usize,
    words: String,
) {
    faults.entry(test).or_default().push((line, words));
}

/// Whether `statement` is a docstring.
fn is_docstring(statement: &Stmt) -> bool {
    matches!(statement, Stmt::Expr(expr) if matches!(*expr.value, Expr::StringLiteral(_)))
}

/// Where `statement` starts, at its first decorator if it has one.
fn start(statement: &Stmt) -> TextSize {
    match statement {
        Stmt::FunctionDef(function) => start_of_def(function),
        Stmt::ClassDef(class) => class
            .decorator_list
            .iter()
            .map(Ranged::start)
            .chain([class.range.start()])
            .min()
            .unwrap_or_default(),
        other => other.start(),
    }
}

/// Where `function` starts, at its first decorator if it has one.
fn start_of_def(function: &StmtFunctionDef) -> TextSize {
    function
        .decorator_list
        .iter()
        .map(Ranged::start)
        .chain([function.range.start()])
        .min()
        .unwrap_or_default()
}
