//! Parsing: reads a test module and turns its text into ruff's AST.

use std::cell::RefCell;
use std::ffi::CString;
use std::fmt;
use std::fs;
use std::io;
use std::iter;
use std::mem;
use std::path::Path;

use pyo3::Python;
use pyo3::types::{PyBytes, PyString, PyStringMethods};

use ruff_python_ast::token::{Token, TokenKind};
use ruff_python_ast::visitor::transformer::{
    Transformer, walk_expr, walk_interpolated_string_element, walk_pattern, walk_stmt,
};
use ruff_python_ast::{
    AtomicNodeIndex, CmpOp, ExceptHandler, Expr, ExprNoneLiteral, InterpolatedStringElement,
    InterpolatedStringLiteralElement, ModModule, Operator, Pattern, PatternMatchAs, PySourceType,
    Stmt, StmtAssert, StmtPass, UnaryOp,
};
use ruff_source_file::LineIndex;
use ruff_text_size::{Ranged, TextLen, TextRange, TextSize};

mod facts;
mod walk;

pub use facts::{
    Binding, Facts, Imported, Scope, Test, TestFacts, is_test_name, locals, origins, parameters,
};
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

impl Drop for Module {
    // The drop glue of ruff's tree recurses once for each level of nesting,
    // and a module can nest deeper than the stack.
    // https://doc.rust-lang.org/reference/destructors.html
    fn drop(&mut self) {
        let detached = Detached::default();
        detached
            .stmts
            .borrow_mut()
            .extend(mem::take(&mut self.syntax.body));
        while detached.free_last(&detached.exprs, walk_expr)
            || detached.free_last(&detached.stmts, walk_stmt)
            || detached.free_last(&detached.patterns, walk_pattern)
            || detached.free_last(&detached.elements, walk_interpolated_string_element)
        {}
    }
}

/// The nodes taken out of a tree that is being freed.
#[derive(Default)]
struct Detached {
    exprs: RefCell<Vec<Expr>>,
    stmts: RefCell<Vec<Stmt>>,
    patterns: RefCell<Vec<Pattern>>,
    elements: RefCell<Vec<InterpolatedStringElement>>,
}

impl Detached {
    /// Moves the children of the last node of `nodes` onto the lists, and frees
    /// that node. Gives `false` when `nodes` is empty.
    fn free_last<T>(&self, nodes: &RefCell<Vec<T>>, walk: fn(&Self, &mut T)) -> bool {
        let last = nodes.borrow_mut().pop();
        let Some(mut node) = last else {
            return false;
        };
        walk(self, &mut node);
        true
    }
}

impl Transformer for Detached {
    fn visit_expr(&self, expr: &mut Expr) {
        let leaf = Expr::NoneLiteral(ExprNoneLiteral::default());
        self.exprs.borrow_mut().push(mem::replace(expr, leaf));
    }

    fn visit_stmt(&self, stmt: &mut Stmt) {
        let leaf = Stmt::Pass(StmtPass {
            node_index: AtomicNodeIndex::default(),
            range: TextRange::default(),
        });
        self.stmts.borrow_mut().push(mem::replace(stmt, leaf));
    }

    fn visit_pattern(&self, pattern: &mut Pattern) {
        let leaf = Pattern::MatchAs(PatternMatchAs {
            node_index: AtomicNodeIndex::default(),
            range: TextRange::default(),
            pattern: None,
            name: None,
        });
        self.patterns.borrow_mut().push(mem::replace(pattern, leaf));
    }

    fn visit_interpolated_string_element(&self, element: &mut InterpolatedStringElement) {
        let leaf = InterpolatedStringElement::Literal(InterpolatedStringLiteralElement {
            range: TextRange::default(),
            node_index: AtomicNodeIndex::default(),
            value: Box::default(),
        });
        self.elements.borrow_mut().push(mem::replace(element, leaf));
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

/// Why the bytes of a module give no text, in the words of the interpreter's
/// codec, or in purba's.
#[derive(Debug)]
pub struct DecodeError {
    message: String,
}

impl DecodeError {
    fn error(message: impl Into<String>) -> Error {
        Error::Decode(Self {
            message: message.into(),
        })
    }
}

impl fmt::Display for DecodeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "SyntaxError: {}", self.message)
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

/// The error of a module read as UTF-8 whose byte at `at` starts no UTF-8
/// character. It names that byte and its line.
//
// CPython 3.14.1 checks each byte, a byte of a comment too, and gives these
// words. It turns `\r\n` and `\r` into `\n` first, then counts a line at `\n`.
// https://github.com/python/cpython/blob/v3.14.1/Parser/tokenizer/helpers.c#L529-L535
// https://github.com/python/cpython/blob/v3.14.4/Parser/tokenizer/helpers.c#L236-L239
// https://github.com/python/cpython/blob/v3.14.4/Parser/tokenizer/helpers.c#L519-L520
fn not_utf_8(bytes: &[u8], at: usize) -> Error {
    let ends = bytes[..at]
        .iter()
        .enumerate()
        .filter(|&(index, &byte)| {
            byte == b'\n' || (byte == b'\r' && bytes.get(index + 1) != Some(&b'\n'))
        })
        .count();
    DecodeError::error(format!(
        "Non-UTF-8 code starting with '\\x{:02x}' on line {}, but no encoding declared; \
         see https://peps.python.org/pep-0263/ for details",
        bytes[at],
        ends + 1
    ))
}

/// The text of `bytes` in the text encoding `name`, as the interpreter's codec
/// of that name gives it.
//
// `PyUnicode_FromEncodedObject` decodes through `PyUnicode_Decode`, which
// refuses a codec that is not a text encoding, as CPython's reader does.
// https://github.com/python/cpython/blob/v3.14.0/Objects/unicodeobject.c#L3712
fn decode(bytes: &[u8], name: &str) -> Result<String, Error> {
    let name = CString::new(name).expect("a declared name holds no NUL");
    Python::attach(|py| {
        PyString::from_encoded_object(&PyBytes::new(py, bytes), Some(&name), None)
            .and_then(|text| text.to_str().map(str::to_owned))
            .map_err(|error| DecodeError::error(error.value(py).to_string()))
    })
}

/// The encoding that the module declares, if it declares one.
//
// CPython reads a declaration only in a line that holds only a comment. It
// reads line 1, and line 2 when line 1 is blank or holds a comment with no
// declaration. A line ends at `\r\n`, `\r` or `\n`.
// https://github.com/python/cpython/blob/v3.14.0/Parser/tokenizer/helpers.c#L212-L239
// https://github.com/python/cpython/blob/v3.14.0/Parser/tokenizer/helpers.c#L334-L380
// https://github.com/python/cpython/blob/v3.14.0/Parser/tokenizer/helpers.c#L386-L434
fn declared_encoding(bytes: &[u8]) -> Option<String> {
    let text = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes);
    for line in lines(text).take(2) {
        let start = skip(line, b" \t\x0c");
        match start.first() {
            Some(b'#') => {
                if let Some(name) = coding_name(start) {
                    return Some(name);
                }
            }
            None => {}
            Some(_) => return None,
        }
    }
    None
}

/// The lines of `text`, each without its end: `\r\n`, `\r` or `\n`.
fn lines(mut text: &[u8]) -> impl Iterator<Item = &[u8]> {
    std::iter::from_fn(move || {
        if text.is_empty() {
            return None;
        }
        let end = text
            .iter()
            .position(|&byte| byte == b'\n' || byte == b'\r')
            .unwrap_or(text.len());
        let (line, rest) = text.split_at(end);
        text = rest
            .strip_prefix(b"\r\n")
            .or_else(|| rest.get(1..))
            .unwrap_or_default();
        Some(line)
    })
}

/// `bytes` after each leading byte that is one of `these`.
fn skip<'a>(bytes: &'a [u8], these: &[u8]) -> &'a [u8] {
    let start = bytes
        .iter()
        .position(|byte| !these.contains(byte))
        .unwrap_or(bytes.len());
    &bytes[start..]
}

/// The name after the first `coding:` or `coding=` of a comment.
fn coding_name(comment: &[u8]) -> Option<String> {
    (0..comment.len()).find_map(|at| {
        let after = comment[at..].strip_prefix(b"coding")?;
        let (&mark, rest) = after.split_first()?;
        if mark != b':' && mark != b'=' {
            return None;
        }
        let rest = skip(rest, b" \t");
        let end = rest
            .iter()
            .position(|&byte| !(byte.is_ascii_alphanumeric() || b"-_.".contains(&byte)))
            .unwrap_or(rest.len());
        (end > 0).then(|| String::from_utf8_lossy(&rest[..end]).into_owned())
    })
}

/// Whether the tokenizer of `CPython` decodes a module that declares `name`
/// itself, as UTF-8, and gives no codec the bytes.
fn the_tokenizer_reads_as_utf_8(name: &str) -> bool {
    let tokenizer: String = name
        .chars()
        .take(12)
        .map(|c| {
            if c == '_' {
                '-'
            } else {
                c.to_ascii_lowercase()
            }
        })
        .collect();
    tokenizer == "utf-8" || tokenizer.starts_with("utf-8-")
}

/// Whether a module that declares `name` is decoded with UTF-8. `marked` says
/// whether the file starts with a byte order mark.
//
// The tokenizer of CPython takes `utf-8` and `utf-8-…`, in any case and with
// `_` for `-`. After a mark, it refuses any other name. Without a mark, it
// gives any other name to `codecs`. The names that follow are the codecs
// `utf_8` and `utf_8_sig`, which both decode UTF-8, and the aliases of `utf_8`.
// https://github.com/python/cpython/blob/v3.14.0/Parser/tokenizer/helpers.c#L304-L320
// https://github.com/python/cpython/blob/v3.14.0/Parser/tokenizer/helpers.c#L423-L431
// https://github.com/python/cpython/blob/v3.14.0/Lib/encodings/aliases.py#L540-L546
fn means_utf_8(name: &str, marked: bool) -> bool {
    if the_tokenizer_reads_as_utf_8(name) {
        return true;
    }
    if marked {
        return false;
    }
    // `codecs` lowers the case, and turns each run of characters other than
    // letters, digits and `.` into one `_`. It looks up an alias as that name,
    // or with `.` as `_`, and a module only as that name, with no `.`.
    // https://github.com/python/cpython/blob/v3.14.0/Objects/unicodeobject.c#L3596-L3640
    // https://github.com/python/cpython/blob/v3.14.0/Lib/encodings/__init__.py#L71-L95
    let mut codec = String::new();
    let mut gap = false;
    for c in name.chars() {
        if c.is_ascii_alphanumeric() || c == '.' {
            if gap && !codec.is_empty() {
                codec.push('_');
            }
            gap = false;
            codec.push(c.to_ascii_lowercase());
        } else {
            gap = true;
        }
    }
    let alias = |key: &str| {
        matches!(
            key,
            "u8" | "utf" | "utf8" | "utf8_ucs2" | "utf8_ucs4" | "cp65001"
        )
    };
    matches!(codec.as_str(), "utf_8" | "utf_8_sig")
        || alias(&codec)
        || alias(&codec.replace('.', "_"))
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

/// Whether `expr` is a literal.
///
/// A literal is a string, bytes, a number, `True`, `False`, `None`, `...`, an
/// f-string with no placeholder, an operator on literals, or a list, tuple, set
/// or dict of these, where a dict may spread one with `**`.
#[must_use]
pub fn is_literal(expr: &Expr) -> bool {
    inputs_of(expr, |_| false).is_some()
}

/// The inputs of `expr`, when it is a literal once each input counts as one.
///
/// An input is a name that `is_input` takes. It stands alone, or as an item, a
/// key or a value of a list, a tuple, a set or a dict at any depth, or after
/// `**` in a dict. A name that an operator takes, or that follows `*`, makes no
/// literal. Each input comes once, in source order. `None` when `expr` is no
/// such literal.
#[must_use]
pub fn inputs_of(expr: &Expr, is_input: impl Fn(&str) -> bool) -> Option<Vec<&str>> {
    // A walk that recurses once for each level of nesting overflows the stack
    // on an expression that nests deeper than the stack. Each pending value
    // carries whether an operator takes it.
    let mut pending = vec![(expr, false)];
    let mut inputs: Vec<(TextSize, &str)> = Vec::new();
    while let Some((expr, operand)) = pending.pop() {
        match expr {
            Expr::StringLiteral(_)
            | Expr::BytesLiteral(_)
            | Expr::NumberLiteral(_)
            | Expr::BooleanLiteral(_)
            | Expr::NoneLiteral(_)
            | Expr::EllipsisLiteral(_) => {}
            Expr::FString(string)
                if string
                    .value
                    .f_strings()
                    .all(|part| part.elements.interpolations().next().is_none()) => {}
            Expr::Name(name) if !operand && is_input(name.id.as_str()) => {
                inputs.push((name.start(), name.id.as_str()));
            }
            Expr::UnaryOp(operation) => pending.push((&operation.operand, true)),
            Expr::BinOp(operation) => {
                pending.push((&operation.left, true));
                pending.push((&operation.right, true));
            }
            Expr::List(list) => pending.extend(list.elts.iter().map(|item| (item, operand))),
            Expr::Tuple(tuple) => pending.extend(tuple.elts.iter().map(|item| (item, operand))),
            Expr::Set(set) => pending.extend(set.elts.iter().map(|item| (item, operand))),
            Expr::Dict(dict) => {
                for item in &dict.items {
                    if let Some(key) = &item.key {
                        pending.push((key, operand));
                    }
                    pending.push((&item.value, operand));
                }
            }
            _ => return None,
        }
    }
    inputs.sort_by_key(|(start, _)| *start);
    let mut names: Vec<&str> = Vec::new();
    for (_, name) in inputs {
        if !names.contains(&name) {
            names.push(name);
        }
    }
    Some(names)
}

/// The inputs of `kind`, the type of an `isinstance`, when it is a class by
/// its name.
///
/// A class by its name is a name or a dotted name whose head is neither an
/// input nor a name that `is_bound` takes, or an input that `is_input` takes,
/// standing alone, or a tuple or a `|` of these, where `None` may stand in a
/// `|`. A tuple or a `|` inside a tuple, and a tuple inside a `|`, is none.
/// Each input comes once, in source order.
///
/// # Errors
///
/// The first part of `kind`, in source order, that is no class by its name.
pub fn class_inputs(
    kind: &Expr,
    is_input: impl Fn(&str) -> bool,
    is_bound: impl Fn(&str) -> bool,
) -> Result<Vec<&str>, &Expr> {
    /// Where a part of the type stands.
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Place {
        Whole,
        Tuple,
        Union,
    }
    let mut names: Vec<&str> = Vec::new();
    // Each part still to judge, last first, and where it stands.
    let mut pending = vec![(kind, Place::Whole)];
    while let Some((part, place)) = pending.pop() {
        match part {
            Expr::Tuple(tuple) if place == Place::Whole && !tuple.elts.is_empty() => {
                pending.extend(tuple.elts.iter().rev().map(|item| (item, Place::Tuple)));
            }
            Expr::BinOp(operation) if place != Place::Tuple && operation.op == Operator::BitOr => {
                pending.push((&operation.right, Place::Union));
                pending.push((&operation.left, Place::Union));
            }
            Expr::NoneLiteral(_) if place == Place::Union => {}
            Expr::Name(name) if is_input(name.id.as_str()) => {
                if !names.contains(&name.id.as_str()) {
                    names.push(name.id.as_str());
                }
            }
            _ => match head(part) {
                Some(head) if !is_input(head) && !is_bound(head) => {}
                _ => return Err(part),
            },
        }
    }
    Ok(names)
}

/// Whether `expr` is a name or a dotted name.
#[must_use]
pub fn is_dotted_name(expr: &Expr) -> bool {
    head(expr).is_some()
}

/// The first name of `expr`, when it is a name or a dotted name.
fn head(mut expr: &Expr) -> Option<&str> {
    loop {
        match expr {
            Expr::Name(name) => return Some(name.id.as_str()),
            Expr::Attribute(attribute) => expr = &attribute.value,
            _ => return None,
        }
    }
}

/// One of the four reads that an expectation may take besides a comparison.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reads {
    /// `not x`: the reading is empty or false.
    Not,
    /// `isinstance(x, T)`: the reading is an instance of `T`.
    Instance,
    /// `x.startswith(y)`: the reading starts with `y`.
    Start,
    /// `x.endswith(y)`: the reading ends with `y`.
    End,
}

/// One side of a comparison.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
}

impl Side {
    /// This side of a comparison of `left` and `right`.
    #[must_use]
    pub const fn of<'a>(self, left: &'a Expr, right: &'a Expr) -> &'a Expr {
        match self {
            Self::Left => left,
            Self::Right => right,
        }
    }
}

/// One check: a comparison of two values by one operator, or one of the four
/// reads.
#[derive(Clone, Copy, Debug)]
pub enum Check<'a> {
    /// `left <op> right`, and the side that is its expected value: the side
    /// that is a literal, the right side when both are. When neither is, the
    /// side that holds only literals and inputs, the right side when both do
    /// or when neither does.
    Compare {
        op: CmpOp,
        left: &'a Expr,
        right: &'a Expr,
        expected: Side,
    },
    /// One of the four reads: its reading, and the type or the argument that
    /// it takes. `not x` takes none.
    Read {
        read: Reads,
        reading: &'a Expr,
        other: Option<&'a Expr>,
    },
}

impl<'a> Check<'a> {
    /// The values of this check, in source order. A comparison gives both
    /// sides. A read gives its reading, and the type or the argument that it
    /// takes.
    #[must_use]
    pub const fn values(self) -> (&'a Expr, Option<&'a Expr>) {
        match self {
            Self::Compare { left, right, .. } => (left, Some(right)),
            Self::Read { reading, other, .. } => (reading, other),
        }
    }
}

/// The shape of an assert's test.
#[derive(Clone, Copy, Debug)]
pub enum Shape<'a> {
    /// The test is one check.
    Check(Check<'a>),
    /// `all(<check> for <target> in <reading>)`, or `any(…)`: a generator with
    /// one `for` and no `if`, whose item is one check.
    Each {
        any: bool,
        check: Check<'a>,
        item: &'a Expr,
        target: &'a Expr,
        reading: &'a Expr,
    },
    /// Another `all()` or `any()`: its function, and the words that name its
    /// shape, such as `with an if`.
    OtherEach {
        function: &'static str,
        shape: &'static str,
    },
    /// Any other test. It is no check.
    Other,
}

/// The shape of `test`.
///
/// A comparison is one check when it has one operator. A read is one check
/// when it is `not x`, `isinstance(x, T)` with two positional arguments, or
/// `x.startswith(y)` or `x.endswith(y)` with one.
///
/// An `all()` or an `any()` is `Each` or `OtherEach` only when it takes one
/// positional argument, a generator or a list. An `if`, a second `for` or a `:=` in the
/// item names its shape first. An `all()` or an `any()` of another argument,
/// or of a generator whose one `for` is async or whose item is no check, is
/// `Other`.
///
/// An input is a name that `is_input` takes, as [`inputs_of`] counts it. The
/// inputs decide the expected side of a comparison where neither side is a
/// literal.
#[must_use]
pub fn shape(test: &Expr, is_input: impl Fn(&str) -> bool) -> Shape<'_> {
    if let Some(check) = check(test, &is_input) {
        return Shape::Check(check);
    }
    each(test, &is_input).unwrap_or(Shape::Other)
}

/// The check that `test` is, or `None`. `is_input` takes each input.
fn check<'a>(test: &'a Expr, is_input: &impl Fn(&str) -> bool) -> Option<Check<'a>> {
    match test {
        Expr::Compare(compare) => match (&*compare.ops, &*compare.operands) {
            ([op], [left, right]) => Some(Check::Compare {
                op: *op,
                left,
                right,
                expected: expected(left, right, is_input),
            }),
            _ => None,
        },
        _ => read(test).map(|(read, reading, other)| Check::Read {
            read,
            reading,
            other,
        }),
    }
}

/// The expected side of a comparison of `left` and `right`, as
/// [`Check::Compare`] says, where `is_input` takes each input.
fn expected(left: &Expr, right: &Expr, is_input: &impl Fn(&str) -> bool) -> Side {
    let holds = |side| inputs_of(side, is_input).is_some();
    if !is_literal(right) && (is_literal(left) || !holds(right) && holds(left)) {
        Side::Left
    } else {
        Side::Right
    }
}

/// The read of `test`, its reading, and the type or the argument that it
/// takes, or `None`.
fn read(test: &Expr) -> Option<(Reads, &Expr, Option<&Expr>)> {
    match test {
        Expr::UnaryOp(operation) if operation.op == UnaryOp::Not => {
            Some((Reads::Not, &operation.operand, None))
        }
        Expr::Call(call) if call.arguments.keywords.is_empty() => {
            let arguments = &*call.arguments.args;
            if arguments.iter().any(Expr::is_starred_expr) {
                return None;
            }
            match (&*call.func, arguments) {
                (Expr::Name(name), [reading, kind]) if name.id.as_str() == "isinstance" => {
                    Some((Reads::Instance, reading, Some(kind)))
                }
                (Expr::Attribute(attribute), [argument]) => match attribute.attr.as_str() {
                    "startswith" => Some((Reads::Start, &attribute.value, Some(argument))),
                    "endswith" => Some((Reads::End, &attribute.value, Some(argument))),
                    _ => None,
                },
                _ => None,
            }
        }
        _ => None,
    }
}

/// Whether `expr` holds a `:=` at any depth.
fn holds_a_walrus(expr: &Expr) -> bool {
    struct Walrus(bool);
    impl<'a> Arms<'a> for Walrus {
        fn expr(&mut self, expr: &'a Expr) -> Enter {
            self.0 |= expr.is_named_expr();
            if self.0 { Enter::Nothing } else { Enter::All }
        }
    }
    let mut walrus = Walrus(false);
    walk([Node::Expr(expr)], &mut walrus);
    walrus.0
}

/// The `all()` or the `any()` that `test` is, as `shape` gives it, or `None`.
fn each<'a>(test: &'a Expr, is_input: &impl Fn(&str) -> bool) -> Option<Shape<'a>> {
    let Expr::Call(call) = test else {
        return None;
    };
    let (Expr::Name(name), [argument], []) = (
        &*call.func,
        &*call.arguments.args,
        &*call.arguments.keywords,
    ) else {
        return None;
    };
    let (function, any) = match name.id.as_str() {
        "all" => ("all", false),
        "any" => ("any", true),
        _ => return None,
    };
    let other = |shape| Some(Shape::OtherEach { function, shape });
    let generator = match argument {
        Expr::Generator(generator) => generator,
        Expr::ListComp(_) => return other("of a list, not a generator"),
        _ => return None,
    };
    match &*generator.generators {
        [one] if !one.ifs.is_empty() => other("with an if"),
        [_] if holds_a_walrus(&generator.elt) => other("with a :="),
        [one] if !one.is_async => check(&generator.elt, is_input).map(|check| Shape::Each {
            any,
            check,
            item: &generator.elt,
            target: &one.target,
            reading: &one.iter,
        }),
        [_] => None,
        [_, _] => other("with two for"),
        [_, _, _] => other("with three for"),
        _ => other("with more than three for"),
    }
}

/// The asserts at the end of `body`, in source order.
///
/// The walk starts at the last statement of `body`, and goes up. It stops at
/// the first statement that is not an assert. When that statement is a `with`,
/// the walk goes on from the end of the `with`'s body. An `async with` stops
/// the walk.
#[must_use]
pub fn ending(body: &[Stmt]) -> Vec<&StmtAssert> {
    let mut segments: Vec<Vec<&StmtAssert>> = Vec::new();
    let mut current = body;
    loop {
        let mut asserts: Vec<&StmtAssert> = current
            .iter()
            .rev()
            .map_while(|statement| match statement {
                Stmt::Assert(assert) => Some(assert),
                _ => None,
            })
            .collect();
        asserts.reverse();
        let before = current.len() - asserts.len();
        segments.push(asserts);
        match before.checked_sub(1).map(|last| &current[last]) {
            Some(Stmt::With(with)) if !with.is_async => current = &with.body,
            _ => break,
        }
    }
    segments.into_iter().rev().flatten().collect()
}

/// The blocks of `statement` that hold other statements, in source order. The
/// body of a `def` or a `class` is not one of them.
#[must_use]
pub fn blocks(statement: &Stmt) -> Vec<&[Stmt]> {
    holds(statement).map_or_else(Vec::new, |(_, blocks)| blocks)
}

/// The keyword of `statement` when it holds blocks: `if`, `try`, `with`, `for`,
/// `while` or `match`. An `async with` and an `async for` give `with` and
/// `for`.
#[must_use]
pub fn keyword(statement: &Stmt) -> Option<&'static str> {
    holds(statement).map(|(keyword, _)| keyword)
}

/// The keyword and the blocks of `statement`, when it holds blocks.
fn holds(statement: &Stmt) -> Option<(&'static str, Vec<&[Stmt]>)> {
    match statement {
        Stmt::If(branch) => Some((
            "if",
            iter::once(branch.body.as_slice())
                .chain(
                    branch
                        .elif_else_clauses
                        .iter()
                        .map(|clause| clause.body.as_slice()),
                )
                .collect(),
        )),
        Stmt::Try(attempt) => Some((
            "try",
            iter::once(attempt.body.as_slice())
                .chain(attempt.handlers.iter().map(|handler| {
                    let ExceptHandler::ExceptHandler(clause) = handler;
                    clause.body.as_slice()
                }))
                .chain([attempt.orelse.as_slice(), attempt.finalbody.as_slice()])
                .collect(),
        )),
        Stmt::With(with) => Some(("with", vec![with.body.as_slice()])),
        Stmt::For(each) => Some(("for", vec![each.body.as_slice(), each.orelse.as_slice()])),
        Stmt::While(each) => Some(("while", vec![each.body.as_slice(), each.orelse.as_slice()])),
        Stmt::Match(choice) => Some((
            "match",
            choice
                .cases
                .iter()
                .map(|case| case.body.as_slice())
                .collect(),
        )),
        _ => None,
    }
}
