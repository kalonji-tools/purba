#!/usr/bin/env -S cargo -Zscript
---cargo
[package]
edition = "2024"

[dependencies]
harper-core = "3.2.0"
harper-pos-utils = "3.2.0"
pulldown-cmark = "0.13.4"

[lints.rust]
warnings = "deny"

[lints.clippy]
pedantic = { level = "deny", priority = -1 }
nursery = { level = "deny", priority = -1 }
# Neither `clippy::cargo` nor `[lints.cargo]` reads this manifest. The first
# reads the Cargo.toml above the script, and the second passed a crate this
# script never used.
---

//! The prose rules, the figure rules and the structure rules of the records,
//! read once through CommonMark.
//!
//!   the decisions:
//!     docs/decisions/a-record-is-rewritten-not-amended.md
//!     docs/decisions/purba-borrows-from-simplified-technical-english-rather-than-adopting-it.md
//!     docs/decisions/an-artifact-holds-the-minimum-that-conveys-its-point.md
//!     docs/decisions/a-part-of-speech-tagger-decides-the-tense-rule.md
//!     docs/decisions/a-figure-in-a-record-is-a-fence-github-renders.md
//!     docs/decisions/a-record-keeps-a-copy-of-the-evidence-it-cites.md
//!   the caller:  scripts/check-records.sh
//!
//!   check-prose.rs <participles> <file>...
//!
//! Each <file> is a record, or the comment of the template with each other line
//! left blank.
//!
//! Prints one line for each finding, tagged with the rule it breaks, and one
//! `item` line for each caption, then the tallies and the evidence density that
//! the caller reports. Exits 0 either
//! way, and 2 when a file cannot be read. The caller decides the refusal.

use std::collections::{BTreeSet, HashSet};
use std::ops::Range;
use std::path::Path;
use std::sync::Arc;

use harper_core::parsers::{Parser, PlainEnglish};
use harper_core::spell::{FstDictionary, MergedDictionary, MutableDictionary};
use harper_core::{DictWordMetadata, Document, Token, TokenKind, VerbData, VerbFormFlags};
use harper_pos_utils::UPOS;
use pulldown_cmark::{CodeBlockKind, Event, HeadingLevel, Options, Tag, TagEnd};

const SECTIONS: [&str; 4] = [
    "Context and Problem Statement",
    "Considered Options",
    "Decision Outcome",
    "Confirmation",
];

// Consequences is optional, and it sits where the format it follows puts it,
// after the outcome and before the confirmation.
const WITH_CONSEQUENCES: [&str; 5] = [
    "Context and Problem Statement",
    "Considered Options",
    "Decision Outcome",
    "Consequences",
    "Confirmation",
];

// Evidence is optional too, and it sits last.
const EVIDENCE: &str = "Evidence";

// The rule a long sentence breaks, and the most words it may hold.
const LONG: (&str, usize) = ("long", 25);
const STEP: (&str, usize) = ("step", 20);
const PARAGRAPH: usize = 6;

// A code span, a link or an image, which a reader reads as one thing.
const ATOM: char = '\u{1}';

// An `-ing` word the gerund rule admits, because it is a technical noun rather
// than a verb form.
#[rustfmt::skip]
const NOUNS: &[&str] = &[
    "setting", "settings", "heading", "headings", "listing", "listings", "mapping", "mappings",
    "warning", "warnings", "wording", "tooling", "tracking", "logging", "string", "strings",
    "thing", "things", "nothing", "something", "anything", "everything", "during", "according",
    "including", "being", "morning", "evening", "spring", "ceiling", "meaning", "rating",
    "ratings", "casing", "padding", "wrapping",
];

const BE: [&str; 8] = ["is", "are", "was", "were", "be", "been", "being", "am"];

#[rustfmt::skip]
const PREPOSITIONS: &[&str] = &[
    "by", "for", "of", "without", "before", "after", "while", "when", "on", "in", "about", "from",
    "than", "through", "against", "into", "onto", "over", "under", "beside", "as", "because",
];

#[rustfmt::skip]
const ADVERBS: &[&str] = &[
    "not", "never", "already", "also", "still", "now", "then", "always", "often", "again", "just",
    "therefore", "once", "since", "ever", "twice", "yet",
];

// A participle that does not end in `-ed`.
#[rustfmt::skip]
const IRREGULAR: &[&str] = &[
    "been", "begun", "bound", "bought", "broken", "brought", "built", "burnt", "caught", "chosen",
    "cost", "cut", "dealt", "done", "drawn", "driven", "eaten", "fallen", "felt", "fought",
    "found", "forgotten", "given", "gone", "grown", "heard", "held", "kept", "laid", "led", "left",
    "lent", "lost", "made", "meant", "met", "paid", "put", "run", "said", "seen", "sold", "sent",
    "set", "shown", "shut", "sung", "slept", "spoken", "spent", "stood", "taken", "taught", "told",
    "thought", "thrown", "understood", "won", "written", "forbidden", "hidden", "risen", "torn",
    "worn", "proven", "shaken", "stuck", "struck", "sworn", "read", "beaten", "frozen",
    "undone", "rewritten", "born", "withheld", "split", "rebound", "unset",
];

// A formal word the standard replaces with a plain one. The list holds only
// words with no second sense here: `required` and `per` are left out, because
// GitHub names a required check and a rate per hour.
#[rustfmt::skip]
const FORMAL: &[&str] = &[
    "utilize", "utilise", "utilization", "commence", "commences", "commenced", "terminate",
    "terminates", "terminated", "endeavour", "endeavor", "ascertain", "aforementioned",
    "notwithstanding", "whilst", "amongst", "heretofore", "thereof", "herein", "pursuant",
    "facilitate", "facilitates", "expedite",
];

const HAVE: [&str; 4] = ["has", "have", "had", "having"];
const ASK: [&str; 9] = [
    "what", "which", "who", "whom", "whose", "why", "where", "when", "how",
];

fn main() {
    let mut args = std::env::args().skip(1);
    let Some(participles) = args.next() else {
        eprintln!("usage: check-prose.rs <participles> <file>...");
        std::process::exit(2);
    };
    let Ok(list) = std::fs::read_to_string(&participles) else {
        eprintln!("{participles} cannot be read.");
        std::process::exit(2);
    };
    let dictionary = dictionary(&list);

    let mut tally = Tally::default();
    let mut density = Vec::new();
    for path in args {
        let Ok(text) = std::fs::read_to_string(&path) else {
            eprintln!("{path} cannot be read.");
            std::process::exit(2);
        };
        let record = Record::read(&path, &text, &dictionary);
        for finding in &record.findings {
            println!("{finding}");
        }
        for finding in record.parts().into_iter().chain(record.evidence()) {
            println!("{finding}");
        }
        let order = match record.sections.split_last() {
            Some((section, order)) if section == EVIDENCE => order,
            _ => &record.sections,
        };
        if order != SECTIONS && order != WITH_CONSEQUENCES {
            println!("sections\t{path}");
        }
        tally.add(&record.tally);
        density.push((path.clone(), record.bare, record.prose));
    }

    let formal: Vec<_> = tally.formal.iter().map(String::as_str).collect();
    println!(
        "tally\t{}\t{}\t{}\t{}\t{}\t{}",
        tally.sentences,
        tally.passives,
        tally.articles,
        tally.formals,
        tally.words,
        formal.join(" ")
    );
    for line in report_density(&density) {
        println!("density\t{line}");
    }
}

// Evidence density, one line for each record that holds a prose line, then one
// for all of them.
fn report_density(density: &[(String, u32, u32)]) -> Vec<String> {
    let percent = |bare: u32, prose: u32| 100.0 * f64::from(bare) / f64::from(prose);
    let mut lines: Vec<_> = density
        .iter()
        .filter(|(_, _, prose)| *prose > 0)
        .map(|(path, bare, prose)| {
            format!(
                "{:5.1}%  {bare:3} of {prose:3}  {path}",
                percent(*bare, *prose)
            )
        })
        .collect();
    let bare: u32 = density.iter().map(|(_, bare, _)| bare).sum();
    let prose: u32 = density.iter().map(|(_, _, prose)| prose).sum();
    // A corpus with no prose line is refused already, for having no Downside
    // list, and dividing by its zero would write an error into the report.
    lines.push(if prose == 0 {
        "all records  no prose line to read".to_string()
    } else {
        format!(
            "all records  {:.1}%  {bare} of {prose}",
            percent(bare, prose)
        )
    });
    lines
}

// Harper's dictionary, with each word of purba's list as a past participle.
fn dictionary(list: &str) -> MergedDictionary {
    let mut own = MutableDictionary::new();
    for word in list.lines().map(str::trim).filter(|word| !word.is_empty()) {
        let metadata = DictWordMetadata {
            verb: Some(VerbData {
                verb_forms: Some(VerbFormFlags::PAST_PARTICIPLE),
                ..VerbData::default()
            }),
            ..DictWordMetadata::default()
        };
        own.append_word_str(word, metadata);
    }
    let mut merged = MergedDictionary::new();
    merged.add_dictionary(FstDictionary::curated());
    merged.add_dictionary(Arc::new(own));
    merged
}

// Three borrowed rules a command cannot decide, counted for the report.
#[derive(Default)]
struct Tally {
    sentences: u32,
    passives: u32,
    articles: u32,
    formals: u32,
    words: u32,
    formal: BTreeSet<String>,
}

impl Tally {
    fn add(&mut self, other: &Self) {
        self.sentences += other.sentences;
        self.passives += other.passives;
        self.articles += other.articles;
        self.formals += other.formals;
        self.words += other.words;
        self.formal.extend(other.formal.iter().cloned());
    }

    // Counts what the report reads in one sentence, and says whether it is in
    // the passive voice.
    fn count(&mut self, words: &[String]) -> bool {
        let mut passive = false;
        for (i, word) in words.iter().enumerate() {
            let lower = word.to_lowercase();
            if ["a", "an", "the"].contains(&lower.as_str()) {
                self.articles += 1;
            }
            if FORMAL.contains(&lower.as_str()) {
                self.formals += 1;
                self.formal.insert(lower.clone());
            }
            if lower.contains(|c: char| c.is_ascii_alphabetic()) {
                self.words += 1;
            }
            if !passive && participle(&lower) {
                passive = BE.contains(&prior(words, i).as_str());
            }
        }
        passive
    }
}

// One character a rule reads, and the byte of the record it stands on.
#[derive(Clone, Copy)]
struct Char {
    c: char,
    at: usize,
}

// The prose of a paragraph or a list item, or the text of a table cell.
struct Block {
    chars: Vec<Char>,
    cell: bool,
    quoted: bool,
    limit: (&'static str, usize),
}

impl Block {
    const fn new(cell: bool, quoted: bool, limit: (&'static str, usize)) -> Self {
        Self {
            chars: Vec::new(),
            cell,
            quoted,
            limit,
        }
    }

    fn push(&mut self, text: &str, at: usize) {
        self.chars.extend(text.chars().map(|c| Char { c, at }));
    }

    // A sentence starts at the head of a block, or after a boundary. Bold opens
    // it when no word stands before the bold in that sentence.
    fn opens(&self) -> bool {
        let start = boundaries(&self.chars).last().copied().unwrap_or(0);
        !self.chars[start..]
            .iter()
            .any(|c| c.c == ATOM || c.c.is_ascii_alphanumeric())
    }
}

// The icons Mermaid draws in an `architecture` diagram with no pack registered.
//   https://mermaid.js.org/syntax/architecture.html
const BUILT_IN: [&str; 5] = ["cloud", "database", "disk", "internet", "server"];

// The prefixes Mermaid reads as FontAwesome in a label, as in `fa:fa-twitter`.
//   https://mermaid.js.org/syntax/flowchart.html
const FONT_AWESOME: [&str; 7] = ["fa", "fab", "fas", "far", "fal", "fad", "fak"];

// Whether a line of a `mermaid` fence draws an icon other than a built-in one.
fn icon(line: &str) -> bool {
    let words = line.trim_start();
    // `service db(logos:aws-rds)[DB]` or `group api(cloud)[API]`. The icon stands
    // right after the name, so a bracket in the label is not one.
    let architecture = words
        .strip_prefix("service ")
        .or_else(|| words.strip_prefix("group "))
        .map(|named| {
            named
                .trim_start()
                .trim_start_matches(|c: char| c.is_alphanumeric() || c == '_' || c == '-')
        })
        .and_then(|rest| rest.strip_prefix('('))
        .and_then(|rest| rest.split_once(')'))
        .is_some_and(|(name, _)| !BUILT_IN.contains(&name.trim()));
    // `A@{ icon: "fa:user" }` in a flowchart, or `::icon(fa fa-book)` in a mindmap.
    let shape = line
        .split_once("@{")
        .is_some_and(|(_, metadata)| metadata.contains("icon:"))
        || line.contains("::icon(");
    let label = line.match_indices(":fa-").any(|(at, _)| {
        let prefix = line[..at]
            .rsplit(|c: char| !c.is_ascii_alphanumeric())
            .next()
            .unwrap_or_default();
        FONT_AWESOME.contains(&prefix)
    });
    architecture || shape || label
}

const LABEL: &str = "**Downside:**";

// A count opens a preamble. The corpus writes it as a word or as a digit.
const COUNTS: [&str; 10] = [
    "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
];

// A phrase that admits an unwired gate.
const ADMITS: [&str; 4] = [
    "not wired",
    "not written yet",
    "does not exist yet",
    "by hand",
];

fn counts(text: &str) -> bool {
    let word: String = text
        .trim_start_matches(' ')
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
        .collect::<String>()
        .to_ascii_lowercase();
    (!word.is_empty() && word.bytes().all(|b| b.is_ascii_digit()))
        || COUNTS.contains(&word.as_str())
}

// Counts each `- ` that only punctuation and spaces separate from a `**`. Two on
// one line render three costs where four are written, so each one counts.
fn lead_ins(line: &str) -> usize {
    let (mut count, mut from) = (0, 0);
    while let Some(dash) = line[from..].find("- ").map(|at| from + at) {
        let start = dash + 2;
        let end = line[start..]
            .find(|c: char| c.is_ascii_alphanumeric() || c == '`')
            .map_or(line.len(), |at| start + at);
        if let Some(bold) = line[start..end].rfind("**") {
            count += 1;
            from = start + bold + 2;
        } else {
            from = dash + 1;
        }
    }
    count
}

// A table cell that answers `no` states an unwired gate without a sentence.
fn answers_no(line: &str) -> bool {
    let cells: Vec<&str> = line.split('|').collect();
    cells.len() > 2
        && cells[1..cells.len() - 1]
            .iter()
            .any(|cell| cell.trim_matches(' ') == "no")
}

// The item that a caption links, when the caption opens with
// `**[<item>](../evidence/<record>/<item>/).**`.
fn item<'a>(caption: &'a str, record: &str) -> Option<&'a str> {
    let (item, rest) = caption.strip_prefix("**[")?.split_once(']')?;
    let folder = format!("(../evidence/{record}/{item}/).**");
    (!item.is_empty() && !item.contains('/') && !item.starts_with('.') && rest.starts_with(&folder))
        .then_some(item)
}

// `mark` followed by a digit.
fn numbered(line: &str, mark: &str) -> bool {
    line.match_indices(mark)
        .any(|(at, _)| line[at + mark.len()..].starts_with(|c: char| c.is_ascii_digit()))
}

// Whether a line closes at a boundary, which bold or a quotation mark may follow.
fn ends(line: &str) -> bool {
    line.trim_end_matches(|c: char| c.is_ascii_whitespace())
        .trim_end_matches(['*', '"', ')', ']'])
        .ends_with(['.', '!', '?'])
}

// What one record holds for the rules.
struct Record<'a> {
    path: &'a str,
    text: &'a str,
    lines: Vec<&'a str>,
    starts: Vec<usize>,
    dictionary: &'a MergedDictionary,
    findings: Vec<String>,
    seen: HashSet<(&'static str, usize)>,
    tally: Tally,
    prose: u32,
    bare: u32,
    sections: Vec<String>,
    code: Vec<Range<usize>>,
    // The line of each link or image to a copy of the record's evidence.
    copies: Vec<usize>,
}

impl<'a> Record<'a> {
    fn read(path: &'a str, text: &'a str, dictionary: &'a MergedDictionary) -> Self {
        let starts = std::iter::once(0)
            .chain(text.match_indices('\n').map(|(at, _)| at + 1))
            .collect();
        let mut record = Self {
            path,
            text,
            lines: text.lines().collect(),
            starts,
            dictionary,
            findings: Vec::new(),
            seen: HashSet::new(),
            tally: Tally::default(),
            prose: 0,
            bare: 0,
            sections: Vec::new(),
            code: Vec::new(),
            copies: Vec::new(),
        };
        record.walk();
        record.outside_code();
        record
    }

    // The four Downside rules of
    // `docs/decisions/an-artifact-holds-the-minimum-that-conveys-its-point.md`, and a
    // Confirmation that admits an unwired gate and names no issue.
    fn parts(&self) -> Vec<String> {
        let path = self.path;
        let lines = self.lines_outside_code();
        // Anchored: a label named inside a table is not the label.
        let mut found = lines
            .iter()
            .position(|(_, line)| line.starts_with(LABEL))
            .map_or_else(
                || vec![format!("listless\t{path}: no Downside label")],
                |at| self.downside(&lines[at..]),
            );
        if let Some(at) = lines
            .iter()
            .position(|(_, line)| line.starts_with("## Confirmation"))
        {
            let end = lines[at + 1..]
                .iter()
                .position(|(_, line)| line.starts_with("## "))
                .map_or(lines.len(), |next| at + 1 + next);
            let confirmation = &lines[at..end];
            let admits = confirmation.iter().any(|(_, line)| {
                ADMITS.iter().any(|phrase| line.contains(phrase)) || answers_no(line)
            });
            let names = confirmation
                .iter()
                .any(|(_, line)| numbered(line, "purba/issues/"));
            if admits && !names {
                found.push(format!("unwired\t{path}"));
            }
        }
        found
    }

    // The Evidence section that
    // `docs/decisions/a-record-keeps-a-copy-of-the-evidence-it-cites.md` decides. Each
    // list line in it is a caption, and the caller matches the item of each one
    // to the copies that git tracks.
    fn evidence(&self) -> Vec<String> {
        let path = self.path;
        let lines = self.lines_outside_code();
        let Some(at) = lines
            .iter()
            .position(|(_, line)| line.trim_end() == "## Evidence")
        else {
            return self
                .copies
                .iter()
                .take(1)
                .map(|line| format!("evidence\t{path}:{line}"))
                .collect();
        };
        let record = Path::new(path)
            .file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap_or_default();
        let mut found = Vec::new();
        for (number, line) in lines[at + 1..]
            .iter()
            .take_while(|(_, line)| !line.starts_with("## "))
        {
            if let Some(caption) = line.strip_prefix("- ") {
                found.push(item(caption, record).map_or_else(
                    || format!("caption\t{path}:{number}"),
                    |item| format!("item\t{path}\t{number}\t{item}"),
                ));
            }
        }
        if !found.iter().any(|finding| finding.starts_with("item\t")) {
            found.push(format!("caption\t{path}:{}", lines[at].0));
        }
        found
    }

    // `lines` opens on the label. The costs run to the next section heading,
    // because the Downside is the last thing in the outcome.
    fn downside(&self, lines: &[(usize, &str)]) -> Vec<String> {
        let path = self.path;
        let (at, label) = lines[0];
        let mut found = Vec::new();
        let rest = &label[LABEL.len()..];
        if rest.contains(|c| c != ' ') {
            found.push(format!("preamble\t{path}:{at}"));
            if counts(rest) {
                found.push(format!("counted\t{path}:{at}"));
            }
        }
        let (mut items, mut leads) = (0, 0);
        for (_, line) in lines[1..]
            .iter()
            .take_while(|(_, line)| !line.starts_with("## "))
        {
            if line.trim_start().starts_with("- ") {
                items += 1;
            }
            leads += lead_ins(line);
        }
        if items == 0 {
            found.push(format!("listless\t{path}:{at}"));
        } else if leads != items {
            found.push(format!(
                "leadins\t{path}:{at}: {leads} lead-ins over {items} costs"
            ));
        }
        found
    }

    // A line inside a code block quotes an artifact, so the rules that read a
    // record line by line skip it. Each line comes with its number.
    fn lines_outside_code(&self) -> Vec<(usize, &'a str)> {
        self.lines
            .iter()
            .enumerate()
            .filter(|(i, line)| {
                let start = self.starts[*i];
                let end = start + line.len();
                !self
                    .code
                    .iter()
                    .any(|code| code.start < end && start < code.end)
            })
            .map(|(i, line)| (i + 1, *line))
            .collect()
    }

    fn line(&self, at: usize) -> usize {
        self.starts.partition_point(|start| *start <= at)
    }

    // A rule reports a line once, however many times it breaks there.
    fn find(&mut self, rule: &'static str, line: usize, detail: &str) {
        if self.seen.insert((rule, line)) {
            self.findings
                .push(format!("{rule}\t{}:{line}{detail}", self.path));
        }
    }

    fn icons(&mut self, text: &str, at: usize) {
        let mut offset = 0;
        for line in text.split_inclusive('\n') {
            if icon(line) {
                self.find("icon", self.line(at + offset), "");
            }
            offset += line.len();
        }
    }

    // The options Harper reads Markdown with, so `[[a title]]` is still a link.
    fn walk(&mut self) {
        let options = Options::all().difference(Options::ENABLE_SMART_PUNCTUATION);
        let mut walk = Walk::default();
        for (event, range) in pulldown_cmark::Parser::new_ext(self.text, options).into_offset_iter()
        {
            if let (Some(section), Event::Text(text)) = (walk.section.as_mut(), &event) {
                section.push_str(text);
            }
            match event {
                Event::Start(tag) => self.open(&mut walk, &tag, &range),
                Event::End(tag) => self.close(&mut walk, tag),
                Event::Text(text) if walk.hidden == 0 => {
                    // The em-dash rule reads a link title, because the writer
                    // chose it.
                    if walk.quoted == 0 && text.contains('—') {
                        self.find("emdash", self.line(range.start), "");
                    }
                    if walk.linked == 0 {
                        walk.block().push(&text, range.start);
                    }
                }
                Event::Text(text) if walk.mermaid => self.icons(&text, range.start),
                // GitHub renders `$` math wherever it stands, so a heading and a
                // link title are read too.
                Event::InlineMath(_) | Event::DisplayMath(_) => {
                    self.find("math", self.line(range.start), "");
                    if walk.hidden == 0 && walk.linked == 0 {
                        walk.block().push(&ATOM.to_string(), range.start);
                    }
                }
                Event::Code(_) | Event::FootnoteReference(_)
                    if walk.hidden == 0 && walk.linked == 0 =>
                {
                    walk.block().push(&ATOM.to_string(), range.start);
                }
                Event::SoftBreak | Event::HardBreak if walk.hidden == 0 => {
                    self.wrap(range.start);
                    walk.block().push("\n", range.start);
                }
                _ => {}
            }
        }
        let block = walk.current.take();
        self.flush(block);
    }

    fn open(&mut self, walk: &mut Walk, tag: &Tag, range: &Range<usize>) {
        match tag {
            // A reach is a list of locations, so it is hidden like a heading.
            // Only the paragraph that opens the Decision Outcome is one.
            Tag::Paragraph
                if self.text[range.start..].starts_with("**Reach:**")
                    && self.text[..range.start]
                        .trim_end()
                        .lines()
                        .last()
                        .is_some_and(|line| line == "## Decision Outcome") =>
            {
                self.flush(walk.current.take());
                walk.hidden += 1;
                walk.reach = true;
            }
            Tag::Paragraph => {
                self.flush(walk.current.take());
                if walk.quoted == 0 && walk.nested == 0 {
                    self.count(range);
                }
                walk.current = Some(Block::new(false, walk.quoted > 0, walk.limit()));
            }
            Tag::TableCell => {
                self.flush(walk.current.take());
                walk.current = Some(Block::new(true, walk.quoted > 0, LONG));
            }
            Tag::BlockQuote(_) => {
                self.flush(walk.current.take());
                walk.quoted += 1;
            }
            Tag::Item
            | Tag::FootnoteDefinition(_)
            | Tag::DefinitionListTitle
            | Tag::DefinitionListDefinition => {
                self.flush(walk.current.take());
                walk.nested += 1;
            }
            Tag::Heading { .. } | Tag::CodeBlock(_) | Tag::MetadataBlock(_) => {
                self.flush(walk.current.take());
                walk.hidden += 1;
                if matches!(
                    tag,
                    Tag::Heading {
                        level: HeadingLevel::H2,
                        ..
                    }
                ) && walk.quoted == 0
                    && walk.nested == 0
                {
                    walk.section = Some(String::new());
                }
                if matches!(tag, Tag::CodeBlock(_)) {
                    self.code.push(range.clone());
                }
                walk.mermaid = matches!(tag, Tag::CodeBlock(CodeBlockKind::Fenced(info))
                    if info.split_whitespace().next() == Some("mermaid"));
            }
            Tag::List(start) => {
                self.flush(walk.current.take());
                walk.lists.push(start.is_some());
            }
            Tag::Table(_) | Tag::DefinitionList | Tag::HtmlBlock => {
                self.flush(walk.current.take());
            }
            Tag::Strong if walk.hidden == 0 && walk.quoted == 0 => {
                if !walk.block().opens() {
                    self.find("bold", self.line(range.start), "");
                }
            }
            Tag::Link { dest_url, .. } | Tag::Image { dest_url, .. } => {
                if dest_url.starts_with("../evidence/") {
                    self.copies.push(self.line(range.start));
                }
                if walk.linked == 0 {
                    walk.link = range.start;
                }
                walk.linked += 1;
            }
            _ => {}
        }
    }

    fn close(&mut self, walk: &mut Walk, tag: TagEnd) {
        match tag {
            TagEnd::Paragraph if walk.reach => {
                walk.hidden -= 1;
                walk.reach = false;
            }
            TagEnd::Paragraph | TagEnd::TableCell | TagEnd::Table => {
                self.flush(walk.current.take());
            }
            TagEnd::List(_) => {
                self.flush(walk.current.take());
                walk.lists.pop();
            }
            TagEnd::BlockQuote(_) => {
                self.flush(walk.current.take());
                walk.quoted -= 1;
            }
            TagEnd::Item
            | TagEnd::FootnoteDefinition
            | TagEnd::DefinitionListTitle
            | TagEnd::DefinitionListDefinition => {
                self.flush(walk.current.take());
                walk.nested -= 1;
            }
            TagEnd::Heading(_) | TagEnd::CodeBlock | TagEnd::MetadataBlock(_) => {
                walk.hidden -= 1;
                walk.mermaid = false;
                if let Some(section) = walk.section.take() {
                    self.sections.push(section);
                }
            }
            TagEnd::Link | TagEnd::Image => {
                walk.linked -= 1;
                if walk.linked == 0 && walk.hidden == 0 {
                    let at = walk.link;
                    walk.block().push(&ATOM.to_string(), at);
                }
            }
            _ => {}
        }
    }

    fn outside_code(&mut self) {
        for (number, line) in self.lines_outside_code() {
            for (rule, mark, digit) in [
                ("comment", "<!--", false),
                ("issue", "#", true),
                ("adr", "ADR-", true),
            ] {
                if (digit && numbered(line, mark)) || (!digit && line.contains(mark)) {
                    self.find(rule, number, &format!(":{line}"));
                }
            }
        }
    }

    // A sentence stays on one line, as
    // `docs/decisions/a-record-is-rewritten-not-amended.md` says, so a line that
    // ends mid-sentence and goes on is wrapped. A quote is read here,
    // because the writer chose where its lines break.
    fn wrap(&mut self, at: usize) {
        let line = self.line(at);
        let text = self.lines.get(line - 1).copied().unwrap_or_default();
        if !ends(text) {
            self.find("wrap", line, "");
        }
    }

    // Evidence density reads a paragraph outside a list item and a quote, line
    // by line. A line is bare when it holds no digit, no code span and no link.
    fn count(&mut self, range: &Range<usize>) {
        let first = self.line(range.start);
        let last = self.line(range.end.saturating_sub(1).max(range.start));
        for line in first..=last {
            let text = self.lines.get(line - 1).copied().unwrap_or_default();
            self.prose += 1;
            if !text.contains(|c: char| c.is_ascii_digit() || c == '`') && !text.contains("](") {
                self.bare += 1;
            }
        }
    }

    fn flush(&mut self, block: Option<Block>) {
        let Some(block) = block.filter(|block| !block.cell && !block.quoted) else {
            return;
        };
        let mut opened = Vec::new();
        for sentence in sentences(&block.chars) {
            let Some(first) = sentence.iter().find(|c| !c.c.is_ascii_whitespace()) else {
                continue;
            };
            let line = self.line(first.at);
            opened.push(line);
            let text: String = sentence.iter().map(|c| c.c).collect();

            let length = length(&text);
            let (rule, limit) = block.limit;
            if length > limit {
                self.find(rule, line, &format!(": {length} words"));
            }
            let (words, starts): (Vec<String>, Vec<usize>) = words(sentence).into_iter().unzip();
            // The line the gerund stands on, which a wrapped sentence moves.
            if let Some(i) = gerund(&words) {
                let at = self.line(sentence[starts[i]].at);
                self.find("ing", at, &format!(": {}", words[i]));
            }
            self.tally.sentences += 1;
            if self.tally.count(&words) {
                self.tally.passives += 1;
            }
            if let Some((line, pair)) = self.tense(sentence) {
                self.findings
                    .push(format!("tense\t{}:{line}: {pair}", self.path));
            }
        }
        if opened.len() > PARAGRAPH {
            let line = opened[PARAGRAPH];
            let count = opened.iter().filter(|opens| **opens <= line).count();
            self.find("para", line, &format!(": {count} sentences"));
        }
    }

    // Harper tags the sentence, and each code span and link is one token that
    // ends the walk back to `have`.
    fn tense(&self, sentence: &[Char]) -> Option<(usize, String)> {
        let mut text = String::new();
        let mut lines = Vec::new();
        let mut atoms = Vec::new();
        for c in sentence {
            let line = self.line(c.at);
            if c.c == ATOM {
                let start = lines.len();
                text.push_str("codespan");
                lines.resize(start + "codespan".len(), line);
                atoms.push(start..lines.len());
            } else {
                text.push(c.c);
                lines.push(line);
            }
        }
        let document = Document::new(&text, &Atoms(atoms), self.dictionary);
        let source: Vec<char> = text.chars().collect();
        let word = |token: &Token| -> String {
            token
                .span
                .get_content(&source)
                .iter()
                .collect::<String>()
                .to_lowercase()
        };
        let tokens = document.get_tokens();
        perfect(tokens, &word).map(|(have, pair)| (lines[tokens[have].span.start], pair))
    }
}

// Where the walk over the events of a record stands.
#[derive(Default)]
struct Walk {
    current: Option<Block>,
    quoted: usize,
    nested: usize,
    // Each open list, innermost last, and whether it is numbered.
    lists: Vec<bool>,
    hidden: usize,
    linked: usize,
    link: usize,
    reach: bool,
    mermaid: bool,
    section: Option<String>,
}

impl Walk {
    // A tight list item holds its text with no paragraph around it.
    fn block(&mut self) -> &mut Block {
        let (quoted, limit) = (self.quoted > 0, self.limit());
        self.current
            .get_or_insert_with(|| Block::new(false, quoted, limit))
    }

    // The innermost list sets the limit, so a bulleted list inside a step keeps
    // the limit of descriptive text.
    fn limit(&self) -> (&'static str, usize) {
        if self.lists.last() == Some(&true) {
            STEP
        } else {
            LONG
        }
    }
}

// A boundary is `.`, `!` or `?`, then whitespace, as a closing quote, bracket
// or bold may follow the mark. A version number and a bare filename keep their
// full stop, because neither puts a space after it.
//
// A lowercase word is not a continuation, because a record opens a sentence
// with a lowercase name such as `purba` or `mise`.
fn boundaries(chars: &[Char]) -> Vec<usize> {
    let mut found = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let mut j = i + 1;
        if matches!(chars[i].c, '.' | '!' | '?') {
            while j < chars.len() && matches!(chars[j].c, '*' | '"' | ')' | ']') {
                j += 1;
            }
            if j < chars.len() && chars[j].c.is_ascii_whitespace() {
                while j < chars.len() && chars[j].c.is_ascii_whitespace() {
                    j += 1;
                }
                found.push(j);
            } else {
                j = i + 1;
            }
        }
        i = j;
    }
    found
}

fn sentences(chars: &[Char]) -> Vec<&[Char]> {
    let mut found = Vec::new();
    let mut start = 0;
    for end in boundaries(chars) {
        found.push(&chars[start..end]);
        start = end;
    }
    if chars[start..].iter().any(|c| !c.c.is_ascii_whitespace()) {
        found.push(&chars[start..]);
    }
    found
}

// The words the length rule counts. A code span and a link count as one word,
// and a mark with no letter and no digit counts as none.
fn length(sentence: &str) -> usize {
    sentence
        .replace(ATOM, " codespan ")
        .split_ascii_whitespace()
        .filter(|word| word.contains(|c: char| c.is_ascii_alphanumeric()))
        .count()
}

// The words the gerund rule and the tallies read. A word keeps its apostrophe
// and its hyphen. A code span becomes a word and never a gap: dropping it
// makes the words on either side adjacent, and `over CODE, checking` then reads
// as a preposition with a gerund nobody wrote.
fn words(sentence: &[Char]) -> Vec<(String, usize)> {
    let mut found = Vec::new();
    let mut word = String::new();
    let mut start = 0;
    for (i, c) in sentence.iter().enumerate() {
        if c.c.is_ascii_alphabetic() || c.c == '\'' || c.c == '-' {
            if word.is_empty() {
                start = i;
            }
            word.push(c.c);
            continue;
        }
        if !word.is_empty() {
            found.push((std::mem::take(&mut word), start));
        }
        if c.c == ATOM {
            found.push(("codespan".to_string(), i));
        }
    }
    if !word.is_empty() {
        found.push((word, start));
    }
    found
}

fn adverb(word: &str) -> bool {
    ADVERBS.contains(&word) || word.ends_with("ly")
}

// Three letters or fewer is not a participle, which is what keeps `red` out.
fn participle(word: &str) -> bool {
    IRREGULAR.contains(&word) || (word.ends_with("ed") && word.len() > 3)
}

// The word before, skipping every adverb.
fn prior(words: &[String], i: usize) -> String {
    words[..i]
        .iter()
        .rev()
        .map(|word| word.to_lowercase())
        .find(|word| !adverb(word))
        .unwrap_or_default()
}

// An `-ing` form after a form of be or a preposition. A hyphenated word is a
// compound adjective and never a verb form, so `load-bearing` after `is` is not
// the progressive it looks like.
fn gerund(words: &[String]) -> Option<usize> {
    (0..words.len()).find(|i| {
        let lower = words[*i].to_lowercase();
        let verb = !lower.contains('-')
            && lower.ends_with("ing")
            && lower.len() >= 5
            && !NOUNS.contains(&lower.as_str());
        let before = prior(words, *i);
        verb && (BE.contains(&before.as_str()) || PREPOSITIONS.contains(&before.as_str()))
    })
}

// Harper's plain English tokens, with each code span and link as one
// unlintable token, as Harper's Markdown parser makes a code span.
struct Atoms(Vec<Range<usize>>);

impl Parser for Atoms {
    fn parse(&self, source: &[char]) -> Vec<Token> {
        let mut tokens: Vec<Token> = Vec::new();
        for token in PlainEnglish.parse(source) {
            let Some(atom) = self.0.iter().find(|atom| atom.contains(&token.span.start)) else {
                tokens.push(token);
                continue;
            };
            match tokens.last_mut() {
                Some(last) if last.kind.is_unlintable() && atom.contains(&last.span.start) => {
                    last.span.end = token.span.end;
                }
                _ => tokens.push(Token::new(token.span, TokenKind::Unlintable)),
            }
        }
        tokens
    }
}

fn asks(sentence: &[Token], word: &impl Fn(&Token) -> String) -> bool {
    let first = sentence
        .iter()
        .find(|t| matches!(t.kind, TokenKind::Word(_)));
    let last = sentence
        .iter()
        .rfind(|t| !matches!(t.kind, TokenKind::Space(_) | TokenKind::Newline(_)));
    first.is_some_and(|t| {
        let w = word(t);
        HAVE.contains(&w.as_str()) || ASK.contains(&w.as_str())
    }) && last.is_some_and(|t| word(t) == "?")
}

// The index of `have` and the pair it forms, for the first participle that a
// walk back over any word reaches `have` from. A determiner, a number or a noun
// opens a noun phrase, so `has a fixed span` is a possession. `to` and a form
// of `be` end the walk, so `has nothing to run` and `has records which were
// refused` are not tenses. In a question the subject follows `have`, so the
// walk passes a noun phrase there, unless no noun or pronoun stands in it.
fn perfect(sentence: &[Token], word: &impl Fn(&Token) -> String) -> Option<(usize, String)> {
    let question = asks(sentence, word);
    for (i, token) in sentence.iter().enumerate() {
        let TokenKind::Word(Some(metadata)) = &token.kind else {
            continue;
        };
        let participle = word(token);
        let past = metadata.is_verb_past_participle_form()
            || metadata.verb.is_some_and(|v| {
                v.verb_forms
                    .is_some_and(|f| f.contains(VerbFormFlags::PAST))
            })
            || participle == "been";
        if !past {
            continue;
        }
        let mut opened = false;
        let mut subject = false;
        for j in (0..i).rev() {
            match &sentence[j].kind {
                TokenKind::Space(_) | TokenKind::Newline(_) | TokenKind::Punctuation(_) => {}
                TokenKind::Word(before) => {
                    let w = word(&sentence[j]);
                    if HAVE.contains(&w.as_str()) {
                        if opened && !subject {
                            break;
                        }
                        return Some((j, format!("{w} {participle}")));
                    }
                    let tag = before.as_ref().and_then(|m| m.pos_tag);
                    if w == "to" || BE.contains(&w.as_str()) {
                        break;
                    }
                    match tag {
                        Some(UPOS::NOUN | UPOS::PROPN) if question => subject = true,
                        Some(UPOS::PRON) => subject = true,
                        Some(UPOS::DET | UPOS::NUM) if question => opened = true,
                        Some(UPOS::DET | UPOS::NUM | UPOS::NOUN | UPOS::PROPN) => break,
                        _ => {}
                    }
                }
                TokenKind::Number(_) if question => opened = true,
                // A code span, a number or an address.
                _ => break,
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    // The findings a record holding `text` gives, with the path left out.
    fn findings(text: &str) -> Vec<String> {
        findings_with("", text)
    }

    fn findings_with(participles: &str, text: &str) -> Vec<String> {
        let dictionary = dictionary(participles);
        Record::read("r.md", text, &dictionary)
            .findings
            .into_iter()
            .map(|finding| finding.replace("r.md:", ""))
            .collect()
    }

    fn passives(text: &str) -> u32 {
        let dictionary = dictionary("");
        Record::read("r.md", text, &dictionary).tally.passives
    }

    fn sentences(text: &str) -> u32 {
        let dictionary = dictionary("");
        Record::read("r.md", text, &dictionary).tally.sentences
    }

    // The bare lines and the prose lines that evidence density counts.
    fn density(text: &str) -> (u32, u32) {
        let dictionary = dictionary("");
        let record = Record::read("r.md", text, &dictionary);
        (record.bare, record.prose)
    }

    fn sections(text: &str) -> Vec<String> {
        let dictionary = dictionary("");
        Record::read("r.md", text, &dictionary).sections
    }

    // The findings on the Downside and the Confirmation of a record holding `text`.
    fn parts(text: &str) -> Vec<String> {
        let dictionary = dictionary("");
        Record::read("r.md", text, &dictionary).parts()
    }

    // The findings on the Evidence section of a record holding `text`.
    fn evidence(text: &str) -> Vec<String> {
        let dictionary = dictionary("");
        Record::read("r.md", text, &dictionary).evidence()
    }

    // A Downside that breaks no rule, above `text`.
    fn costed(text: &str) -> String {
        format!("**Downside:**\n\n- **It costs.** The cost is named.\n\n{text}")
    }

    #[test]
    fn a_downside_label_followed_by_a_sentence_has_a_preamble() {
        let found = parts("**Downside:** It costs.\n\n- **A.** B.\n");
        assert_eq!(found, ["preamble\tr.md:1"]);
    }

    #[test]
    fn a_count_in_a_word_or_in_digits_opens_a_counted_preamble() {
        for rest in [" Three costs.", " two costs.", " 3 costs.", "   ten"] {
            let found = parts(&format!("**Downside:**{rest}\n\n- **A.** B.\n"));
            assert_eq!(found, ["preamble\tr.md:1", "counted\tr.md:1"], "{rest}");
        }
        for rest in [" Tenth cost.", " 3costs."] {
            let found = parts(&format!("**Downside:**{rest}\n\n- **A.** B.\n"));
            assert_eq!(found, ["preamble\tr.md:1"], "{rest}");
        }
    }

    #[test]
    fn spaces_after_the_label_are_not_a_preamble() {
        assert_eq!(parts("**Downside:**  \n\n- **A.** B.\n"), [] as [&str; 0]);
    }

    #[test]
    fn a_record_with_no_downside_label_has_no_list_of_costs() {
        assert_eq!(parts("It costs.\n"), ["listless\tr.md: no Downside label"]);
    }

    #[test]
    fn a_downside_label_named_inside_a_table_is_not_the_label() {
        let found = parts("| the label |\n|---|\n| **Downside:** |\n");
        assert_eq!(found, ["listless\tr.md: no Downside label"]);
    }

    #[test]
    fn a_fenced_downside_label_before_the_real_one_is_not_the_label() {
        let found = parts("```markdown\n**Downside:** a quote.\n```\n\n**Downside:**\n\n- A.\n");
        assert_eq!(found, ["leadins\tr.md:5: 0 lead-ins over 1 costs"]);
    }

    #[test]
    fn a_downside_with_no_list_has_no_costs() {
        assert_eq!(parts("**Downside:**\n\nIt costs.\n"), ["listless\tr.md:1"]);
    }

    #[test]
    fn a_list_under_a_later_heading_is_not_a_cost() {
        let found = parts("**Downside:**\n\nIt costs.\n\n## Next\n\n- **A.** B.\n");
        assert_eq!(found, ["listless\tr.md:1"]);
    }

    #[test]
    fn a_cost_with_no_bold_lead_in_is_found() {
        let found = parts("**Downside:**\n\n- It costs.\n");
        assert_eq!(found, ["leadins\tr.md:1: 0 lead-ins over 1 costs"]);
    }

    #[test]
    fn two_lead_ins_on_one_line_are_two_lead_ins() {
        let found = parts("**Downside:**\n\n- **A.** B. - **C.** D.\n");
        assert_eq!(found, ["leadins\tr.md:1: 2 lead-ins over 1 costs"]);
    }

    #[test]
    fn a_nested_cost_is_a_cost_and_a_warning_sign_may_precede_its_lead_in() {
        let found = parts("**Downside:**\n\n- **A.** B.\n  - ⚠️ **C.** D.\n- E.\n");
        assert_eq!(found, ["leadins\tr.md:1: 2 lead-ins over 3 costs"]);
    }

    #[test]
    fn a_fenced_heading_under_the_label_does_not_end_its_costs() {
        let found = parts("**Downside:**\n\n```sh\n## a shell comment\n```\n\n- It costs.\n");
        assert_eq!(found, ["leadins\tr.md:1: 0 lead-ins over 1 costs"]);
    }

    #[test]
    fn a_fenced_list_line_under_the_label_is_not_a_cost() {
        let found = parts("**Downside:**\n\n- **A.** B.\n\n```sh\n- a shell line\n```\n");
        assert_eq!(found, [] as [&str; 0]);
    }

    #[test]
    fn each_phrase_that_admits_an_unwired_gate_is_found_when_no_issue_is_named() {
        for admission in [
            "The gate is not wired.",
            "It is run by hand.",
            "The check is not written yet.",
            "It does not exist yet.",
            "| rule | checked |\n|---|---|\n| one | no |",
        ] {
            let found = parts(&costed(&format!("## Confirmation\n\n{admission}\n")));
            assert_eq!(found, ["unwired\tr.md"], "{admission}");
        }
    }

    #[test]
    fn an_admission_names_its_issue_only_with_a_link_to_this_repository() {
        let named =
            "The gate is not wired. [Wire it](https://github.com/o/purba/issues/9) owns it.";
        assert_eq!(
            parts(&costed(&format!("## Confirmation\n\n{named}\n"))),
            [] as [&str; 0]
        );
        let other = named.replace("/purba/", "/other/");
        assert_eq!(
            parts(&costed(&format!("## Confirmation\n\n{other}\n"))),
            ["unwired\tr.md"]
        );
    }

    #[test]
    fn an_admission_outside_the_confirmation_needs_no_issue() {
        let text = format!(
            "The gate is not wired.\n\n{}",
            costed("## Confirmation\n\nIt holds.\n")
        );
        assert_eq!(parts(&text), [] as [&str; 0]);
    }

    #[test]
    fn a_sentence_under_evidence_admits_no_unwired_gate() {
        let text = "## Confirmation\n\nIt holds.\n\n## Evidence\n\nThe person scored it by hand.\n";
        assert_eq!(parts(&costed(text)), [] as [&str; 0]);
    }

    #[test]
    fn an_issue_under_evidence_names_no_issue_of_the_confirmation() {
        let text = "## Confirmation\n\nThe gate is not wired.\n\n## Evidence\n\n\
            [The rating](https://github.com/kalonji-tools/purba/issues/1462) made it.\n";
        assert_eq!(parts(&costed(text)), ["unwired\tr.md"]);
    }

    #[test]
    fn a_link_or_an_image_of_a_copy_with_no_evidence_is_found_at_the_first() {
        let text = "| fact | source |\n|---|---|\n\
            | it runs | [out.txt L1 at 1234abcd](../evidence/r/run/out.txt#L1) |\n\n\
            ![a plot](../evidence/r/run/plot.png)\n";
        assert_eq!(evidence(text), ["evidence\tr.md:3"]);
        let text = "![a plot](../evidence/r/run/plot.png)\n";
        assert_eq!(evidence(text), ["evidence\tr.md:1"]);
    }

    #[test]
    fn a_link_in_a_code_span_is_no_copy() {
        let text = "It is `[out.txt](../evidence/r/run/out.txt)`.\n";
        assert_eq!(evidence(text), [] as [&str; 0]);
    }

    #[test]
    fn each_list_line_of_evidence_is_a_caption_or_is_found() {
        let text = "## Evidence\n\nA sentence.\n\n\
            - **[run](../evidence/r/run/).** A log.\n\
            - **[run](../evidence/r/run/out.txt).** A file.\n";
        assert_eq!(evidence(text), ["item\tr.md\t5\trun", "caption\tr.md:6"]);
    }

    #[test]
    fn an_evidence_with_no_caption_is_found_at_its_heading() {
        assert_eq!(
            evidence("## Evidence\n\nA sentence.\n"),
            ["caption\tr.md:1"]
        );
    }

    #[test]
    fn a_fenced_confirmation_heading_is_not_the_confirmation() {
        let text = "```markdown\n## Confirmation\n\nThe old gate ran by hand.\n```\n\n";
        assert_eq!(parts(&costed(text)), [] as [&str; 0]);
    }

    #[test]
    fn a_fenced_admission_in_the_confirmation_is_not_found() {
        let text = "## Confirmation\n\nIt holds.\n\n```text\nThe old gate ran by hand.\n```\n";
        assert_eq!(parts(&costed(text)), [] as [&str; 0]);
    }

    #[test]
    fn a_level_two_heading_in_a_quote_or_a_list_item_is_not_a_section() {
        assert_eq!(sections("> ## Quoted\n\n- ## Listed\n"), [] as [&str; 0]);
    }

    #[test]
    fn a_line_underlined_with_dashes_is_a_section() {
        assert_eq!(sections("Confirmation\n---\n"), ["Confirmation"]);
    }

    #[test]
    fn a_mark_in_a_fenced_or_an_indented_code_block_is_not_found() {
        let found = findings("```\n<!-- #12 ADR-12\n```\n\n    <!-- #12 ADR-12\n");
        assert_eq!(found, [] as [&str; 0]);
    }

    #[test]
    fn a_mark_outside_a_code_block_is_found() {
        assert_eq!(
            findings("<!-- a note -->\n"),
            ["comment\t1:<!-- a note -->"]
        );
        assert_eq!(
            findings("It waits on #12.\n"),
            ["issue\t1:It waits on #12."]
        );
        assert_eq!(findings("It cites ADR-12.\n"), ["adr\t1:It cites ADR-12."]);
        assert_eq!(findings("It links #decision-outcome.\n"), [] as [&str; 0]);
    }

    fn filler(words: usize) -> String {
        "word ".repeat(words)
    }

    #[test]
    fn an_em_dash_in_a_table_cell_is_read() {
        let found = findings("| a | b |\n|---|---|\n| one — two | three |\n");
        assert_eq!(found, ["emdash\t3"]);
    }

    #[test]
    fn an_em_dash_in_a_code_span_or_a_fenced_block_is_not_read() {
        let found = findings("It quotes `a — b` here.\n\n```\na — b\n```\n");
        assert_eq!(found, [] as [&str; 0]);
    }

    #[test]
    fn two_globs_on_one_line_are_not_bold() {
        assert_eq!(
            findings("It names .github/** and /scripts/** alike.\n"),
            [] as [&str; 0]
        );
    }

    #[test]
    fn bold_after_a_code_span_sits_inside_the_sentence() {
        assert_eq!(findings("`mise` **really** runs it.\n"), ["bold\t1"]);
    }

    #[test]
    fn bold_that_opens_a_table_cell_opens_its_sentence() {
        let found = findings("| a | b |\n|---|---|\n| one | **two** |\n");
        assert_eq!(found, [] as [&str; 0]);
    }

    #[test]
    fn a_line_that_breaks_a_sentence_in_a_list_item_or_a_quote_is_wrapped() {
        for text in [
            "- The gate runs\n  on each record.\n",
            "> The gate runs\n> on each record.\n",
        ] {
            assert_eq!(findings(text), ["wrap\t1"], "{text}");
        }
    }

    #[test]
    fn a_line_before_a_list_a_table_a_fence_or_a_heading_is_not_wrapped() {
        for text in [
            "The rules are these:\n- One.\n",
            "The rules are these:\n| a |\n|---|\n",
            "The rules are these:\n```\nrule\n```\nThat is all.\n",
            "The rules are these:\n### Rules\nOne.\n",
            "- The rules are these:\n  - One.\n",
            "> The rules are these:\n> - One.\n",
        ] {
            assert_eq!(findings(text), [] as [&str; 0], "{text}");
        }
    }

    #[test]
    fn a_sentence_that_ends_inside_bold_is_not_wrapped() {
        assert_eq!(
            findings("**The rule is decided.**\nIt holds.\n"),
            [] as [&str; 0]
        );
    }

    #[test]
    fn a_link_is_one_word_whatever_its_title_holds() {
        let title = "[a title that is ten words long all on its own](https://example.invalid)";
        let found = findings(&format!("{}{title} end.\n", filler(23)));
        assert_eq!(found, [] as [&str; 0]);
    }

    #[test]
    fn a_code_span_is_one_word_and_never_none() {
        let span = "`one two three four five`";
        assert_eq!(
            findings(&format!("{}{span} end.\n", filler(23))),
            [] as [&str; 0]
        );
        let found = findings(&format!("{}{span} end.\n", filler(24)));
        assert_eq!(found, ["long\t1: 26 words"]);
    }

    #[test]
    fn a_mark_with_no_letter_and_no_digit_is_not_a_word() {
        assert_eq!(
            findings(&format!("{}/ end.\n", filler(24))),
            [] as [&str; 0]
        );
    }

    #[test]
    fn a_sentence_in_a_list_item_is_prose() {
        let found = findings(&format!("- {}end.\n", filler(25)));
        assert_eq!(found, ["long\t1: 26 words"]);
    }

    #[test]
    fn a_sentence_in_a_numbered_item_runs_to_twenty_words() {
        assert_eq!(
            findings(&format!("1. {}end.\n", filler(19))),
            [] as [&str; 0]
        );
        assert_eq!(
            findings(&format!("1. {}end.\n", filler(20))),
            ["step\t1: 21 words"]
        );
    }

    #[test]
    fn a_sentence_past_both_limits_in_a_numbered_item_is_one_finding() {
        let found = findings(&format!("1. {}end.\n", filler(25)));
        assert_eq!(found, ["step\t1: 26 words"]);
    }

    #[test]
    fn a_paragraph_in_a_loose_numbered_item_runs_to_twenty_words() {
        let found = findings(&format!("1. Step.\n\n   {}end.\n\n2. Step.\n", filler(20)));
        assert_eq!(found, ["step\t3: 21 words"]);
    }

    #[test]
    fn the_innermost_list_sets_the_limit() {
        let bulleted = findings(&format!("1. Step.\n   - {}end.\n", filler(24)));
        assert_eq!(bulleted, [] as [&str; 0]);
        let numbered = findings(&format!("- Item.\n  1. {}end.\n", filler(20)));
        assert_eq!(numbered, ["step\t2: 21 words"]);
    }

    #[test]
    fn a_paragraph_after_a_numbered_list_runs_to_twenty_five_words() {
        let found = findings(&format!("1. Step.\n\n{}end.\n", filler(24)));
        assert_eq!(found, [] as [&str; 0]);
    }

    #[test]
    fn a_table_cell_is_not_prose() {
        let found = findings(&format!("| a |\n|---|\n| {}end |\n", filler(29)));
        assert_eq!(found, [] as [&str; 0]);
    }

    #[test]
    fn a_block_quote_is_not_prose() {
        let text = format!("> {}end — and **so** on.\n", filler(25));
        assert_eq!(findings(&text), [] as [&str; 0]);
        assert_eq!(density(&text), (0, 0));
    }

    #[test]
    fn a_reach_is_not_prose() {
        let text = format!(
            "## Decision Outcome\n\n**Reach:** {}\n[a word](a.md#a)\n",
            "`p/**` ".repeat(30)
        );
        assert_eq!(findings(&text), [] as [&str; 0]);
        assert_eq!(density(&text), (0, 0));
        assert_eq!(sentences(&text), 0);
    }

    #[test]
    fn the_paragraph_after_a_reach_is_prose() {
        let text = "## Decision Outcome\n\n**Reach:** `p/**`\n\nThe gate has run.\n";
        assert_eq!(findings(text), ["tense\t5: has run"]);
    }

    #[test]
    fn a_reach_outside_the_decision_outcome_is_prose() {
        let text = format!("## Context\n\n**Reach:** {}end.\n", filler(25));
        assert_eq!(findings(&text), ["long\t3: 27 words"]);
    }

    #[test]
    fn an_html_block_is_not_prose() {
        let found = findings(&format!("<div>\n{}end.\n</div>\n", filler(25)));
        assert_eq!(found, [] as [&str; 0]);
    }

    #[test]
    fn an_exclamation_mark_and_a_question_mark_each_end_a_sentence() {
        let words = filler(13);
        let found = findings(&format!("{words}end! {words}end? {words}end.\n"));
        assert_eq!(found, [] as [&str; 0]);
    }

    #[test]
    fn a_blank_line_splits_a_paragraph() {
        let found = findings("One.\nTwo.\nThree.\nFour.\n\nFive.\nSix.\nSeven.\nEight.\n");
        assert_eq!(found, [] as [&str; 0]);
    }

    #[test]
    fn seven_list_items_are_not_a_paragraph() {
        let found = findings("- One.\n- Two.\n- Three.\n- Four.\n- Five.\n- Six.\n- Seven.\n");
        assert_eq!(found, [] as [&str; 0]);
    }

    #[test]
    fn a_list_item_of_seven_sentences_is_found() {
        for text in [
            "- One. Two. Three. Four. Five. Six. Seven.\n- Eight.\n",
            "- One. Two. Three. Four. Five. Six. Seven.\n\n- Eight.\n",
            "1. One. Two. Three. Four. Five. Six. Seven.\n",
        ] {
            assert_eq!(findings(text), ["para\t1: 7 sentences"], "{text}");
        }
    }

    #[test]
    fn a_blank_line_splits_a_paragraph_in_a_list_item() {
        let split = findings("- One. Two. Three.\n\n  Four. Five. Six. Seven.\n");
        assert_eq!(split, [] as [&str; 0]);
        let found = findings("- One. Two. Three.\n\n  Four. Five. Six. Seven. Eight. Nine. Ten.\n");
        assert_eq!(found, ["para\t3: 7 sentences"]);
    }

    #[test]
    fn a_footnote_or_a_definition_of_seven_sentences_is_found() {
        for (text, found) in [
            (
                "A note.[^1]\n\n[^1]: One. Two. Three. Four. Five. Six. Seven.\n",
                "para\t3: 7 sentences",
            ),
            (
                "Term\n: One. Two. Three. Four. Five. Six. Seven.\n",
                "para\t2: 7 sentences",
            ),
        ] {
            assert_eq!(findings(text), [found], "{text}");
        }
    }

    #[test]
    fn each_block_that_is_not_prose_closes_the_paragraph_above_it() {
        for closer in [
            "### A heading",
            "> Quoted.",
            "1. Numbered.",
            "* Starred.",
            "+ Plus.",
        ] {
            let text =
                format!("One.\nTwo.\nThree.\nFour.\n{closer}\nFive.\nSix.\nSeven.\nEight.\n");
            assert_eq!(findings(&text), [] as [&str; 0], "{closer}");
        }
    }

    #[test]
    fn an_indented_line_goes_on_with_the_paragraph_above_it() {
        let found = findings("One.\nTwo.\nThree.\nFour.\n  Five.\nSix.\nSeven.\n");
        assert_eq!(found, ["para\t7: 7 sentences"]);
    }

    #[test]
    fn a_code_span_keeps_a_preposition_and_a_gerund_apart() {
        let found = findings("It reads over `the tree`, checking each line.\n");
        assert_eq!(found, [] as [&str; 0]);
    }

    #[test]
    fn a_tense_wrapped_across_two_lines_is_found_at_its_first_line() {
        let found = findings("The gate has\nrefused the record.\n");
        assert_eq!(found, ["wrap\t1", "tense\t1: has refused"]);
    }

    #[test]
    fn a_table_row_a_heading_and_a_link_title_hold_no_tense() {
        for text in [
            "| a | The gate has refused the record. |\n|---|---|\n",
            "### The gate has refused the record\n",
            "See [the gate has refused the record](https://example.com) here.\n",
            "[**The gate has refused the record**](https://example.com) is the case.\n",
            "[*The gate has refused the record*](https://example.com) is the case.\n",
            "[~~The gate has refused the record~~](https://example.com) is the case.\n",
            "See [[the gate has refused the record]] here.\n",
        ] {
            assert_eq!(findings(text), [] as [&str; 0], "{text}");
        }
    }

    #[test]
    fn a_paragraph_that_ends_in_a_link_still_ends_there() {
        let found = findings("See [the list](https://example.com)\n\nHas the gate refused it?\n");
        assert_eq!(found, ["tense\t3: has refused"]);
    }

    #[test]
    fn a_fence_nested_under_a_list_item_opens_a_block() {
        let found = findings("- **This.** Chosen.\n\n  ```\n  a — b\n  ```\n");
        assert_eq!(found, [] as [&str; 0]);
    }

    #[test]
    fn a_fence_one_record_leaves_open_does_not_hide_the_next_record() {
        let dictionary = dictionary("");
        let first = Record::read("a.md", "One.\n\n```\nunclosed\n", &dictionary);
        let second = Record::read("b.md", "Something — else.\n", &dictionary);
        assert_eq!(first.findings, [] as [&str; 0]);
        assert_eq!(second.findings, ["emdash\tb.md:1"]);
    }

    #[test]
    fn a_line_that_holds_a_link_is_not_bare() {
        assert_eq!(
            density("Something needs [a decision](https://example.invalid).\n"),
            (0, 1)
        );
    }

    #[test]
    fn a_list_item_opened_by_a_plus_holds_no_prose_line() {
        assert_eq!(density("+ **This.** Chosen.\n"), (0, 0));
    }

    #[test]
    fn a_paragraph_in_a_list_item_holds_no_prose_line() {
        assert_eq!(density("- One.\n\n- Two.\n"), (0, 0));
    }

    #[test]
    fn bold_that_opens_a_second_sentence_passes() {
        let found = findings("Something needs a decision. **This one.** It is taken.\n");
        assert_eq!(found, [] as [&str; 0]);
    }

    #[test]
    fn one_bold_letter_inside_a_sentence_is_bold() {
        assert_eq!(findings("Something needs **a** decision.\n"), ["bold\t1"]);
    }

    #[test]
    fn a_paragraph_of_six_sentences_passes_and_a_longer_one_is_found_once() {
        let six = "One.\nTwo.\nThree.\nFour.\nFive.\nSix.\n";
        assert_eq!(findings(six), [] as [&str; 0]);
        let found = findings(&format!("{six}Seven.\nEight.\n"));
        assert_eq!(found, ["para\t7: 7 sentences"]);
    }

    #[test]
    fn a_gerund_after_a_form_of_be_or_a_preposition_is_found() {
        for (text, gerund) in [
            ("The gate is running the checks.", "running"),
            ("A writer finds it by running the gate.", "running"),
            ("The record names it as owing work.", "owing"),
            (
                "The gate stops, because refusing would close the issue.",
                "refusing",
            ),
        ] {
            assert_eq!(findings(text), [format!("ing\t1: {gerund}")], "{text}");
        }
    }

    #[test]
    fn an_adverb_between_the_two_does_not_hide_the_gerund() {
        for text in [
            "The gate is already running the checks.",
            "The gate is quickly running.",
            "The gate is not always running the checks.",
        ] {
            assert_eq!(findings(text), ["ing\t1: running"], "{text}");
        }
    }

    #[test]
    fn a_technical_noun_a_compound_and_a_word_of_four_letters_are_no_gerund() {
        for text in [
            "A rule is nothing without tooling.",
            "The setting is load-bearing.",
            "A host answers by ping.",
        ] {
            assert_eq!(findings(text), [] as [&str; 0], "{text}");
        }
    }

    #[test]
    fn a_perfect_tense_is_found_in_each_of_its_forms() {
        for (text, pair) in [
            ("They have refused it.", "have refused"),
            ("It had refused it.", "had refused"),
            ("It has written it.", "has written"),
            ("Having refused it, the gate stops.", "having refused"),
        ] {
            assert_eq!(findings(text), [format!("tense\t1: {pair}")], "{text}");
        }
    }

    #[test]
    fn an_adverb_does_not_hide_a_perfect_tense() {
        for (text, pair) in [
            ("The gate has not yet refused a record.", "has refused"),
            (
                "Having not yet refused it, the gate waits.",
                "having refused",
            ),
            ("A person has recently moved the date.", "has moved"),
            ("A person has since moved the date.", "has moved"),
            ("No person has ever moved the date.", "has moved"),
            ("A person has twice moved the date.", "has moved"),
        ] {
            assert_eq!(findings(text), [format!("tense\t1: {pair}")], "{text}");
        }
    }

    #[test]
    fn a_word_between_have_and_its_participle_does_not_hide_the_tense() {
        for (text, pair) in [
            ("A person has even moved the date.", "has moved"),
            ("The gate has itself refused the record.", "has refused"),
            ("Has anyone moved the date?", "has moved"),
            ("Has the gate refused the record?", "has refused"),
            ("Have purba's own 92 issues been consistent?", "have been"),
            ("Which records has the gate refused?", "has refused"),
            ("Why has the gate refused the record?", "has refused"),
            ("Have they all refused it?", "have refused"),
            (
                "Having itself refused it, the gate waits.",
                "having refused",
            ),
        ] {
            assert_eq!(findings(text), [format!("tense\t1: {pair}")], "{text}");
        }
    }

    #[test]
    fn a_participle_that_no_list_names_is_a_tense() {
        for (text, pair) in [
            ("This project has never had a contributor.", "has had"),
            ("The person has rewritten the record.", "has rewritten"),
        ] {
            assert_eq!(findings(text), [format!("tense\t1: {pair}")], "{text}");
        }
    }

    #[test]
    fn a_participle_is_a_tense_only_when_the_list_names_it() {
        let text = "It has grown one workflow at a time.\n";
        assert_eq!(findings(text), [] as [&str; 0]);
        assert_eq!(findings_with("grown\n", text), ["tense\t1: has grown"]);
    }

    #[test]
    fn a_modal_a_possession_an_obligation_a_passive_and_a_code_span_are_no_tense() {
        for text in [
            "The gate must be run, and that is a bound worth having.",
            "Not yet refused, the record stands.",
            "The gate has a fixed span.",
            "A check has nothing to run against.",
            "The gate has records which were refused.",
            "The lock has `rust` pinned.",
            "Does the record have a fixed span?",
            "Having a record refused is rare.",
            "What has a fixed span?",
            "Which record has 3 fixed spans?",
            "The record has its scope narrowed.",
        ] {
            assert_eq!(findings(text), [] as [&str; 0], "{text}");
        }
    }

    #[test]
    fn an_adverb_does_not_hide_the_passive_voice() {
        assert_eq!(passives("The gate is not yet refused by nothing.\n"), 1);
    }

    #[test]
    fn a_participle_is_irregular_or_ends_in_ed_and_runs_past_three_letters() {
        for (text, passive) in [
            ("The gate is used.", 1),
            ("The record is written.", 1),
            ("The light was red.", 0),
            ("The gate is open.", 0),
            ("The stock is undone.", 1),
            ("The record is rewritten.", 1),
            ("A record keeps the name it was born with.", 1),
            ("The error is withheld.", 1),
            ("The comment is split.", 1),
            ("The name can be rebound.", 1),
            ("The variable is unset.", 1),
        ] {
            assert_eq!(passives(text), passive, "{text}");
        }
    }

    #[test]
    fn inline_math_and_a_display_block_are_math() {
        let found = findings("It costs $x^2$ here.\n\n$$\ny = mx\n$$\n");
        assert_eq!(found, ["math\t1", "math\t3"]);
    }

    #[test]
    fn math_in_a_heading_or_a_link_title_is_math() {
        let found = findings("# The $x$ rule\n\nRead [the $y$ rule](a.md) here.\n");
        assert_eq!(found, ["math\t1", "math\t3"]);
    }

    #[test]
    fn a_code_span_a_math_fence_and_a_price_are_not_math() {
        let text =
            "Both `$var` and `$x` stay.\n\nIt costs $5 and $10 today.\n\n```math\ny = mx\n```\n";
        assert_eq!(findings(text), [] as [&str; 0]);
    }

    #[test]
    fn each_form_of_an_icon_in_a_mermaid_fence_is_found_at_its_line() {
        let text = "```mermaid\narchitecture-beta\n  service db(logos:aws-rds)[DB]\n```\n\n\
            ```mermaid\nflowchart LR\n  A@{ icon: \"fa:user\" }\n  B[fa:fa-twitter Tweet]\n  \
            C[fab:fa-github Code]\n```\n\n\
            ```mermaid\nmindmap\n  root\n    A\n    ::icon(fa fa-book)\n```\n";
        assert_eq!(
            findings(text),
            ["icon\t3", "icon\t8", "icon\t9", "icon\t10", "icon\t17"]
        );
    }

    #[test]
    fn a_built_in_icon_and_an_icon_outside_a_mermaid_fence_pass() {
        let text = "```mermaid\narchitecture-beta\n  group api(cloud)[API]\n  \
            service db(database)[DB] in api\n  service store(disk)[Store] in api\n  \
            service net(internet)[Net]\n  service web(server)[Web] in api\n  \
            service app[Label (x)]\n```\n\n\
            ```mermaid\nflowchart LR\n  A[\"icon: x\"]\n```\n\n\
            ```text\nA@{ icon: \"fa:user\" }\n```\n\nIt quotes `fa:fa-twitter` here.\n";
        assert_eq!(findings(text), [] as [&str; 0]);
    }
}
