use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;
use std::thread;

use purba_parsing::{Error, SyntaxError};
use pyo3::Python;
use ruff_python_ast::Stmt;
use ruff_text_size::Ranged;

const SMALL_STACK: usize = 256 * 1024;

fn module_at(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name)
}

fn write(name: &str, text: &str) -> PathBuf {
    let path = module_at(name);
    fs::write(&path, text).expect("the test writes its module");
    path
}

fn write_bytes(name: &str, bytes: &[u8]) -> PathBuf {
    let path = module_at(name);
    fs::write(&path, bytes).expect("the test writes its module");
    path
}

/// The text of the module that `bytes` holds, as parsing decodes it.
fn decoded(name: &str, bytes: &[u8]) -> String {
    match purba_parsing::parse(&write_bytes(name, bytes)) {
        Ok(module) => module.source().to_owned(),
        Err(error) => panic!("{name}: the module decodes and parses, not {error:?}"),
    }
}

/// The line of the error that refuses to decode the module that `bytes` holds.
fn undecodable(name: &str, bytes: &[u8]) -> String {
    match purba_parsing::parse(&write_bytes(name, bytes)) {
        Err(Error::Decode(error)) => error.to_string(),
        Err(error) => panic!("{name}: the decode refuses the module, not {error:?}"),
        Ok(_) => panic!("{name}: a module that its encoding cannot decode is refused"),
    }
}

fn syntax_error(name: &str, text: &str) -> SyntaxError {
    match purba_parsing::parse(&write(name, text)) {
        Err(Error::Syntax(error)) => error,
        Err(error) => panic!("{name}: ruff refuses the module, not {error:?}"),
        Ok(_) => panic!("{name}: a module with a syntax error gives an error"),
    }
}

#[test]
fn a_module_gives_its_text_and_its_tree() {
    let text = "def test_one():\n    assert 1 == 1\n";
    let module = purba_parsing::parse(&write("test_tree.py", text)).expect("the module parses");

    assert_eq!(module.source(), text, "the text is the file's text");
    let functions: Vec<&str> = module
        .syntax()
        .body
        .iter()
        .filter_map(|statement| match statement {
            Stmt::FunctionDef(function) => Some(function.name.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(functions, ["test_one"], "the tree holds the one function");
}

#[test]
fn a_missing_file_is_not_found() {
    match purba_parsing::parse(&module_at("test_missing.py")) {
        Err(Error::Read(error)) => {
            assert_eq!(error.kind(), ErrorKind::NotFound, "the error is the read's");
        }
        Err(error) => panic!("a missing file gives the read's error, not {error:?}"),
        Ok(_) => panic!("a missing file is an error"),
    }
}

#[test]
fn a_syntax_error_refuses_the_module_with_ruffs_first_error() {
    let error = syntax_error("test_broken.py", "def test_one(:\n    pass\nx = = 2\n");

    assert_eq!(
        error.message(),
        "Expected a parameter or the end of the parameter list",
        "ruff's words for the first of its errors"
    );
    assert_eq!(
        (error.start().line(), error.start().column()),
        (1, 14),
        "the error starts at the colon"
    );
    assert_eq!(
        (error.end().line(), error.end().column()),
        (1, 15),
        "the error ends after the colon"
    );
    assert_eq!(
        error.to_string(),
        "SyntaxError: Expected a parameter or the end of the parameter list",
        "the text holds no location"
    );
}

#[test]
fn a_column_counts_unicode_scalars_after_a_byte_order_mark() {
    for (name, text) in [
        ("test_scalar.py", "\u{e9} = = 1\n"),
        ("test_scalar_bom.py", "\u{feff}\u{e9} = = 1\n"),
    ] {
        let error = syntax_error(name, text);

        assert_eq!(
            (error.start().line(), error.start().column()),
            (1, 5),
            "{name}: the second = is the fifth scalar"
        );
    }
}

#[test]
fn a_byte_order_mark_is_not_part_of_the_text() {
    let text = "def test_one():\n    assert 1 == 1\n";
    let module = purba_parsing::parse(&write("test_bom.py", &format!("\u{feff}{text}")))
        .expect("the module parses");

    assert_eq!(module.source(), text, "the text starts after the mark");
}

#[test]
fn a_declaration_other_than_utf_8_decodes_the_module_with_its_codec() {
    Python::initialize();
    for (name, bytes, text) in [
        (
            "test_latin_first.py",
            &b"# -*- coding: latin-1 -*-\nx = '\xc3\xa9'\n"[..],
            "# -*- coding: latin-1 -*-\nx = '\u{c3}\u{a9}'\n",
        ),
        (
            "test_latin_after_comment.py",
            b"#!/usr/bin/env python\n# coding: latin-1\nx = '\xe9'\n",
            "#!/usr/bin/env python\n# coding: latin-1\nx = 'é'\n",
        ),
        (
            "test_latin_after_blank.py",
            b"\n# coding: latin-1\nx = '\xe9'\n",
            "\n# coding: latin-1\nx = 'é'\n",
        ),
        (
            "test_latin_vim.py",
            b"# vim: set fileencoding=latin-1 :\nx = '\xe9'\n",
            "# vim: set fileencoding=latin-1 :\nx = 'é'\n",
        ),
        (
            "test_ascii.py",
            b"# coding: ascii\nx = 'e'\n",
            "# coding: ascii\nx = 'e'\n",
        ),
        (
            "test_iso_8859_1.py",
            b"# coding: iso-8859-1\nx = '\x80'\n",
            "# coding: iso-8859-1\nx = '\u{80}'\n",
        ),
        (
            "test_cp1252.py",
            b"# coding: cp1252\nx = '\x80'\n",
            "# coding: cp1252\nx = '€'\n",
        ),
        (
            "test_euc_jp.py",
            b"# coding: euc_jp\nx = '\xc6\xfc\xcb\xdc'\n",
            "# coding: euc_jp\nx = '日本'\n",
        ),
        (
            "test_cr_blank.py",
            b"\r# coding: latin-1\rx = '\xe9'\r",
            "\r# coding: latin-1\rx = 'é'\r",
        ),
        (
            "test_cr_comment.py",
            b"#!\r# coding: latin-1\rx = '\xe9'\r",
            "#!\r# coding: latin-1\rx = 'é'\r",
        ),
        (
            "test_crlf_comment.py",
            b"#!\r\n# coding: latin-1\r\nx = '\xe9'\r\n",
            "#!\r\n# coding: latin-1\r\nx = 'é'\r\n",
        ),
        (
            "test_tab_before.py",
            b"\t# coding: latin-1\nx = '\xe9'\n",
            "\t# coding: latin-1\nx = 'é'\n",
        ),
        (
            "test_form_feed_before.py",
            b"\x0c# coding: latin-1\nx = '\xe9'\n",
            "\x0c# coding: latin-1\nx = 'é'\n",
        ),
        (
            "test_space_tab_form_feed_before.py",
            b" \t\x0c# coding: latin-1\nx = '\xe9'\n",
            " \t\x0c# coding: latin-1\nx = 'é'\n",
        ),
        (
            "test_declaration_only.py",
            b"# coding: latin-1",
            "# coding: latin-1",
        ),
    ] {
        assert_eq!(
            decoded(name, bytes),
            text,
            "{name}: the codec of the declared encoding gives the text"
        );
    }
}

#[test]
fn a_syntax_error_after_a_decode_counts_the_columns_of_the_decoded_text() {
    Python::initialize();
    let path = write_bytes("test_latin_broken.py", b"# coding: latin-1\n\xe9 = = 1\n");
    let error = match purba_parsing::parse(&path) {
        Err(Error::Syntax(error)) => error,
        Err(error) => panic!("ruff refuses the decoded module, not {error:?}"),
        Ok(_) => panic!("a decoded module with a syntax error gives an error"),
    };

    assert_eq!(
        (error.start().line(), error.start().column()),
        (2, 5),
        "the second = is the fifth scalar of line 2, as CPython counts it"
    );
}

#[test]
fn a_module_that_its_encoding_cannot_decode_is_refused_with_cpythons_words() {
    Python::initialize();
    for (name, bytes, line) in [
        (
            "test_latin_bom.py",
            &b"\xef\xbb\xbf# coding: latin-1\nx = 'e'\n"[..],
            "SyntaxError: encoding problem: latin-1 with BOM",
        ),
        (
            "test_latin_bom_line_two.py",
            b"\xef\xbb\xbf#!\n# coding: latin-1\nx = 'e'\n",
            "SyntaxError: encoding problem: latin-1 with BOM",
        ),
        (
            "test_bom_utf8.py",
            b"\xef\xbb\xbf# coding: utf8\nx = 'e'\n",
            "SyntaxError: encoding problem: utf8 with BOM",
        ),
        (
            "test_bom_u8.py",
            b"\xef\xbb\xbf# coding: u8\nx = 'e'\n",
            "SyntaxError: encoding problem: u8 with BOM",
        ),
        (
            "test_bom_cp65001.py",
            b"\xef\xbb\xbf# coding: cp65001\nx = 'e'\n",
            "SyntaxError: encoding problem: cp65001 with BOM",
        ),
        (
            "test_utf_dot_8.py",
            b"# coding: utf.8\nx = 'e'\n",
            "SyntaxError: unknown encoding: utf.8",
        ),
        (
            "test_utf_dot_8_upper.py",
            b"# coding: UTF.8\nx = 'e'\n",
            "SyntaxError: unknown encoding: UTF.8",
        ),
        (
            "test_u_dot_8.py",
            b"# coding: u.8\nx = 'e'\n",
            "SyntaxError: unknown encoding: u.8",
        ),
        (
            "test_utf8_sig.py",
            b"# coding: utf8-sig\nx = 'e'\n",
            "SyntaxError: unknown encoding: utf8-sig",
        ),
        (
            "test_cp_dot_65001.py",
            b"# coding: cp.65001\nx = 'e'\n",
            "SyntaxError: unknown encoding: cp.65001",
        ),
        (
            "test_unknown.py",
            b"# coding: foobar\nx = 'e'\n",
            "SyntaxError: unknown encoding: foobar",
        ),
        (
            "test_rot13.py",
            b"# coding: rot13\nx = 'e'\n",
            concat!(
                "SyntaxError: 'rot13' is not a text encoding; ",
                "use codecs.decode() to handle arbitrary codecs"
            ),
        ),
        (
            "test_cp1252_0x81.py",
            b"# coding: cp1252\nx = '\x81'\n",
            concat!(
                "SyntaxError: 'charmap' codec can't decode byte 0x81 in position 22: ",
                "character maps to <undefined>"
            ),
        ),
        (
            "test_ascii_0xe9.py",
            b"# coding: ascii\nx = '\xe9'\n",
            concat!(
                "SyntaxError: 'ascii' codec can't decode byte 0xe9 in position 21: ",
                "ordinal not in range(128)"
            ),
        ),
    ] {
        assert_eq!(
            undecodable(name, bytes),
            line,
            "{name}: the error gives the words of CPython's codec"
        );
    }
}

#[test]
fn an_alias_of_utf_8_that_the_tokenizer_does_not_read_gives_the_codecs_words() {
    Python::initialize();
    for (name, bytes, position) in [
        (
            "test_utf8_comment_0xe9.py",
            &b"# coding: utf8\n# ok \xe9\n"[..],
            20,
        ),
        ("test_u8_comment_0xe9.py", b"# coding: u8\n# ok \xe9\n", 18),
        (
            "test_cp65001_comment_0xe9.py",
            b"# coding: cp65001\n# ok \xe9\n",
            23,
        ),
    ] {
        assert_eq!(
            undecodable(name, bytes),
            format!(
                "SyntaxError: 'utf-8' codec can't decode byte 0xe9 in position {position}: \
                 invalid continuation byte"
            ),
            "{name}: the error gives the words of CPython's codec of UTF-8"
        );
    }
}

#[test]
fn a_byte_that_is_not_utf_8_is_refused_with_cpython_3_14_1s_words_and_its_line() {
    for (name, bytes, byte, line) in [
        ("test_no_declaration_0xff.py", &b"x = '\xff'\n"[..], "ff", 1),
        (
            "test_utf_8_0xff.py",
            b"# coding: utf-8\nx = '\xff'\n",
            "ff",
            2,
        ),
        (
            "test_utf_8_sig_0xff.py",
            b"# coding: utf-8-sig\nx = '\xff'\n",
            "ff",
            2,
        ),
        (
            "test_upper_utf_8_comment.py",
            b"# coding: UTF_8\n# ok \xe9\n",
            "e9",
            2,
        ),
        ("test_first_on_its_line.py", b"x = 1\n\xe9 = 2\n", "e9", 2),
        ("test_first_in_the_file.py", b"\xe9\n", "e9", 1),
        ("test_first_after_crlf.py", b"x = 1\r\n\xe9\r\n", "e9", 2),
        (
            "test_comment.py",
            b"# ok \xe9\ndef test_one():\n    pass\n",
            "e9",
            1,
        ),
        (
            "test_comment_line_3.py",
            b"x = 1\ny = 2\n# ok \xe9\n",
            "e9",
            3,
        ),
        ("test_comment_after_code.py", b"x = 1  # ok \xe9\n", "e9", 1),
        ("test_comment_after_cr.py", b"x = 1\r# ok \xe9\r", "e9", 2),
        (
            "test_comment_after_crlf.py",
            b"x = 1\r\n# ok \xe9\r\n",
            "e9",
            2,
        ),
        ("test_bom_comment.py", b"\xef\xbb\xbf# ok \xe9\n", "e9", 1),
        ("test_first_of_two.py", b"x = 1\n# \xe9\xe9 \xff\n", "e9", 2),
        ("test_cut_at_the_end.py", b"x = 1\n# ok \xc3", "c3", 2),
        ("test_overlong.py", b"# \xc0\x80\n", "c0", 1),
        ("test_surrogate.py", b"# \xed\xa0\x80\n", "ed", 1),
    ] {
        assert_eq!(
            undecodable(name, bytes),
            format!(
                "SyntaxError: Non-UTF-8 code starting with '\\x{byte}' on line {line}, \
                 but no encoding declared; see https://peps.python.org/pep-0263/ for details"
            ),
            "{name}: the error names the first byte that is not UTF-8 and its line, \
             in the words of CPython 3.14.1"
        );
    }
}

#[test]
fn a_utf_8_declaration_or_a_comment_that_declares_nothing_keeps_the_module() {
    for (name, text) in [
        ("test_utf_8.py", "# coding: utf-8\nx = 'é'\n"),
        ("test_utf8_upper.py", "# coding: UTF8\nx = 'é'\n"),
        ("test_utf_8_underscore.py", "# coding=utf_8\nx = 'é'\n"),
        (
            "test_utf_8_unix.py",
            "# -*- coding: utf-8-unix -*-\nx = 'é'\n",
        ),
        ("test_u8.py", "# coding: u8\nx = 'é'\n"),
        ("test_cp65001.py", "# coding: cp65001\nx = 'é'\n"),
        (
            "test_utf_8_sig_doubled.py",
            "# coding: utf__8__sig\nx = 'é'\n",
        ),
        ("test_utf_8_sig.py", "# coding: utf_8_sig\nx = 'é'\n"),
        ("test_utf8_dot_ucs2.py", "# coding: utf8.ucs2\nx = 'é'\n"),
        ("test_utf_8_doubled.py", "# coding: utf__8\nx = 'é'\n"),
        ("test_bom_utf_8.py", "\u{feff}# coding: utf-8\nx = 'é'\n"),
        (
            "test_bom_utf_8_sig.py",
            "\u{feff}# coding: utf_8_sig\nx = 'é'\n",
        ),
        (
            "test_cr_third_line.py",
            "#!\r\r# coding: latin-1\rx = 'é'\r",
        ),
        (
            "test_cr_code_first.py",
            "#a\rx = 1\n# coding: latin-1\nx = 'é'\n",
        ),
        ("test_form_feed_after.py", "# coding:\x0clatin-1\nx = 'é'\n"),
        (
            "test_after_code.py",
            "import os\n# coding: latin-1\nx = 'é'\n",
        ),
        ("test_third_line.py", "#a\n#b\n# coding: latin-1\nx = 'é'\n"),
        ("test_beside_code.py", "y = 1  # coding: latin-1\nx = 'é'\n"),
    ] {
        match purba_parsing::parse(&write(name, text)) {
            Ok(module) => assert_eq!(
                module.source(),
                text.trim_start_matches('\u{feff}'),
                "{name}: the text is the file's, after a byte order mark"
            ),
            Err(error) => panic!("{name}: the module parses, not {error:?}"),
        }
    }
}

#[test]
fn a_module_in_the_syntax_of_a_newer_or_older_python_parses() {
    for (name, text) in [
        ("test_type_param_default.py", "def f[T = int](): pass\n"),
        (
            "test_unparenthesized_except.py",
            "try:\n    pass\nexcept ValueError, TypeError:\n    pass\n",
        ),
        ("test_template_string.py", "x = t'{1}'\n"),
        ("test_lazy_import.py", "lazy import os\n"),
        (
            "test_unpacking_in_comprehension.py",
            "x = [*a for a in b]\n",
        ),
        ("test_unpacking_in_set.py", "x = {*a for a in b}\n"),
        ("test_unpacking_in_generator.py", "x = (*a for a in b)\n"),
        ("test_unpacking_in_dict.py", "x = {**a for a in b}\n"),
        (
            "test_unary_plus_pattern.py",
            "match x:\n    case +1:\n        pass\n",
        ),
        ("test_parenthesized_keyword.py", "f((a)=1)\n"),
    ] {
        if let Err(error) = purba_parsing::parse(&write(name, text)) {
            panic!("{name}: the CPython that loads the module refuses it, not parsing: {error:?}");
        }
    }
}

const COMPILER_REFUSES: &[(&str, &str)] = &[
    ("test_return_module.py", "return 1\n"),
    ("test_break_module.py", "break\n"),
    ("test_continue_in_def.py", "def f():\n    continue\n"),
    ("test_yield_module.py", "yield 1\n"),
    ("test_await_module.py", "await x\n"),
    ("test_await_in_def.py", "def f():\n    await x\n"),
    (
        "test_yield_in_listcomp.py",
        "def f():\n    return [(yield) for x in y]\n",
    ),
    (
        "test_async_with_in_def.py",
        "def f():\n    async with x: pass\n",
    ),
    (
        "test_async_comp_in_def.py",
        "def f():\n    return [x async for x in y]\n",
    ),
    (
        "test_yield_from_async.py",
        "async def f():\n    yield from x\n",
    ),
    (
        "test_return_value_async_gen.py",
        "async def f():\n    yield 1\n    return 2\n",
    ),
    ("test_nonlocal_module.py", "nonlocal x\n"),
    ("test_nonlocal_no_binding.py", "def f():\n    nonlocal x\n"),
    ("test_param_and_global.py", "def f(x):\n    global x\n"),
    (
        "test_assigned_before_global.py",
        "def f():\n    x = 1\n    global x\n",
    ),
    (
        "test_annotated_global.py",
        "def f():\n    global x\n    x: int = 1\n",
    ),
    (
        "test_import_star_in_def.py",
        "def f():\n    from os import *\n",
    ),
    ("test_duplicate_argument.py", "def f(a, a): pass\n"),
    ("test_keyword_repeated.py", "f(a=1, a=2)\n"),
    ("test_duplicate_type_param.py", "def f[T, T](): pass\n"),
    ("test_walrus_rebind_iter.py", "[i := 0 for i in range(3)]\n"),
    ("test_walrus_in_iterable.py", "[i for i in (y := [1])]\n"),
    (
        "test_walrus_class_comp.py",
        "class C:\n    x = [(y := i) for i in z]\n",
    ),
    ("test_walrus_type_alias.py", "type A = (x := int)\n"),
    (
        "test_walrus_typevar_bound.py",
        "def f[T: (x := int)](): pass\n",
    ),
    (
        "test_walrus_generic_base.py",
        "class C[T]((x := object)): pass\n",
    ),
    ("test_debug_assign.py", "__debug__ = 1\n"),
    ("test_debug_param.py", "def f(__debug__): pass\n"),
    ("test_debug_import_as.py", "import os as __debug__\n"),
    ("test_debug_keyword.py", "f(__debug__=1)\n"),
    ("test_star_single_target.py", "*a = b\n"),
    ("test_star_two_in_target.py", "a, *b, *c = d\n"),
    ("test_star_value.py", "x = *a\n"),
    ("test_star_in_fstring.py", "x = f\"{*a}\"\n"),
    (
        "test_future_late_import.py",
        "import os\nfrom __future__ import annotations\n",
    ),
    (
        "test_future_after_bytes_doc.py",
        "b\"doc\"\nfrom __future__ import annotations\n",
    ),
    ("test_future_unknown.py", "from __future__ import nope\n"),
    ("test_future_braces.py", "from __future__ import braces\n"),
    (
        "test_case_irrefutable_first.py",
        "match x:\n    case y:\n        pass\n    case 1:\n        pass\n",
    ),
    (
        "test_case_name_twice.py",
        "match x:\n    case [a, a]:\n        pass\n",
    ),
    (
        "test_case_or_binds_differ.py",
        "match x:\n    case [a] | (b,):\n        pass\n",
    ),
    (
        "test_case_duplicate_key.py",
        "match x:\n    case {1: a, 1: b}:\n        pass\n",
    ),
    (
        "test_case_attr_repeated.py",
        "match x:\n    case C(a=1, a=2):\n        pass\n",
    ),
    (
        "test_case_two_stars.py",
        "match x:\n    case [*a, *b]:\n        pass\n",
    ),
    (
        "test_case_fstring.py",
        "match x:\n    case f'x':\n        pass\n",
    ),
    (
        "test_bare_except_not_last.py",
        "try:\n    pass\nexcept:\n    pass\nexcept E:\n    pass\n",
    ),
    (
        "test_break_in_except_star.py",
        "for i in x:\n    try:\n        pass\n    except* E:\n        break\n",
    ),
    (
        "test_continue_in_except_star.py",
        "for i in x:\n    try:\n        pass\n    except* E:\n        continue\n",
    ),
    (
        "test_return_in_except_star.py",
        "def f():\n    try:\n        pass\n    except* E:\n        return\n",
    ),
];

#[test]
fn a_module_that_cpythons_compiler_refuses_parses() {
    for &(name, text) in COMPILER_REFUSES {
        if let Err(error) = purba_parsing::parse(&write(name, text)) {
            panic!("{name}: the CPython that loads the module refuses it, not parsing: {error:?}");
        }
    }
}

#[test]
fn match_as_a_name_after_a_semicolon_and_a_bare_raise_before_one_parse() {
    let refused: Vec<String> = [
        (
            "test_match_after_semicolon.py",
            "m = 1; match = 2\ndef test_one():\n    assert m == 1\n",
        ),
        (
            "test_raise_before_semicolon.py",
            concat!(
                "def reraise():\n",
                "    try:\n",
                "        raise ValueError\n",
                "    except ValueError:\n",
                "        raise;\n",
                "def test_one():\n",
                "    assert 1 == 1\n",
            ),
        ),
    ]
    .into_iter()
    .filter_map(|(name, text)| {
        purba_parsing::parse(&write(name, text))
            .err()
            .map(|error| format!("{name}: {error:?}"))
    })
    .collect();

    assert!(
        refused.is_empty(),
        "each supported CPython runs each module, so parsing passes it: {refused:#?}"
    );
}

#[test]
fn a_tab_that_ruff_counts_to_two_columns_refuses_a_module_that_cpython_runs() {
    let error = syntax_error(
        "test_tab_width.py",
        "x = 1\nif x:\n \t \tpass\n  \t\tpass\ndef test_one():\n    assert x == 1\n",
    );

    assert_eq!(
        error.message(),
        "unindent does not match any outer indentation level",
        "ruff's words for a line whose columns and characters disagree"
    );
    assert_eq!(
        error.start().line(),
        4,
        "ruff counts line 3 to 4 columns and line 4 to 6, each of 4 characters"
    );
}

#[test]
fn a_module_that_indents_with_tabs_that_ruff_and_cpython_count_alike_parses() {
    let name = "test_tabs_agree.py";
    if let Err(error) =
        purba_parsing::parse(&write(name, "x = 1\nif x:\n\tif x:\n\t\ty = 1\n\tz = 2\n"))
    {
        panic!(
            "{name}: each supported CPython runs the module, so parsing passes it, not {error:?}"
        );
    }
}

#[test]
fn a_module_that_nests_deeper_than_its_stack_frees_its_tree() {
    for (name, text) in [
        (
            "test_deep_power.py",
            format!("x = {}1\n", "a ** -".repeat(20_000)),
        ),
        (
            "test_deep_subscript.py",
            format!("x = y{}\n", "[0]".repeat(20_000)),
        ),
    ] {
        let path = write(name, &text);
        let freed = thread::Builder::new()
            .name(name.to_owned())
            .stack_size(SMALL_STACK)
            .spawn(move || {
                let module = purba_parsing::parse(&path).expect("the module parses");
                drop(module);
            })
            .expect("the thread starts")
            .join();
        assert!(freed.is_ok(), "{name}: the tree is freed");
    }
}

#[test]
fn a_module_that_nests_deeper_than_its_stack_and_does_not_parse_frees_its_tree() {
    let name = "test_deep_broken.py";
    let path = write(
        name,
        &format!("x = {}1\ndef test_one(:\n", "a ** -".repeat(20_000)),
    );
    let refused = thread::Builder::new()
        .name(name.to_owned())
        .stack_size(SMALL_STACK)
        .spawn(move || matches!(purba_parsing::parse(&path), Err(Error::Syntax(_))))
        .expect("the thread starts")
        .join();
    assert_eq!(
        refused.ok(),
        Some(true),
        "{name}: the parse gives the syntax error, and frees the tree"
    );
}

/// The words, the start and the end of a syntax error, each place as a line
/// and a column.
type Refusal = (String, (usize, usize), (usize, usize));

/// The error that parsing gives for the module that `text` holds, on a thread
/// with a small stack. `None` when the module parses.
fn refused_on_a_small_stack(name: &str, text: &str) -> Option<Refusal> {
    let path = write(name, text);
    thread::Builder::new()
        .name(name.to_owned())
        .stack_size(SMALL_STACK)
        .spawn(move || match purba_parsing::parse(&path) {
            Ok(_) => None,
            Err(Error::Syntax(error)) => Some((
                error.message().to_owned(),
                (error.start().line(), error.start().column()),
                (error.end().line(), error.end().column()),
            )),
            Err(Error::Overflow(error)) => Some((
                error.to_string(),
                (error.start().line(), error.start().column()),
                (error.end().line(), error.end().column()),
            )),
            Err(error) => {
                panic!("the parse gives a syntax error, an overflow or a module, not {error:?}")
            }
        })
        .expect("the thread starts")
        .join()
        .expect("the parse returns on a small stack")
}

/// The error of a bracket at `line` and `column`.
//
// Each start in a test below is where CPython 3.12.14, 3.13.13, 3.14.4 and
// 3.14.7t start the same error. CPython ends the error where it starts.
fn too_many(line: usize, column: usize) -> Option<Refusal> {
    Some((
        "too many nested parentheses".to_owned(),
        (line, column),
        (line, column + 1),
    ))
}

// CPython's tokenizer refuses a bracket opened inside 200 others.
// https://github.com/python/cpython/blob/v3.14.4/Parser/lexer/state.h#L7
// https://github.com/python/cpython/blob/v3.14.4/Parser/lexer/lexer.c#L1305-L1306
#[test]
fn a_bracket_opened_inside_200_others_refuses_the_module_with_cpythons_words_and_place() {
    for (open, close) in [("(", ")"), ("[", "]"), ("{", "}")] {
        for (depth, refused) in [(200, None), (201, too_many(1, 205))] {
            let text = format!("y = {}1{}\n", open.repeat(depth), close.repeat(depth));
            assert_eq!(
                refused_on_a_small_stack("test_nested.py", &text),
                refused,
                "{depth} of {open}"
            );
        }
    }
    for (name, text, refused) in [
        (
            "the brace of an f-string counts, 200",
            format!("x = f\"{{{}1{}}}\"\n", "(".repeat(199), ")".repeat(199)),
            None,
        ),
        (
            "the brace of an f-string counts, 201",
            format!("x = f\"{{{}1{}}}\"\n", "(".repeat(200), ")".repeat(200)),
            too_many(1, 207),
        ),
        (
            "a later line",
            format!("x = 1\ny = {}1{}\n", "(".repeat(201), ")".repeat(201)),
            too_many(2, 205),
        ),
        (
            "after a line that quotes brackets",
            format!(
                "s = \"{}\"\ny = {}1{}\n",
                "(".repeat(300),
                "(".repeat(201),
                ")".repeat(201)
            ),
            too_many(2, 205),
        ),
        (
            "a column after a character of two bytes",
            format!("s = 'é'; y = {}1{}\n", "[".repeat(201), "]".repeat(201)),
            too_many(1, 214),
        ),
        (
            "after an earlier syntax error",
            format!(
                "def f(:\n    pass\ny = {}1{}\n",
                "(".repeat(201),
                ")".repeat(201)
            ),
            too_many(3, 204),
        ),
    ] {
        assert_eq!(
            refused_on_a_small_stack("test_nested.py", &text),
            refused,
            "{name}"
        );
    }
}

#[test]
fn an_assignment_target_that_nests_deeper_than_its_stack_is_refused() {
    let tuple = format!("{}x{}", "(".repeat(50_000), ",)".repeat(50_000));
    let list = format!("{}x{}", "[".repeat(50_000), "]".repeat(50_000));
    for (name, line, refused) in [
        (
            "test_deep_tuple.py",
            format!("{tuple} = 1"),
            too_many(2, 205),
        ),
        ("test_deep_list.py", format!("{list} = 1"), too_many(2, 205)),
        (
            "test_deep_for.py",
            format!("for {tuple} in []: pass"),
            too_many(2, 209),
        ),
    ] {
        let text = format!("def test_deep():\n    {line}\n    assert 1 == 1\n");
        assert_eq!(refused_on_a_small_stack(name, &text), refused, "{name}");
    }
}

#[test]
fn the_first_of_a_chain_and_a_bracket_refuses_the_module() {
    for (name, text, refused) in [
        (
            "test_deep_both.py",
            format!(
                "y = {}1\n{}x{} = 1\n",
                "-".repeat(50_000),
                "(".repeat(50_000),
                ",)".repeat(50_000)
            ),
            overflowed(1, 6004, 6005),
        ),
        (
            "test_chain_after_brackets.py",
            format!(
                "y = {}1{}\nz = {}x\n",
                "(".repeat(201),
                ")".repeat(201),
                "-".repeat(6_000)
            ),
            too_many(1, 205),
        ),
    ] {
        assert_eq!(refused_on_a_small_stack(name, &text), refused, "{name}");
    }
}

/// The error of the operator that makes a chain 6,000 long, from `start` to
/// `end` on `line`.
fn overflowed(line: usize, start: usize, end: usize) -> Option<Refusal> {
    Some((
        "MemoryError: Parser stack overflowed - Python source too complex to parse".to_owned(),
        (line, start),
        (line, end),
    ))
}

#[test]
fn a_chain_of_6000_operators_refuses_the_module() {
    for (name, chain, refused) in [
        ("test_chain_minus_5999.py", "-".repeat(5_999), None),
        (
            "test_chain_minus_6000.py",
            "-".repeat(6_000),
            overflowed(1, 6004, 6005),
        ),
        (
            "test_chain_plus_6000.py",
            "+".repeat(6_000),
            overflowed(1, 6004, 6005),
        ),
        (
            "test_chain_tilde_6000.py",
            "~".repeat(6_000),
            overflowed(1, 6004, 6005),
        ),
        ("test_chain_not_5999.py", "not ".repeat(5_999), None),
        (
            "test_chain_not_6000.py",
            "not ".repeat(6_000),
            overflowed(1, 24_001, 24_004),
        ),
        (
            "test_chain_not_minus.py",
            format!("{}{}", "not ".repeat(3_000), "-".repeat(3_000)),
            overflowed(1, 15_004, 15_005),
        ),
        ("test_chain_mixed_5999.py", "+-~".repeat(1_999) + "+-", None),
        (
            "test_chain_mixed_6000.py",
            "+-~".repeat(2_000),
            overflowed(1, 6004, 6005),
        ),
        (
            "test_chain_star_5999.py",
            format!("[*{}", "-".repeat(5_998)),
            None,
        ),
        (
            "test_chain_star_6000.py",
            format!("[*{}", "-".repeat(5_999)),
            overflowed(1, 6005, 6006),
        ),
        (
            "test_chain_binary_minus.py",
            format!("a - {}", "-".repeat(5_999)),
            overflowed(1, 6007, 6008),
        ),
        (
            "test_chain_binary_star.py",
            format!("a * {}", "-".repeat(5_999)),
            overflowed(1, 6007, 6008),
        ),
    ] {
        let close = if chain.starts_with('[') { "]" } else { "" };
        let text = format!("y = {chain}x{close}\n");
        assert_eq!(refused_on_a_small_stack(name, &text), refused, "{name}");
    }
}

#[test]
fn a_chain_through_brackets_counts_each_part() {
    let chains = |open: &str, last: usize| {
        format!(
            "{}{}",
            format!("{}{open}", "-".repeat(1_000)).repeat(5),
            "-".repeat(last)
        )
    };
    for (name, text, refused) in [
        (
            "test_chain_paren_5999.py",
            format!("y = {}x{}\n", chains("(", 999), ")".repeat(5)),
            None,
        ),
        (
            "test_chain_paren_6000.py",
            format!("y = {}x{}\n", chains("(", 1_000), ")".repeat(5)),
            overflowed(1, 6009, 6010),
        ),
        (
            "test_chain_square_6000.py",
            format!("y = {}x{}\n", chains("[", 1_000), "]".repeat(5)),
            overflowed(1, 6009, 6010),
        ),
        (
            "test_chain_curly_6000.py",
            format!("y = {}x{}\n", chains("{", 1_000), "}".repeat(5)),
            overflowed(1, 6009, 6010),
        ),
        (
            "test_chain_200_brackets.py",
            format!(
                "y = {}{}x{}\n",
                "-(".repeat(200),
                "-".repeat(5_800),
                ")".repeat(200)
            ),
            overflowed(1, 6204, 6205),
        ),
        (
            "test_chain_kept_past_a_name.py",
            format!("y = {}(a, {}b)\n", "-".repeat(3_000), "-".repeat(3_000)),
            overflowed(1, 6008, 6009),
        ),
        (
            "test_chain_ended_by_a_name.py",
            format!("y = {}a - {}b\n", "-".repeat(3_000), "-".repeat(3_000)),
            None,
        ),
        (
            "test_chain_ended_by_a_closer.py",
            format!("y = {}(x){}x\n", "-".repeat(3_000), "-".repeat(3_000)),
            None,
        ),
    ] {
        assert_eq!(refused_on_a_small_stack(name, &text), refused, "{name}");
    }
}

#[test]
fn a_chain_split_by_a_comment_or_a_line_break_counts() {
    for (name, text) in [
        (
            "test_chain_line_breaks.py",
            format!("y = ({}x)\n", "-\n".repeat(6_000)),
        ),
        (
            "test_chain_comments.py",
            format!("y = ({}x)\n", "- # c\n".repeat(6_000)),
        ),
        (
            "test_chain_backslashes.py",
            format!("y = {}x\n", "-\\\n".repeat(6_000)),
        ),
    ] {
        assert_eq!(
            refused_on_a_small_stack(name, &text),
            overflowed(6_000, 1, 2),
            "{name}"
        );
    }
}

#[test]
fn a_chain_ends_at_the_end_of_a_line_outside_brackets() {
    let name = "test_chain_two_lines.py";
    let text = format!("y = {}\n{}x\n", "-".repeat(3_000), "-".repeat(3_000));
    assert_eq!(
        refused_on_a_small_stack(name, &text),
        Some(("Expected an expression".to_owned(), (1, 3005), (2, 1))),
        "{name}: ruff's error, and no overflow"
    );
}

#[test]
fn a_chain_in_a_field_or_a_lambda_counts_and_one_in_a_string_or_a_comment_does_not() {
    for (name, text, refused) in [
        (
            "test_chain_field.py",
            format!("y = f\"{{{}x}}\"\n", "-".repeat(6_000)),
            overflowed(1, 6007, 6008),
        ),
        (
            "test_chain_lambda.py",
            format!("y = lambda: {}x\n", "-".repeat(6_000)),
            overflowed(1, 6012, 6013),
        ),
        (
            "test_chain_string.py",
            format!("s = \"{}\"\n", "-".repeat(6_000)),
            None,
        ),
        (
            "test_chain_comment.py",
            format!("x = 1  # {}\n", "-".repeat(6_000)),
            None,
        ),
    ] {
        assert_eq!(refused_on_a_small_stack(name, &text), refused, "{name}");
    }
}

#[test]
fn a_target_or_a_subscripted_value_that_chains_deep_is_refused() {
    let joined = format!(
        "{}x{}",
        format!("{}(", "-".repeat(5_999)).repeat(199),
        ")".repeat(199)
    );
    for (name, line, refused) in [
        (
            "test_chain_target_minus.py",
            format!("{}x = 1", "-".repeat(200_000)),
            overflowed(2, 6004, 6005),
        ),
        (
            "test_chain_target_not.py",
            format!("{}x = 1", "not ".repeat(200_000)),
            overflowed(2, 24_001, 24_004),
        ),
        (
            "test_chain_target_star.py",
            format!("{}x = 1", "* ".repeat(50_000)),
            overflowed(2, 12_003, 12_004),
        ),
        (
            "test_chain_subscripted_value.py",
            format!("y = ({}x)[0]", "-".repeat(200_000)),
            overflowed(2, 6009, 6010),
        ),
        (
            "test_chain_target_joined.py",
            format!("{joined} = 1"),
            overflowed(2, 6005, 6006),
        ),
    ] {
        let text = format!("def test_deep():\n    {line}\n    assert 1 == 1\n");
        assert_eq!(refused_on_a_small_stack(name, &text), refused, "{name}");
    }
}

#[test]
fn a_bracket_in_a_string_or_a_comment_is_not_counted() {
    let name = "test_quoted.py";
    let text = format!("s = \"{}\"  # {}\n", "(".repeat(300), "[".repeat(300));
    assert_eq!(
        refused_on_a_small_stack(name, &text),
        None,
        "{name}: the module parses"
    );
}

#[test]
fn a_closer_with_no_opener_gives_ruffs_error() {
    let name = "test_stray.py";
    assert_eq!(
        refused_on_a_small_stack(name, "x = 1)\n"),
        Some(("Expected a statement".to_owned(), (1, 6), (1, 7))),
        "{name}: ruff's error, and no count below 0"
    );
}

#[test]
fn an_assert_with_no_value_or_a_starred_value_gives_ruffs_message() {
    for (name, text, message) in [
        (
            "test_bare.py",
            "def test_a():\n    assert\n",
            "Expected an expression",
        ),
        (
            "test_star.py",
            "def test_a():\n    x = [1]\n    assert *x\n",
            "Starred expression cannot be used here",
        ),
        (
            "test_dstar.py",
            "def test_a():\n    x = {\"value\": 1}\n    assert **x\n",
            "Expected an expression",
        ),
        ("test_eof.py", "x = (\n", "unexpected EOF while parsing"),
    ] {
        assert_eq!(
            syntax_error(name, text).message(),
            message,
            "{name}: ruff's words for its first error"
        );
    }
}

/// The text of each assert at the end of the module's first `def`, as `ending`
/// gives them.
fn ending_of(name: &str, text: &str) -> Vec<String> {
    let module = purba_parsing::parse(&write(name, text)).expect("the module parses");
    let Some(Stmt::FunctionDef(function)) = module.syntax().body.first() else {
        panic!("{name}: the module starts with a def");
    };
    purba_parsing::ending(&function.body)
        .into_iter()
        .map(|assert| module.source()[assert.range()].to_owned())
        .collect()
}

#[test]
fn the_ending_is_the_asserts_at_the_end_of_a_body() {
    let text = concat!(
        "def test_a():\n",
        "    x = 1\n",
        "    assert x == 2\n",
        "    y = 3\n",
        "    assert x == 1\n",
        "    assert y == 3\n",
    );

    assert_eq!(
        ending_of("test_end.py", text),
        ["assert x == 1", "assert y == 3"],
        "the asserts after the last other statement, in source order"
    );
}

#[test]
fn the_asserts_at_the_end_of_a_with_before_them_come_first() {
    let nested = concat!(
        "def test_a():\n",
        "    with open('a') as a:\n",
        "        with open('b') as b:\n",
        "            assert a == 1\n",
        "        assert b == 2\n",
        "    assert a == 3\n",
    );
    let awaited =
        "async def test_b():\n    async with c as d:\n        assert d == 1\n    assert d == 2\n";

    assert_eq!(
        ending_of("test_with.py", nested),
        ["assert a == 1", "assert b == 2", "assert a == 3"],
        "the walk enters each with just before the asserts, at two depths"
    );
    assert_eq!(
        ending_of("test_async_with.py", awaited),
        ["assert d == 1", "assert d == 2"],
        "the walk enters an async with as it enters a with"
    );
}

#[test]
fn a_with_that_a_statement_keeps_from_the_asserts_is_not_entered() {
    let apart = concat!(
        "def test_c():\n",
        "    with open('c') as c:\n",
        "        assert c == 1\n",
        "    x = 2\n",
        "    assert x == 2\n",
    );

    assert_eq!(
        ending_of("test_with_apart.py", apart),
        ["assert x == 2"],
        "the walk enters only a with just before the asserts"
    );
}

#[test]
fn a_tuple_assert_at_the_end_counts_like_any_other_assert() {
    let text = "def test_a():\n    x = 1\n    assert x == 1\n    assert (x, 1)\n";

    assert_eq!(
        ending_of("test_tuple_end.py", text),
        ["assert x == 1", "assert (x, 1)"],
        "the walk takes a tuple assert, and goes on above it"
    );
}

#[test]
fn the_blocks_of_a_statement_are_the_bodies_it_holds_in_source_order() {
    let text = concat!(
        "if a:\n    x = 1\nelif b:\n    x = 2\nelse:\n    x = 3\n",
        "for i in c:\n    x = 4\nelse:\n    x = 5\n",
        "while d:\n    x = 6\nelse:\n    x = 7\n",
        "with e:\n    x = 8\n",
        "try:\n    x = 9\nexcept E:\n    x = 10\nexcept F:\n    x = 11\n",
        "else:\n    x = 12\nfinally:\n    x = 13\n",
        "match f:\n    case 1:\n        x = 14\n    case _:\n        x = 15\n",
        "def g():\n    x = 16\n",
        "class H:\n    x = 17\n",
        "x = 18\n",
    );
    let module = purba_parsing::parse(&write("test_blocks.py", text)).expect("the module parses");

    let firsts: Vec<Vec<&str>> = module
        .syntax()
        .body
        .iter()
        .map(|statement| {
            purba_parsing::blocks(statement)
                .into_iter()
                .map(|block| &module.source()[block[0].range()])
                .collect()
        })
        .collect();

    assert_eq!(
        firsts,
        [
            vec!["x = 1", "x = 2", "x = 3"],
            vec!["x = 4", "x = 5"],
            vec!["x = 6", "x = 7"],
            vec!["x = 8"],
            vec!["x = 9", "x = 10", "x = 11", "x = 12", "x = 13"],
            vec!["x = 14", "x = 15"],
            vec![],
            vec![],
            vec![],
        ],
        "each block of if, for, while, with, try with two handlers, and match, in source order; \
         a def, a class and a simple statement hold none"
    );
}

#[test]
fn the_keyword_of_a_statement_names_the_statements_that_hold_blocks() {
    let text = concat!(
        "if a:\n    x = 1\n",
        "for i in c:\n    x = 2\n",
        "while d:\n    x = 3\n",
        "with e:\n    x = 4\n",
        "try:\n    x = 5\nexcept E:\n    x = 6\n",
        "match f:\n    case _:\n        x = 7\n",
        "def g():\n    x = 8\n",
        "class H:\n    x = 9\n",
        "x = 10\n",
        "async def k():\n",
        "    async with e:\n        x = 11\n",
        "    async for i in c:\n        x = 12\n",
    );
    let module = purba_parsing::parse(&write("test_keywords.py", text)).expect("the module parses");
    let body = &module.syntax().body;
    let Some(Stmt::FunctionDef(last)) = body.last() else {
        panic!("the last statement of the module is the async def");
    };
    let statements: Vec<&Stmt> = body.iter().chain(&last.body).collect();

    let keywords: Vec<Option<&str>> = statements
        .iter()
        .map(|statement| purba_parsing::keyword(statement))
        .collect();
    assert_eq!(
        keywords,
        [
            Some("if"),
            Some("for"),
            Some("while"),
            Some("with"),
            Some("try"),
            Some("match"),
            None,
            None,
            None,
            None,
            Some("with"),
            Some("for"),
        ],
        "if, for, while, with, try and match each give their keyword, and an async with and an \
         async for give with and for; a def, a class, an async def and a simple statement give none"
    );
    for statement in statements {
        assert_eq!(
            purba_parsing::keyword(statement).is_some(),
            !purba_parsing::blocks(statement).is_empty(),
            "a statement has a keyword exactly when it holds blocks: {}",
            &module.source()[statement.range()]
        );
    }
}

/// What `shape` names in the test of each assert of `text`, as text: the kind
/// of shape, and the text of each part that it hands back.
fn shapes_of(name: &str, text: &str) -> Vec<String> {
    use purba_parsing::{Check, Shape};
    let module = purba_parsing::parse(&write(name, text)).expect("the module parses");
    let part = |expr: &dyn Ranged| module.source()[expr.range()].to_owned();
    let check = |check: Check<'_>| match check {
        Check::Compare {
            op, left, right, ..
        } => {
            format!("compare {} {} {}", part(left), op.as_str(), part(right))
        }
        Check::Read {
            read,
            reading,
            other,
        } => format!(
            "read {read:?} {} {}",
            part(reading),
            other.map_or_else(|| "-".to_owned(), |other| part(other))
        ),
    };
    module
        .syntax()
        .body
        .iter()
        .map(|statement| {
            let Stmt::Assert(assert) = statement else {
                panic!("{name}: each statement is an assert");
            };
            match purba_parsing::shape(&assert.test, |_| false, |_| false) {
                Shape::Check(one) => check(one),
                Shape::Each {
                    any,
                    check: one,
                    item,
                    target,
                    reading,
                } => format!(
                    "each any={any} [{}] item {} for {} in {}",
                    check(one),
                    part(item),
                    part(target),
                    part(reading)
                ),
                Shape::OtherEach { function, shape } => format!("other {function} {shape}"),
                Shape::Other => "no check".to_owned(),
            }
        })
        .collect()
}

#[test]
fn the_shape_of_a_test_names_its_check_or_why_it_has_none() {
    let text = concat!(
        "assert x == 1\n",
        "assert not x\n",
        "assert isinstance(x, int)\n",
        "assert x.startswith('a')\n",
        "assert x.endswith('z')\n",
        "assert all(v > 0 for v in xs)\n",
        "assert any(v.startswith('a') for v in xs)\n",
        "assert all(v for v in xs if v)\n",
        "assert any(await f(v) == 1 for v in xs)\n",
        "assert all(v == 1 for v in await f())\n",
        "assert any([v == 1 for v in xs])\n",
        "assert all(f(v) for v in xs)\n",
        "assert 0 < x < 2\n",
        "assert isinstance(x, int, y)\n",
        "assert x\n",
        "assert all(v > 0 async for v in xs)\n",
        "assert isinstance(*xs)\n",
        "assert isinstance(*xs, int)\n",
    );

    assert_eq!(
        shapes_of("test_shapes.py", text),
        [
            "compare x == 1",
            "read Not x -",
            "read Instance x int",
            "read Start x 'a'",
            "read End x 'z'",
            "each any=false [compare v > 0] item v > 0 for v in xs",
            "each any=true [read Start v 'a'] item v.startswith('a') for v in xs",
            "other all with an if",
            "other any with an await",
            "each any=false [compare v == 1] item v == 1 for v in await f()",
            "other any of a list, not a generator",
            "no check",
            "no check",
            "no check",
            "no check",
            "no check",
            "no check",
            "no check",
        ],
        "a comparison by one operator and each of the four reads are one check; an all() or an \
         any() of one check hands it back; another all() or any() names its shape; an all() of \
         an async generator, a read with a starred argument and any other test is no check"
    );
}

#[test]
fn the_expected_side_is_a_literal_then_a_side_of_literals_and_inputs_then_the_right() {
    use purba_parsing::{Check, Shape, Side};
    let text = concat!(
        "assert x == 1\n",
        "assert 1 == x\n",
        "assert 1 == 2\n",
        "assert x == y\n",
        "assert -1 < x\n",
        "assert x in [1, (2, 'a')]\n",
        "assert f'{x}' == y\n",
        "assert all(v > 0 for v in xs)\n",
        "assert all(0 < v for v in xs)\n",
        "assert x == n\n",
        "assert n == x\n",
        "assert [n] == [m]\n",
        "assert n == f()\n",
        "assert 'a' == n\n",
        "assert n == 'a'\n",
        "assert [n + 1] == x\n",
        "assert all(n == v for v in xs)\n",
    );
    let module = purba_parsing::parse(&write("test_expected.py", text)).expect("the module parses");

    let sides: Vec<Side> = module
        .syntax()
        .body
        .iter()
        .map(|statement| {
            let Stmt::Assert(assert) = statement else {
                panic!("each statement is an assert");
            };
            match purba_parsing::shape(&assert.test, |name| matches!(name, "n" | "m"), |_| false) {
                Shape::Check(Check::Compare { expected, .. })
                | Shape::Each {
                    check: Check::Compare { expected, .. },
                    ..
                } => expected,
                other => panic!("each assert is one comparison, not {other:?}"),
            }
        })
        .collect();

    assert_eq!(
        sides,
        [
            Side::Right,
            Side::Left,
            Side::Right,
            Side::Right,
            Side::Left,
            Side::Right,
            Side::Right,
            Side::Right,
            Side::Left,
            Side::Right,
            Side::Left,
            Side::Right,
            Side::Left,
            Side::Left,
            Side::Right,
            Side::Right,
            Side::Left,
        ],
        "the side that is a literal is expected, the right when both are; else the side that \
         holds only literals and inputs, the right when both do; else the right. A sign on a \
         number and a list of tuples are literals, an f-string with a placeholder is not, an \
         input under an operator makes no literal, and the check of each item of an all() \
         names its side too, on either side"
    );
}

/// The right side of each assert of `module`, each one comparison.
fn right_sides(module: &purba_parsing::Module) -> Vec<&ruff_python_ast::Expr> {
    use purba_parsing::{Check, Shape};
    module
        .syntax()
        .body
        .iter()
        .map(|statement| {
            let Stmt::Assert(assert) = statement else {
                panic!("each statement is an assert");
            };
            let Shape::Check(Check::Compare { right, .. }) =
                purba_parsing::shape(&assert.test, |_| false, |_| false)
            else {
                panic!("each assert is one comparison");
            };
            right
        })
        .collect()
}

#[test]
fn an_input_stands_alone_or_as_an_item_a_key_or_a_value_of_an_expected_value() {
    let text = concat!(
        "assert x == name\n",
        "assert x == [name]\n",
        "assert x == (name,)\n",
        "assert x == {name}\n",
        "assert x == {name: 1}\n",
        "assert x == {'a': [name]}\n",
        "assert x == {**name}\n",
        "assert x == [name, other, name]\n",
        "assert x == [1, (2, 'a')]\n",
        "assert x == [*name]\n",
        "assert x == [name + '!']\n",
        "assert x == -name\n",
        "assert x == f'{name}'\n",
        "assert x == [y]\n",
    );
    let module =
        purba_parsing::parse(&write("test_inputs_of.py", text)).expect("the module parses");

    let inputs: Vec<Option<Vec<&str>>> = right_sides(&module)
        .into_iter()
        .map(|right| {
            purba_parsing::inputs_of(right, |name| name == "name" || name == "other", |_| false)
        })
        .collect();

    assert_eq!(
        inputs,
        [
            Some(vec!["name"]),
            Some(vec!["name"]),
            Some(vec!["name"]),
            Some(vec!["name"]),
            Some(vec!["name"]),
            Some(vec!["name"]),
            Some(vec!["name"]),
            Some(vec!["name", "other"]),
            Some(Vec::new()),
            None,
            None,
            None,
            None,
            None,
        ],
        "an input alone, as an item, a key or a value at any depth, or after ** gives its name \
         once, in source order, and a literal gives none; an input after *, under an operator \
         or in an f-string, and a name that is no input, make no expected value"
    );
}

#[test]
fn a_dict_that_spreads_a_literal_dict_is_a_literal() {
    let text = "assert x == {**{'a': 1}}\nassert x == {**y}\n";
    let module = purba_parsing::parse(&write("test_spread.py", text)).expect("the module parses");

    let literals: Vec<bool> = right_sides(&module)
        .into_iter()
        .map(purba_parsing::is_literal)
        .collect();

    assert_eq!(
        literals,
        [true, false],
        "the value after ** is read as any value of a dict: a literal dict is a literal, and \
         a name is not"
    );
}

#[test]
fn the_type_of_isinstance_is_a_class_by_its_name_or_an_input() {
    let text = concat!(
        "assert isinstance(x, Order)\n",
        "assert isinstance(x, app.Order)\n",
        "assert isinstance(x, (int, float))\n",
        "assert isinstance(x, int | None)\n",
        "assert isinstance(x, kind)\n",
        "assert isinstance(x, (kind, str))\n",
        "assert isinstance(x, int | kind)\n",
        "assert isinstance(x, type(other))\n",
        "assert isinstance(x, kind.__base__)\n",
        "assert isinstance(x, 5)\n",
        "assert isinstance(x, None)\n",
        "assert isinstance(x, Order if colors else int)\n",
        "assert isinstance(x, local)\n",
        "assert isinstance(x, local.Order)\n",
        "assert isinstance(x, (int, type(other)))\n",
        "assert isinstance(x, ())\n",
        "assert isinstance(x, (kind, other_kind, kind))\n",
        "assert isinstance(x, (type(a), type(b)))\n",
        "assert isinstance(x, (int, None))\n",
        "assert isinstance(x, int | str | None)\n",
        "assert isinstance(x, ((int, str), float))\n",
        "assert isinstance(x, int | (str, bytes))\n",
        "assert isinstance(x, (int | None, str))\n",
        "assert isinstance(x, int + str)\n",
    );
    let module =
        purba_parsing::parse(&write("test_class_inputs.py", text)).expect("the module parses");

    let judged: Vec<Result<Vec<&str>, &str>> = module
        .syntax()
        .body
        .iter()
        .map(|statement| {
            let Stmt::Assert(assert) = statement else {
                panic!("each statement is an assert");
            };
            let purba_parsing::Shape::Check(purba_parsing::Check::Read {
                other: Some(kind), ..
            }) = purba_parsing::shape(&assert.test, |_| false, |_| false)
            else {
                panic!("each assert is one isinstance");
            };
            purba_parsing::class_inputs(
                kind,
                |name| name == "kind" || name == "other_kind",
                |name| name == "kind" || name == "other_kind" || name == "local",
            )
            .map_err(|part| &module.source()[part.range()])
        })
        .collect();

    assert_eq!(
        judged,
        [
            Ok(Vec::new()),
            Ok(Vec::new()),
            Ok(Vec::new()),
            Ok(Vec::new()),
            Ok(vec!["kind"]),
            Ok(vec!["kind"]),
            Ok(vec!["kind"]),
            Err("type(other)"),
            Err("kind.__base__"),
            Err("5"),
            Err("None"),
            Err("Order if colors else int"),
            Err("local"),
            Err("local.Order"),
            Err("type(other)"),
            Err("()"),
            Ok(vec!["kind", "other_kind"]),
            Err("type(a)"),
            Err("None"),
            Ok(Vec::new()),
            Err("(int, str)"),
            Err("(str, bytes)"),
            Err("int | None"),
            Err("int + str"),
        ],
        "a name or a dotted name whose head the test does not bind, an input alone, and a \
         tuple or a | of these, with None in a |, are a class by its name, and give each \
         input once; any other part, a tuple inside a tuple or a | among them, is the first \
         that is no class by its name"
    );
}
