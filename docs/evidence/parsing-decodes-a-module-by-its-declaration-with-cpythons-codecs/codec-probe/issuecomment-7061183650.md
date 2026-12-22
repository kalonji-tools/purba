## Probe: what CPython gives each module of `parse.rs` that declares an encoding, or holds a byte that is not UTF-8

The cases are those of `5068ccdc`, in the same order. Each run starts in an empty directory.

```
$ uv run --no-project --python <version> python -I -B probe_tests.py
```

| Python | output |
|---|---|
| 3.12.15 | equal to 3.13.13 |
| 3.13.13 | below |
| 3.14.4 | equal to 3.14.10t |
| 3.14.10t | below; the last two rows differ from 3.13 |

3.13.13:

```
test_latin_first	runs	'Ã©'
test_latin_after_comment	runs	'é'
test_latin_after_blank	runs	'é'
test_latin_vim	runs	'é'
test_ascii	runs	'e'
test_iso_8859_1	runs	'\x80'
test_cp1252	runs	'€'
test_euc_jp	runs	'日本'
test_cr_blank	runs	'é'
test_cr_comment	runs	'é'
test_crlf_comment	runs	'é'
test_tab_before	runs	'é'
test_form_feed_before	runs	'é'
test_space_tab_form_feed_before	runs	'é'
test_latin_bom	SyntaxError	encoding problem: iso-8859-1 with BOM
test_bom_utf8	SyntaxError	encoding problem: utf8 with BOM
test_bom_u8	SyntaxError	encoding problem: u8 with BOM
test_bom_cp65001	SyntaxError	encoding problem: cp65001 with BOM
test_utf_dot_8	SyntaxError	unknown encoding: utf.8
test_utf_dot_8_upper	SyntaxError	unknown encoding: UTF.8
test_u_dot_8	SyntaxError	unknown encoding: u.8
test_utf8_sig	SyntaxError	unknown encoding: utf8-sig
test_cp_dot_65001	SyntaxError	unknown encoding: cp.65001
test_unknown	SyntaxError	unknown encoding: foobar
test_rot13	SyntaxError	'rot13' is not a text encoding; use codecs.decode() to handle arbitrary codecs
test_cp1252_0x81	SyntaxError	'charmap' codec can't decode byte 0x81 in position 22: character maps to <undefined>
test_ascii_0xe9	SyntaxError	'ascii' codec can't decode byte 0xe9 in position 21: ordinal not in range(128)
test_no_declaration_0xff	SyntaxError	(unicode error) 'utf-8' codec can't decode byte 0xff in position 0: invalid start byte
test_utf_8_0xff	SyntaxError	(unicode error) 'utf-8' codec can't decode byte 0xff in position 0: invalid start byte
```

3.14.10t, the two rows that differ:

```
test_no_declaration_0xff	SyntaxError	Non-UTF-8 code starting with '\xff' on line 1, but no encoding declared; see https://peps.python.org/pep-0263/ for details
test_utf_8_0xff	SyntaxError	Non-UTF-8 code starting with '\xff' on line 2, but no encoding declared; see https://peps.python.org/pep-0263/ for details
```

Each row but the last two gives the text or the message that `parse.rs` checks. The test names CPython's encoding `iso-8859-1` as `latin-1`, as the module declares it. The last two rows give CPython's words, which differ by version, and `parse.rs` checks purba's `stream did not contain valid UTF-8`.

<details><summary><code>probe_tests.py</code></summary>

```python
"""Import each module of crates/parsing/tests/parse.rs that declares an encoding
or holds a byte that is not UTF-8, and print `x`, or the message of the error.

Run from an empty directory: the modules are written into the cwd.
"""
import importlib
import sys

CASES = [
    ("test_latin_first", b"# -*- coding: latin-1 -*-\nx = '\xc3\xa9'\n"),
    ("test_latin_after_comment", b"#!/usr/bin/env python\n# coding: latin-1\nx = '\xe9'\n"),
    ("test_latin_after_blank", b"\n# coding: latin-1\nx = '\xe9'\n"),
    ("test_latin_vim", b"# vim: set fileencoding=latin-1 :\nx = '\xe9'\n"),
    ("test_ascii", b"# coding: ascii\nx = 'e'\n"),
    ("test_iso_8859_1", b"# coding: iso-8859-1\nx = '\x80'\n"),
    ("test_cp1252", b"# coding: cp1252\nx = '\x80'\n"),
    ("test_euc_jp", b"# coding: euc_jp\nx = '\xc6\xfc\xcb\xdc'\n"),
    ("test_cr_blank", b"\r# coding: latin-1\rx = '\xe9'\r"),
    ("test_cr_comment", b"#!\r# coding: latin-1\rx = '\xe9'\r"),
    ("test_crlf_comment", b"#!\r\n# coding: latin-1\r\nx = '\xe9'\r\n"),
    ("test_tab_before", b"\t# coding: latin-1\nx = '\xe9'\n"),
    ("test_form_feed_before", b"\x0c# coding: latin-1\nx = '\xe9'\n"),
    ("test_space_tab_form_feed_before", b" \t\x0c# coding: latin-1\nx = '\xe9'\n"),
    ("test_latin_bom", b"\xef\xbb\xbf# coding: latin-1\nx = 'e'\n"),
    ("test_bom_utf8", b"\xef\xbb\xbf# coding: utf8\nx = 'e'\n"),
    ("test_bom_u8", b"\xef\xbb\xbf# coding: u8\nx = 'e'\n"),
    ("test_bom_cp65001", b"\xef\xbb\xbf# coding: cp65001\nx = 'e'\n"),
    ("test_utf_dot_8", b"# coding: utf.8\nx = 'e'\n"),
    ("test_utf_dot_8_upper", b"# coding: UTF.8\nx = 'e'\n"),
    ("test_u_dot_8", b"# coding: u.8\nx = 'e'\n"),
    ("test_utf8_sig", b"# coding: utf8-sig\nx = 'e'\n"),
    ("test_cp_dot_65001", b"# coding: cp.65001\nx = 'e'\n"),
    ("test_unknown", b"# coding: foobar\nx = 'e'\n"),
    ("test_rot13", b"# coding: rot13\nx = 'e'\n"),
    ("test_cp1252_0x81", b"# coding: cp1252\nx = '\x81'\n"),
    ("test_ascii_0xe9", b"# coding: ascii\nx = '\xe9'\n"),
    ("test_no_declaration_0xff", b"x = '\xff'\n"),
    ("test_utf_8_0xff", b"# coding: utf-8\nx = '\xff'\n"),
]

sys.path.insert(0, ".")
for name, data in CASES:
    with open(f"{name}.py", "wb") as f:
        f.write(data)
    try:
        module = importlib.import_module(name)
        print(f"{name}\truns\t{module.x!r}")
    except SyntaxError as e:
        print(f"{name}\tSyntaxError\t{e.msg}")
```

</details>

Assisted-by: Claude:claude-opus-5-5
