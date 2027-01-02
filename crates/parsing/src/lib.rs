//! Parsing: reads a test module and turns its text into ruff's AST.

use std::fmt;
use std::fs;
use std::io;
use std::path::Path;

use ruff_python_ast::token::{Token, TokenKind};
use ruff_python_ast::{ModModule, PySourceType};
use ruff_source_file::LineIndex;
use ruff_text_size::{Ranged, TextLen, TextRange, TextSize};

mod blocks;
mod detached;
mod encoding;
mod ending;
mod facts;
mod literal;
mod lookup;
mod shape;
mod top;
mod walk;

pub use blocks::{blocks, keyword};
pub use encoding::DecodeError;
use encoding::{declared_encoding, decode, means_utf_8, not_utf_8, the_tokenizer_reads_as_utf_8};
pub use ending::ending;
pub use facts::{
    Binding, Facts, Imported, Scope, Test, TestFacts, is_test_name, locals, origins, parameters,
};
pub use literal::{class_inputs, inputs_of, is_dotted_name, is_literal};
pub use lookup::{Lookup, Origin};
pub use shape::{Check, Reads, Shape, Side, shape};
pub use top::top_imports;
pub use walk::{Arms, Enter, Node, walk};

const BYTE_ORDER_MARK: char = '\u{feff}';

/// One module: its text, ruff's tree of that text, where its trivia is, and
/// where each of its lines starts.
pub struct Module {
    source: String,
    syntax: ModModule,
    trivia: Vec<TextRange>,
    lines: LineIndex,
}

impl Module {
    /// The text of the module, after a leading byte order mark, if the file
    /// has one.
    #[must_use]
    pub fn source(&self) -> &str {
        &self.source
    }

    /// ruff's tree of the text.
    #[must_use]
    pub const fn syntax(&self) -> &ModModule {
        &self.syntax
    }

    /// The range of each comment, and of the backslash of each line
    /// continuation, in source order. ruff's tree holds neither.
    #[must_use]
    pub fn trivia(&self) -> &[TextRange] {
        &self.trivia
    }

    /// The place of `offset`, a byte offset into the text.
    #[must_use]
    pub fn position(&self, offset: TextSize) -> Position {
        place(&self.lines, &self.source, offset)
    }
}

/// Why a module gives no tree.
#[derive(Debug)]
pub enum Error {
    /// The file cannot be read.
    Read(io::Error),
    /// The bytes of the file give no text in their encoding.
    Decode(DecodeError),
    /// The text opens a bracket inside 200 others, or ruff found a syntax
    /// error in it.
    Syntax(SyntaxError),
    /// The text chains 6,000 operators.
    Overflow(OverflowError),
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Read(error) => error.fmt(formatter),
            Self::Decode(error) => error.fmt(formatter),
            Self::Syntax(error) => error.fmt(formatter),
            Self::Overflow(error) => error.fmt(formatter),
        }
    }
}

/// The first bracket that a module opens inside 200 others, or else the first
/// syntax error that ruff lists for it.
#[derive(Debug)]
pub struct SyntaxError {
    message: String,
    start: Position,
    end: Position,
}

impl SyntaxError {
    /// The words for the error: the tokenizer's words of the interpreter for
    /// the bracket, or ruff's.
    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }

    /// Where the error starts.
    #[must_use]
    pub const fn start(&self) -> Position {
        self.start
    }

    /// Where the error ends: the first position after it.
    #[must_use]
    pub const fn end(&self) -> Position {
        self.end
    }
}

impl fmt::Display for SyntaxError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "SyntaxError: {}", self.message)
    }
}

/// The operator that makes a chain in a module 6,000 operators long.
#[derive(Debug)]
pub struct OverflowError {
    start: Position,
    end: Position,
}

impl OverflowError {
    /// Where the operator starts.
    #[must_use]
    pub const fn start(&self) -> Position {
        self.start
    }

    /// Where the operator ends: the first position after it.
    #[must_use]
    pub const fn end(&self) -> Position {
        self.end
    }
}

impl fmt::Display for OverflowError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .write_str("MemoryError: Parser stack overflowed - Python source too complex to parse")
    }
}

/// A place in the text of a module, after a leading byte order mark.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Position {
    line: usize,
    column: usize,
}

impl Position {
    /// The line, from 1.
    #[must_use]
    pub const fn line(self) -> usize {
        self.line
    }

    /// The column, from 1. It counts Unicode scalars.
    #[must_use]
    pub const fn column(self) -> usize {
        self.column
    }
}

/// Reads the file at `path` and parses it.
///
/// # Errors
///
/// When the file cannot be read, the error is [`Error::Read`]. When its bytes
/// give no text in the encoding it declares, or in UTF-8, the error is
/// [`Error::Decode`]. When the file opens a bracket inside 200 others, or ruff
/// finds a syntax error in it, the error is [`Error::Syntax`], and it holds
/// that bracket, or the first error that ruff lists. When the file chains
/// 6,000 operators, the error is [`Error::Overflow`].
///
/// # Panics
///
/// In a build with the feature `fault`, when `PURBA_FAULT` is `parse`.
pub fn parse(path: &Path) -> Result<Module, Error> {
    if cfg!(feature = "fault")
        && std::env::var_os("PURBA_FAULT").is_some_and(|setting| setting == "parse")
    {
        panic!("PURBA_FAULT=parse");
    }
    let bytes = fs::read(path).map_err(Error::Read)?;
    let marked = bytes.starts_with(b"\xef\xbb\xbf");
    let declared = declared_encoding(&bytes);
    let source = match declared
        .as_deref()
        .filter(|name| !means_utf_8(name, marked))
    {
        // https://github.com/python/cpython/blob/v3.14.0/Parser/tokenizer/helpers.c#L423-L431
        Some(name) if marked => {
            return Err(DecodeError::error(format!(
                "encoding problem: {name} with BOM"
            )));
        }
        Some(name) => decode(&bytes, name)?,
        // CPython hands an alias of UTF-8 that its tokenizer does not read,
        // such as `utf8`, to the codec, and the codec's words refuse the bytes.
        // https://github.com/python/cpython/blob/v3.14.4/Parser/tokenizer/helpers.c#L306-L331
        // https://github.com/python/cpython/blob/v3.14.4/Parser/tokenizer/helpers.c#L418
        None => String::from_utf8(bytes).or_else(|error| match declared.as_deref() {
            Some(name) if !the_tokenizer_reads_as_utf_8(name) => decode(error.as_bytes(), name),
            _ => Err(not_utf_8(
                error.as_bytes(),
                error.utf8_error().valid_up_to(),
            )),
        })?,
    };
    parse_source(source)
}

/// Parses `source`, the text of a module, as [`parse`] parses the text of a
/// file.
///
/// # Errors
///
/// When it opens a bracket inside 200 others, chains 6,000 operators, or ruff
/// finds a syntax error in it.
#[expect(
    clippy::disallowed_methods,
    reason = "purba-parsing is the one caller of ruff's parser"
)]
pub fn parse_source(mut source: String) -> Result<Module, Error> {
    // CPython ignores this mark at the start of a file that is UTF-8.
    // https://docs.python.org/3.12/reference/lexical_analysis.html#encoding-declarations
    if source.starts_with(BYTE_ORDER_MARK) {
        source.remove(0);
    }
    let lines = LineIndex::from_source_text(&source);
    match too_deep(&source) {
        Some(TooDeep::Bracket(bracket)) => {
            return Err(Error::Syntax(SyntaxError {
                message: "too many nested parentheses".to_owned(),
                start: place(&lines, &source, bracket.start()),
                end: place(&lines, &source, bracket.end()),
            }));
        }
        Some(TooDeep::Chain(operator)) => {
            return Err(Error::Overflow(OverflowError {
                start: place(&lines, &source, operator.start()),
                end: place(&lines, &source, operator.end()),
            }));
        }
        None => {}
    }
    // `parse_module` drops the tree it recovered inside ruff, and that drop
    // recurses once for each level of nesting. `Module`'s drop does not.
    // https://github.com/astral-sh/ruff/blob/0.17.0/crates/ruff_python_parser/src/lib.rs#L477-L483
    let parsed = ruff_python_parser::parse_unchecked_source(&source, PySourceType::Python);
    let first = parsed
        .errors()
        .first()
        .map(|error| (error.error.to_string(), error.location));
    let trivia = trivia(&source, parsed.tokens());
    let module = Module {
        syntax: parsed.into_syntax(),
        source,
        trivia,
        lines,
    };
    match first {
        None => Ok(module),
        Some((message, location)) => Err(Error::Syntax(SyntaxError {
            message,
            start: module.position(location.start()),
            end: module.position(location.end()),
        })),
    }
}

/// The place of `offset` in `source`, whose lines `lines` holds.
fn place(lines: &LineIndex, source: &str, offset: TextSize) -> Position {
    let place = lines.line_column(offset, source);
    Position {
        line: place.line.get(),
        column: place.column.get(),
    }
}

// CPython's tokenizer refuses a bracket opened inside 200 others: `(`, `[`,
// `{`, and the `{` of an f-string.
// https://github.com/python/cpython/blob/v3.14.4/Parser/lexer/state.h#L7
// https://github.com/python/cpython/blob/v3.14.4/Parser/lexer/lexer.c#L1305-L1306
const MAXLEVEL: usize = 200;

// CPython's parser refuses a module whose parse nests 6,000 levels deep, and
// each unary operator in a row is one level.
// https://github.com/python/cpython/blob/v3.14.4/Parser/parser.c#L17
// https://github.com/python/cpython/blob/v3.14.4/Parser/parser.c#L14136
// https://github.com/python/cpython/blob/v3.14.4/Parser/parser.c#L12269
const MAXSTACK: usize = 6000;

/// The first token of a module that nests too deep.
enum TooDeep {
    /// A bracket opened inside `MAXLEVEL` others.
    Bracket(TextRange),
    /// The operator that makes a chain `MAXSTACK` operators long.
    Chain(TextRange),
}

/// The first token of `source` that nests too deep, if one does.
///
/// A chain is the operators in a row, with the chain before each bracket that
/// is still open.
//
// `docs/decisions/parsing-refuses-a-module-that-opens-a-bracket-inside-200-others.md`
// and `docs/decisions/parsing-refuses-a-module-whose-chain-of-operators-reaches-6000.md`
// say why parsing refuses each.
fn too_deep(source: &str) -> Option<TooDeep> {
    let mut lexer = ruff_python_parser::lexer::lex(source, ruff_python_parser::Mode::Module);
    // The chain before each open bracket, and their sum.
    let mut kept: Vec<usize> = Vec::new();
    let mut sum = 0_usize;
    let mut chain = 0_usize;
    loop {
        match lexer.next_token() {
            TokenKind::Lpar | TokenKind::Lsqb | TokenKind::Lbrace => {
                if kept.len() == MAXLEVEL {
                    return Some(TooDeep::Bracket(lexer.current_range()));
                }
                kept.push(chain);
                sum += chain;
                chain = 0;
            }
            TokenKind::Rpar | TokenKind::Rsqb | TokenKind::Rbrace => {
                sum -= kept.pop().unwrap_or(0);
                chain = 0;
            }
            TokenKind::Minus
            | TokenKind::Plus
            | TokenKind::Tilde
            | TokenKind::Not
            | TokenKind::Star => {
                chain += 1;
                if sum + chain == MAXSTACK {
                    return Some(TooDeep::Chain(lexer.current_range()));
                }
            }
            TokenKind::Comment | TokenKind::NonLogicalNewline => {}
            TokenKind::EndOfFile => return None,
            _ => chain = 0,
        }
    }
}

/// The range of each comment token, and of each backslash between two tokens.
fn trivia(source: &str, tokens: &[Token]) -> Vec<TextRange> {
    // Outside a token, a backslash can only start a line continuation.
    // https://docs.python.org/3.12/reference/lexical_analysis.html#explicit-line-joining
    let mut trivia = Vec::new();
    let mut end = TextSize::default();
    for token in tokens {
        let gap = TextRange::new(end, token.start());
        trivia.extend(source[gap].match_indices('\\').map(|(at, _)| {
            TextRange::at(
                gap.start() + TextSize::try_from(at).unwrap_or_default(),
                '\\'.text_len(),
            )
        }));
        if token.kind() == TokenKind::Comment {
            trivia.push(token.range());
        }
        end = token.end();
    }
    trivia
}
