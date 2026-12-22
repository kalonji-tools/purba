## Probe, with its commands

This probe replaces [the first probe](https://github.com/kalonji-tools/purba/issues/1138#issuecomment-7063061162), which shows no command.
It adds the line of `e1490a30`, the line ends `\r` and `\r\n`, and the words of each spelling of UTF-8.

**Heads.** Each wheel is built with `mise run build` from the commit that its line names: `54c3457e` (main), and `e1490a30` (the map's start). The wheel is `abi3`, so it does not install on 3.14t. The Pythons are 3.12.14, 3.13.13, 3.14.4 and 3.14.10t, from uv. No 3.14.0 interpreter ran.

### What the tester sees

`bash tester.sh`:

```
## purba at 54c3457e on Python 3.12.14
test_comment.py project error: SyntaxError: stream did not contain valid UTF-8
0 cases; 1 project error
exit 4
## purba at 54c3457e on Python 3.13.13
test_comment.py project error: SyntaxError: stream did not contain valid UTF-8
0 cases; 1 project error
exit 4
## purba at 54c3457e on Python 3.14.4
test_comment.py project error: SyntaxError: stream did not contain valid UTF-8
0 cases; 1 project error
exit 4
## purba at e1490a30 on Python 3.12.14
purba: invocation error: cannot read test_comment.py: stream did not contain valid UTF-8
exit 3
## pytest pytest 9.2.0 on Python 3.12.14
1 passed in 0.00s
exit 0
## pytest pytest 9.2.0 on Python 3.13.13
1 passed in 0.00s
exit 0
## pytest pytest 9.2.0 on Python 3.14.4
1 error in 0.08s
exit 2
```

<details><summary><code>tester.sh</code></summary>

```bash
#!/usr/bin/env bash
# Runs installed purba and pytest 9.2.0 on test_comment.py. Each venv holds a wheel built
# with `mise run build` from the commit its name gives.
set -u
S=/tmp/claude-1000/-home-snregales-Projects-kalonji-tools/49c0502c-25ce-4f2c-87f1-20e906b28da7/scratchpad/1138
mkdir -p "$S/case2" && cd "$S/case2" || exit 1
printf '# caf\xe9\ndef test_one():\n    assert 1 == 1\n' >test_comment.py
for pair in 54c3457e:venv-3.12.14 54c3457e:venv-3.13 54c3457e:venv-3.14.4 e1490a30:venv-e149; do
  head=${pair%%:*} venv=$S/${pair#*:}
  echo "## purba at $head on $("$venv/bin/python" -V)"
  "$venv/bin/purba" test_comment.py 2>&1; echo "exit $?"
done
for venv in venv-3.12.14 venv-3.13 venv-3.14.4; do
  echo "## pytest $("$S/$venv/bin/python" -m pytest --version 2>&1) on $("$S/$venv/bin/python" -V)"
  "$S/$venv/bin/python" -m pytest -q -p no:cacheprovider test_comment.py 2>&1 | tail -1; echo "exit ${PIPESTATUS[0]}"
done
```

</details>

### Where the byte sits, and how CPython reads it

`python -I probe.py <dir>` on each Python. Each column is one way to read the module: `python m.py`, `import`, `compile()` of the bytes, `compile()` with `PyCF_ONLY_AST`, and `compile()` of `importlib.util.decode_source`. The script cuts each error at 110 characters.

```
## Python 3.12.14
comment_line1	run=SyntaxError: Non-UTF-8 code starting with '\xe9' in file /tmp/claude-1000/-home-snregales-Projects-kalonji-too	import=ok	compile_bytes=ok	compile_ast=ok	decode_source=SyntaxError: invalid or missing encoding declaration
comment_line3	run=SyntaxError: Non-UTF-8 code starting with '\xe9' in file /tmp/claude-1000/-home-snregales-Projects-kalonji-too	import=ok	compile_bytes=ok	compile_ast=ok	decode_source=UnicodeDecodeError: 'utf-8' codec can't decode byte 0xe9 in position 17: invalid continuation byte
comment_trailing	run=SyntaxError: Non-UTF-8 code starting with '\xe9' in file /tmp/claude-1000/-home-snregales-Projects-kalonji-too	import=ok	compile_bytes=ok	compile_ast=ok	decode_source=SyntaxError: invalid or missing encoding declaration
comment_ff	run=SyntaxError: Non-UTF-8 code starting with '\xff' in file /tmp/claude-1000/-home-snregales-Projects-kalonji-too	import=ok	compile_bytes=ok	compile_ast=ok	decode_source=SyntaxError: invalid or missing encoding declaration
comment_cut_seq	run=SyntaxError: Non-UTF-8 code starting with '\xc3' in file /tmp/claude-1000/-home-snregales-Projects-kalonji-too	import=ok	compile_bytes=ok	compile_ast=ok	decode_source=SyntaxError: invalid or missing encoding declaration
decl_utf8_comment	run=ok	import=ok	compile_bytes=ok	compile_ast=ok	decode_source=UnicodeDecodeError: 'utf-8' codec can't decode byte 0xe9 in position 21: invalid continuation byte
string_literal	run=SyntaxError: Non-UTF-8 code starting with '\xe9' in file /tmp/claude-1000/-home-snregales-Projects-kalonji-too	import=SyntaxError: (unicode error) 'utf-8' codec can't decode byte 0xe9 in position 3: unexpected end of data	compile_bytes=SyntaxError: (unicode error) 'utf-8' codec can't decode byte 0xe9 in position 3: unexpected end of data (m_str	compile_ast=SyntaxError: (unicode error) 'utf-8' codec can't decode byte 0xe9 in position 3: unexpected end of data (m_str	decode_source=SyntaxError: invalid or missing encoding declaration
docstring	run=SyntaxError: Non-UTF-8 code starting with '\xe9' in file /tmp/claude-1000/-home-snregales-Projects-kalonji-too	import=SyntaxError: (unicode error) 'utf-8' codec can't decode byte 0xe9 in position 3: unexpected end of data	compile_bytes=SyntaxError: (unicode error) 'utf-8' codec can't decode byte 0xe9 in position 3: unexpected end of data (m_doc	compile_ast=SyntaxError: (unicode error) 'utf-8' codec can't decode byte 0xe9 in position 3: unexpected end of data (m_doc	decode_source=UnicodeDecodeError: 'utf-8' codec can't decode byte 0xe9 in position 26: invalid continuation byte
control_ascii	run=ok	import=ok	compile_bytes=ok	compile_ast=ok	decode_source=ok
## Python 3.13.13
comment_line1	run=SyntaxError: Non-UTF-8 code starting with '\xe9' in file /tmp/claude-1000/-home-snregales-Projects-kalonji-too	import=ok	compile_bytes=ok	compile_ast=ok	decode_source=SyntaxError: invalid or missing encoding declaration
comment_line3	run=SyntaxError: Non-UTF-8 code starting with '\xe9' in file /tmp/claude-1000/-home-snregales-Projects-kalonji-too	import=ok	compile_bytes=ok	compile_ast=ok	decode_source=UnicodeDecodeError: 'utf-8' codec can't decode byte 0xe9 in position 17: invalid continuation byte
comment_trailing	run=SyntaxError: Non-UTF-8 code starting with '\xe9' in file /tmp/claude-1000/-home-snregales-Projects-kalonji-too	import=ok	compile_bytes=ok	compile_ast=ok	decode_source=SyntaxError: invalid or missing encoding declaration
comment_ff	run=SyntaxError: Non-UTF-8 code starting with '\xff' in file /tmp/claude-1000/-home-snregales-Projects-kalonji-too	import=ok	compile_bytes=ok	compile_ast=ok	decode_source=SyntaxError: invalid or missing encoding declaration
comment_cut_seq	run=SyntaxError: Non-UTF-8 code starting with '\xc3' in file /tmp/claude-1000/-home-snregales-Projects-kalonji-too	import=ok	compile_bytes=ok	compile_ast=ok	decode_source=SyntaxError: invalid or missing encoding declaration
decl_utf8_comment	run=ok	import=ok	compile_bytes=ok	compile_ast=ok	decode_source=UnicodeDecodeError: 'utf-8' codec can't decode byte 0xe9 in position 21: invalid continuation byte
string_literal	run=SyntaxError: Non-UTF-8 code starting with '\xe9' in file /tmp/claude-1000/-home-snregales-Projects-kalonji-too	import=SyntaxError: (unicode error) 'utf-8' codec can't decode byte 0xe9 in position 3: unexpected end of data	compile_bytes=SyntaxError: (unicode error) 'utf-8' codec can't decode byte 0xe9 in position 3: unexpected end of data (m_str	compile_ast=SyntaxError: (unicode error) 'utf-8' codec can't decode byte 0xe9 in position 3: unexpected end of data (m_str	decode_source=SyntaxError: invalid or missing encoding declaration
docstring	run=SyntaxError: Non-UTF-8 code starting with '\xe9' in file /tmp/claude-1000/-home-snregales-Projects-kalonji-too	import=SyntaxError: (unicode error) 'utf-8' codec can't decode byte 0xe9 in position 3: unexpected end of data	compile_bytes=SyntaxError: (unicode error) 'utf-8' codec can't decode byte 0xe9 in position 3: unexpected end of data (m_doc	compile_ast=SyntaxError: (unicode error) 'utf-8' codec can't decode byte 0xe9 in position 3: unexpected end of data (m_doc	decode_source=UnicodeDecodeError: 'utf-8' codec can't decode byte 0xe9 in position 26: invalid continuation byte
control_ascii	run=ok	import=ok	compile_bytes=ok	compile_ast=ok	decode_source=ok
## Python 3.14.4
comment_line1	run=SyntaxError: Non-UTF-8 code starting with '\xe9' in file /tmp/claude-1000/-home-snregales-Projects-kalonji-too	import=SyntaxError: Non-UTF-8 code starting with '\xe9' on line 1, but no encoding declared; see https://peps.python.	compile_bytes=SyntaxError: Non-UTF-8 code starting with '\xe9' on line 1, but no encoding declared; see https://peps.python.	compile_ast=SyntaxError: Non-UTF-8 code starting with '\xe9' on line 1, but no encoding declared; see https://peps.python.	decode_source=SyntaxError: invalid or missing encoding declaration
comment_line3	run=SyntaxError: Non-UTF-8 code starting with '\xe9' in file /tmp/claude-1000/-home-snregales-Projects-kalonji-too	import=SyntaxError: Non-UTF-8 code starting with '\xe9' on line 3, but no encoding declared; see https://peps.python.	compile_bytes=SyntaxError: Non-UTF-8 code starting with '\xe9' on line 3, but no encoding declared; see https://peps.python.	compile_ast=SyntaxError: Non-UTF-8 code starting with '\xe9' on line 3, but no encoding declared; see https://peps.python.	decode_source=UnicodeDecodeError: 'utf-8' codec can't decode byte 0xe9 in position 17: invalid continuation byte
comment_trailing	run=SyntaxError: Non-UTF-8 code starting with '\xe9' in file /tmp/claude-1000/-home-snregales-Projects-kalonji-too	import=SyntaxError: Non-UTF-8 code starting with '\xe9' on line 1, but no encoding declared; see https://peps.python.	compile_bytes=SyntaxError: Non-UTF-8 code starting with '\xe9' on line 1, but no encoding declared; see https://peps.python.	compile_ast=SyntaxError: Non-UTF-8 code starting with '\xe9' on line 1, but no encoding declared; see https://peps.python.	decode_source=SyntaxError: invalid or missing encoding declaration
comment_ff	run=SyntaxError: Non-UTF-8 code starting with '\xff' in file /tmp/claude-1000/-home-snregales-Projects-kalonji-too	import=SyntaxError: Non-UTF-8 code starting with '\xff' on line 1, but no encoding declared; see https://peps.python.	compile_bytes=SyntaxError: Non-UTF-8 code starting with '\xff' on line 1, but no encoding declared; see https://peps.python.	compile_ast=SyntaxError: Non-UTF-8 code starting with '\xff' on line 1, but no encoding declared; see https://peps.python.	decode_source=SyntaxError: invalid or missing encoding declaration
comment_cut_seq	run=SyntaxError: Non-UTF-8 code starting with '\xc3' in file /tmp/claude-1000/-home-snregales-Projects-kalonji-too	import=SyntaxError: Non-UTF-8 code starting with '\xc3' on line 1, but no encoding declared; see https://peps.python.	compile_bytes=SyntaxError: Non-UTF-8 code starting with '\xc3' on line 1, but no encoding declared; see https://peps.python.	compile_ast=SyntaxError: Non-UTF-8 code starting with '\xc3' on line 1, but no encoding declared; see https://peps.python.	decode_source=SyntaxError: invalid or missing encoding declaration
decl_utf8_comment	run=SyntaxError: (unicode error) 'utf-8' codec can't decode byte 0xe9 in position 5: invalid continuation byte	import=SyntaxError: Non-UTF-8 code starting with '\xe9' on line 2, but no encoding declared; see https://peps.python.	compile_bytes=SyntaxError: Non-UTF-8 code starting with '\xe9' on line 2, but no encoding declared; see https://peps.python.	compile_ast=SyntaxError: Non-UTF-8 code starting with '\xe9' on line 2, but no encoding declared; see https://peps.python.	decode_source=UnicodeDecodeError: 'utf-8' codec can't decode byte 0xe9 in position 21: invalid continuation byte
string_literal	run=SyntaxError: Non-UTF-8 code starting with '\xe9' in file /tmp/claude-1000/-home-snregales-Projects-kalonji-too	import=SyntaxError: Non-UTF-8 code starting with '\xe9' on line 1, but no encoding declared; see https://peps.python.	compile_bytes=SyntaxError: Non-UTF-8 code starting with '\xe9' on line 1, but no encoding declared; see https://peps.python.	compile_ast=SyntaxError: Non-UTF-8 code starting with '\xe9' on line 1, but no encoding declared; see https://peps.python.	decode_source=SyntaxError: invalid or missing encoding declaration
docstring	run=SyntaxError: Non-UTF-8 code starting with '\xe9' in file /tmp/claude-1000/-home-snregales-Projects-kalonji-too	import=SyntaxError: Non-UTF-8 code starting with '\xe9' on line 2, but no encoding declared; see https://peps.python.	compile_bytes=SyntaxError: Non-UTF-8 code starting with '\xe9' on line 2, but no encoding declared; see https://peps.python.	compile_ast=SyntaxError: Non-UTF-8 code starting with '\xe9' on line 2, but no encoding declared; see https://peps.python.	decode_source=UnicodeDecodeError: 'utf-8' codec can't decode byte 0xe9 in position 26: invalid continuation byte
control_ascii	run=ok	import=ok	compile_bytes=ok	compile_ast=ok	decode_source=ok
## Python 3.14.10
comment_line1	run=SyntaxError: Non-UTF-8 code starting with '\xe9' in file /tmp/claude-1000/-home-snregales-Projects-kalonji-too	import=SyntaxError: Non-UTF-8 code starting with '\xe9' on line 1, but no encoding declared; see https://peps.python.	compile_bytes=SyntaxError: Non-UTF-8 code starting with '\xe9' on line 1, but no encoding declared; see https://peps.python.	compile_ast=SyntaxError: Non-UTF-8 code starting with '\xe9' on line 1, but no encoding declared; see https://peps.python.	decode_source=SyntaxError: invalid or missing encoding declaration
comment_line3	run=SyntaxError: Non-UTF-8 code starting with '\xe9' in file /tmp/claude-1000/-home-snregales-Projects-kalonji-too	import=SyntaxError: Non-UTF-8 code starting with '\xe9' on line 3, but no encoding declared; see https://peps.python.	compile_bytes=SyntaxError: Non-UTF-8 code starting with '\xe9' on line 3, but no encoding declared; see https://peps.python.	compile_ast=SyntaxError: Non-UTF-8 code starting with '\xe9' on line 3, but no encoding declared; see https://peps.python.	decode_source=UnicodeDecodeError: 'utf-8' codec can't decode byte 0xe9 in position 17: invalid continuation byte
comment_trailing	run=SyntaxError: Non-UTF-8 code starting with '\xe9' in file /tmp/claude-1000/-home-snregales-Projects-kalonji-too	import=SyntaxError: Non-UTF-8 code starting with '\xe9' on line 1, but no encoding declared; see https://peps.python.	compile_bytes=SyntaxError: Non-UTF-8 code starting with '\xe9' on line 1, but no encoding declared; see https://peps.python.	compile_ast=SyntaxError: Non-UTF-8 code starting with '\xe9' on line 1, but no encoding declared; see https://peps.python.	decode_source=SyntaxError: invalid or missing encoding declaration
comment_ff	run=SyntaxError: Non-UTF-8 code starting with '\xff' in file /tmp/claude-1000/-home-snregales-Projects-kalonji-too	import=SyntaxError: Non-UTF-8 code starting with '\xff' on line 1, but no encoding declared; see https://peps.python.	compile_bytes=SyntaxError: Non-UTF-8 code starting with '\xff' on line 1, but no encoding declared; see https://peps.python.	compile_ast=SyntaxError: Non-UTF-8 code starting with '\xff' on line 1, but no encoding declared; see https://peps.python.	decode_source=SyntaxError: invalid or missing encoding declaration
comment_cut_seq	run=SyntaxError: Non-UTF-8 code starting with '\xc3' in file /tmp/claude-1000/-home-snregales-Projects-kalonji-too	import=SyntaxError: Non-UTF-8 code starting with '\xc3' on line 1, but no encoding declared; see https://peps.python.	compile_bytes=SyntaxError: Non-UTF-8 code starting with '\xc3' on line 1, but no encoding declared; see https://peps.python.	compile_ast=SyntaxError: Non-UTF-8 code starting with '\xc3' on line 1, but no encoding declared; see https://peps.python.	decode_source=SyntaxError: invalid or missing encoding declaration
decl_utf8_comment	run=SyntaxError: (unicode error) 'utf-8' codec can't decode byte 0xe9 in position 5: invalid continuation byte	import=SyntaxError: Non-UTF-8 code starting with '\xe9' on line 2, but no encoding declared; see https://peps.python.	compile_bytes=SyntaxError: Non-UTF-8 code starting with '\xe9' on line 2, but no encoding declared; see https://peps.python.	compile_ast=SyntaxError: Non-UTF-8 code starting with '\xe9' on line 2, but no encoding declared; see https://peps.python.	decode_source=UnicodeDecodeError: 'utf-8' codec can't decode byte 0xe9 in position 21: invalid continuation byte
string_literal	run=SyntaxError: Non-UTF-8 code starting with '\xe9' in file /tmp/claude-1000/-home-snregales-Projects-kalonji-too	import=SyntaxError: Non-UTF-8 code starting with '\xe9' on line 1, but no encoding declared; see https://peps.python.	compile_bytes=SyntaxError: Non-UTF-8 code starting with '\xe9' on line 1, but no encoding declared; see https://peps.python.	compile_ast=SyntaxError: Non-UTF-8 code starting with '\xe9' on line 1, but no encoding declared; see https://peps.python.	decode_source=SyntaxError: invalid or missing encoding declaration
docstring	run=SyntaxError: Non-UTF-8 code starting with '\xe9' in file /tmp/claude-1000/-home-snregales-Projects-kalonji-too	import=SyntaxError: Non-UTF-8 code starting with '\xe9' on line 2, but no encoding declared; see https://peps.python.	compile_bytes=SyntaxError: Non-UTF-8 code starting with '\xe9' on line 2, but no encoding declared; see https://peps.python.	compile_ast=SyntaxError: Non-UTF-8 code starting with '\xe9' on line 2, but no encoding declared; see https://peps.python.	decode_source=UnicodeDecodeError: 'utf-8' codec can't decode byte 0xe9 in position 26: invalid continuation byte
control_ascii	run=ok	import=ok	compile_bytes=ok	compile_ast=ok	decode_source=ok
```

<details><summary><code>probe.py</code></summary>

```python
"""Probe: which ways of reading a module accept a byte that is not UTF-8, by where it sits.

Run as: python -I probe.py <dir>
"""
import importlib.util
import os
import subprocess
import sys

FORMS = {
    "comment_line1": b"# caf\xe9\ndef test_one():\n    assert 1 == 1\n",
    "comment_line3": b"x = 1\ny = 2\n# caf\xe9\ndef test_one():\n    assert 1 == 1\n",
    "comment_trailing": b"x = 1  # caf\xe9\ndef test_one():\n    assert 1 == 1\n",
    "comment_ff": b"# \xff\xfe\ndef test_one():\n    assert 1 == 1\n",
    "comment_cut_seq": b"# caf\xc3\ndef test_one():\n    assert 1 == 1\n",
    "decl_utf8_comment": b"# coding: utf-8\n# caf\xe9\ndef test_one():\n    assert 1 == 1\n",
    "string_literal": b"s = 'caf\xe9'\ndef test_one():\n    assert 1 == 1\n",
    "docstring": b"def test_one():\n    '''caf\xe9'''\n    assert 1 == 1\n",
    "control_ascii": b"# cafe\ndef test_one():\n    assert 1 == 1\n",
}


def short(err):
    text = f"{type(err).__name__}: {err}"
    return text.splitlines()[0][:110]


def main(root):
    os.makedirs(root, exist_ok=True)
    for name, data in FORMS.items():
        path = os.path.join(root, f"m_{name}.py")
        with open(path, "wb") as f:
            f.write(data)
        # 1. python file.py
        run = subprocess.run([sys.executable, "-I", path], capture_output=True, text=True, errors="replace")
        ran = "ok" if run.returncode == 0 else run.stderr.strip().splitlines()[-1][:110]
        # 2. import
        imp = subprocess.run(
            [sys.executable, "-I", "-c", f"import sys; sys.path.insert(0, {root!r}); import m_{name}"],
            capture_output=True, text=True, errors="replace",
        )
        imported = "ok" if imp.returncode == 0 else imp.stderr.strip().splitlines()[-1][:110]
        # 3. compile(bytes)
        try:
            compile(data, path, "exec", dont_inherit=True)
            cb = "ok"
        except Exception as e:
            cb = short(e)
        # 4. compile(bytes, PyCF_ONLY_AST)
        try:
            compile(data, path, "exec", flags=0x400, dont_inherit=True)
            ca = "ok"
        except Exception as e:
            ca = short(e)
        # 5. decode_source + compile(str)
        try:
            compile(importlib.util.decode_source(data), path, "exec", dont_inherit=True)
            ds = "ok"
        except Exception as e:
            ds = short(e)
        print(f"{name}\trun={ran}\timport={imported}\tcompile_bytes={cb}\tcompile_ast={ca}\tdecode_source={ds}")


main(sys.argv[1])
```

</details>

### The words, under each spelling of UTF-8 and each line end

`python -I spellings.py; python -I words.py` on each Python:

```
3.12.14
utf-8 | ok
UTF-8 | ok
utf_8 | ok
UTF_8 | ok
utf-8-sig | ok
utf8 | 'utf-8' codec can't decode byte 0xe9 in position 20: invalid continuation byte
UTF8 | 'utf-8' codec can't decode byte 0xe9 in position 20: invalid continuation byte
u8 | 'utf-8' codec can't decode byte 0xe9 in position 18: invalid continuation byte
utf | 'utf-8' codec can't decode byte 0xe9 in position 19: invalid continuation byte
cp65001 | 'utf-8' codec can't decode byte 0xe9 in position 23: invalid continuation byte
utf8_ucs2 | 'utf-8' codec can't decode byte 0xe9 in position 25: invalid continuation byte
3.12.14
no_decl_comment_l1: ok
no_decl_comment_l3: ok
no_decl_string_ff: msg="(unicode error) 'utf-8' codec can't decode byte 0xff in position 0: invalid start byte" lineno=1 offset=5 str="(unicode error) 'utf-8' codec can't decode byte 0xff in position 0: invalid start byte (test_m.py, line 1)"
no_decl_two_bytes_l2: ok
decl_utf8_comment: ok
decl_utf8_string_ff: msg="(unicode error) 'utf-8' codec can't decode byte 0xff in position 0: invalid start byte" lineno=2 offset=5 str="(unicode error) 'utf-8' codec can't decode byte 0xff in position 0: invalid start byte (test_m.py, line 2)"
decl_utf_8_sig: msg="(unicode error) 'utf-8' codec can't decode byte 0xff in position 0: invalid start byte" lineno=2 offset=5 str="(unicode error) 'utf-8' codec can't decode byte 0xff in position 0: invalid start byte (test_m.py, line 2)"
bom_comment: ok
bom_string: msg="(unicode error) 'utf-8' codec can't decode byte 0xff in position 0: invalid start byte" lineno=1 offset=5 str="(unicode error) 'utf-8' codec can't decode byte 0xff in position 0: invalid start byte (test_m.py, line 1)"
cut_at_end: ok
crlf_l2: ok
cr_l2: ok
byte_7f_ok: ok
overlong_c0: ok
surrogate_ed: ok
3.13.13
utf-8 | ok
UTF-8 | ok
utf_8 | ok
UTF_8 | ok
utf-8-sig | ok
utf8 | 'utf-8' codec can't decode byte 0xe9 in position 20: invalid continuation byte
UTF8 | 'utf-8' codec can't decode byte 0xe9 in position 20: invalid continuation byte
u8 | 'utf-8' codec can't decode byte 0xe9 in position 18: invalid continuation byte
utf | 'utf-8' codec can't decode byte 0xe9 in position 19: invalid continuation byte
cp65001 | 'utf-8' codec can't decode byte 0xe9 in position 23: invalid continuation byte
utf8_ucs2 | 'utf-8' codec can't decode byte 0xe9 in position 25: invalid continuation byte
3.13.13
no_decl_comment_l1: ok
no_decl_comment_l3: ok
no_decl_string_ff: msg="(unicode error) 'utf-8' codec can't decode byte 0xff in position 0: invalid start byte" lineno=1 offset=5 str="(unicode error) 'utf-8' codec can't decode byte 0xff in position 0: invalid start byte (test_m.py, line 1)"
no_decl_two_bytes_l2: ok
decl_utf8_comment: ok
decl_utf8_string_ff: msg="(unicode error) 'utf-8' codec can't decode byte 0xff in position 0: invalid start byte" lineno=2 offset=5 str="(unicode error) 'utf-8' codec can't decode byte 0xff in position 0: invalid start byte (test_m.py, line 2)"
decl_utf_8_sig: msg="(unicode error) 'utf-8' codec can't decode byte 0xff in position 0: invalid start byte" lineno=2 offset=5 str="(unicode error) 'utf-8' codec can't decode byte 0xff in position 0: invalid start byte (test_m.py, line 2)"
bom_comment: ok
bom_string: msg="(unicode error) 'utf-8' codec can't decode byte 0xff in position 0: invalid start byte" lineno=1 offset=5 str="(unicode error) 'utf-8' codec can't decode byte 0xff in position 0: invalid start byte (test_m.py, line 1)"
cut_at_end: ok
crlf_l2: ok
cr_l2: ok
byte_7f_ok: ok
overlong_c0: ok
surrogate_ed: ok
3.14.4
utf-8 | Non-UTF-8 code starting with '\xe9' on line 2, but no encoding declared; see https://peps.python.org/pep-0263/ for details
UTF-8 | Non-UTF-8 code starting with '\xe9' on line 2, but no encoding declared; see https://peps.python.org/pep-0263/ for details
utf_8 | Non-UTF-8 code starting with '\xe9' on line 2, but no encoding declared; see https://peps.python.org/pep-0263/ for details
UTF_8 | Non-UTF-8 code starting with '\xe9' on line 2, but no encoding declared; see https://peps.python.org/pep-0263/ for details
utf-8-sig | Non-UTF-8 code starting with '\xe9' on line 2, but no encoding declared; see https://peps.python.org/pep-0263/ for details
utf8 | 'utf-8' codec can't decode byte 0xe9 in position 20: invalid continuation byte
UTF8 | 'utf-8' codec can't decode byte 0xe9 in position 20: invalid continuation byte
u8 | 'utf-8' codec can't decode byte 0xe9 in position 18: invalid continuation byte
utf | 'utf-8' codec can't decode byte 0xe9 in position 19: invalid continuation byte
cp65001 | 'utf-8' codec can't decode byte 0xe9 in position 23: invalid continuation byte
utf8_ucs2 | 'utf-8' codec can't decode byte 0xe9 in position 25: invalid continuation byte
3.14.4
no_decl_comment_l1: msg="Non-UTF-8 code starting with '\\xe9' on line 1, but no encoding declared; see https://peps.python.org/pep-0263/ for details" lineno=1 offset=6 str="Non-UTF-8 code starting with '\\xe9' on line 1, but no encoding declared; see https://peps.python.org/pep-0263/ for details (test_m.py, line 1)"
no_decl_comment_l3: msg="Non-UTF-8 code starting with '\\xe9' on line 3, but no encoding declared; see https://peps.python.org/pep-0263/ for details" lineno=3 offset=6 str="Non-UTF-8 code starting with '\\xe9' on line 3, but no encoding declared; see https://peps.python.org/pep-0263/ for details (test_m.py, line 3)"
no_decl_string_ff: msg="Non-UTF-8 code starting with '\\xff' on line 1, but no encoding declared; see https://peps.python.org/pep-0263/ for details" lineno=1 offset=6 str="Non-UTF-8 code starting with '\\xff' on line 1, but no encoding declared; see https://peps.python.org/pep-0263/ for details (test_m.py, line 1)"
no_decl_two_bytes_l2: msg="Non-UTF-8 code starting with '\\xe9' on line 2, but no encoding declared; see https://peps.python.org/pep-0263/ for details" lineno=2 offset=3 str="Non-UTF-8 code starting with '\\xe9' on line 2, but no encoding declared; see https://peps.python.org/pep-0263/ for details (test_m.py, line 2)"
decl_utf8_comment: msg="Non-UTF-8 code starting with '\\xe9' on line 2, but no encoding declared; see https://peps.python.org/pep-0263/ for details" lineno=2 offset=6 str="Non-UTF-8 code starting with '\\xe9' on line 2, but no encoding declared; see https://peps.python.org/pep-0263/ for details (test_m.py, line 2)"
decl_utf8_string_ff: msg="Non-UTF-8 code starting with '\\xff' on line 2, but no encoding declared; see https://peps.python.org/pep-0263/ for details" lineno=2 offset=6 str="Non-UTF-8 code starting with '\\xff' on line 2, but no encoding declared; see https://peps.python.org/pep-0263/ for details (test_m.py, line 2)"
decl_utf_8_sig: msg="Non-UTF-8 code starting with '\\xff' on line 2, but no encoding declared; see https://peps.python.org/pep-0263/ for details" lineno=2 offset=6 str="Non-UTF-8 code starting with '\\xff' on line 2, but no encoding declared; see https://peps.python.org/pep-0263/ for details (test_m.py, line 2)"
bom_comment: msg="Non-UTF-8 code starting with '\\xe9' on line 1, but no encoding declared; see https://peps.python.org/pep-0263/ for details" lineno=1 offset=6 str="Non-UTF-8 code starting with '\\xe9' on line 1, but no encoding declared; see https://peps.python.org/pep-0263/ for details (test_m.py, line 1)"
bom_string: msg="Non-UTF-8 code starting with '\\xff' on line 1, but no encoding declared; see https://peps.python.org/pep-0263/ for details" lineno=1 offset=6 str="Non-UTF-8 code starting with '\\xff' on line 1, but no encoding declared; see https://peps.python.org/pep-0263/ for details (test_m.py, line 1)"
cut_at_end: msg="Non-UTF-8 code starting with '\\xc3' on line 2, but no encoding declared; see https://peps.python.org/pep-0263/ for details" lineno=2 offset=3 str="Non-UTF-8 code starting with '\\xc3' on line 2, but no encoding declared; see https://peps.python.org/pep-0263/ for details (test_m.py, line 2)"
crlf_l2: msg="Non-UTF-8 code starting with '\\xe9' on line 2, but no encoding declared; see https://peps.python.org/pep-0263/ for details" lineno=2 offset=3 str="Non-UTF-8 code starting with '\\xe9' on line 2, but no encoding declared; see https://peps.python.org/pep-0263/ for details (test_m.py, line 2)"
cr_l2: msg="Non-UTF-8 code starting with '\\xe9' on line 2, but no encoding declared; see https://peps.python.org/pep-0263/ for details" lineno=2 offset=3 str="Non-UTF-8 code starting with '\\xe9' on line 2, but no encoding declared; see https://peps.python.org/pep-0263/ for details (test_m.py, line 2)"
byte_7f_ok: ok
overlong_c0: msg="Non-UTF-8 code starting with '\\xc0' on line 1, but no encoding declared; see https://peps.python.org/pep-0263/ for details" lineno=1 offset=3 str="Non-UTF-8 code starting with '\\xc0' on line 1, but no encoding declared; see https://peps.python.org/pep-0263/ for details (test_m.py, line 1)"
surrogate_ed: msg="Non-UTF-8 code starting with '\\xed' on line 1, but no encoding declared; see https://peps.python.org/pep-0263/ for details" lineno=1 offset=3 str="Non-UTF-8 code starting with '\\xed' on line 1, but no encoding declared; see https://peps.python.org/pep-0263/ for details (test_m.py, line 1)"
3.14.10
utf-8 | Non-UTF-8 code starting with '\xe9' on line 2, but no encoding declared; see https://peps.python.org/pep-0263/ for details
UTF-8 | Non-UTF-8 code starting with '\xe9' on line 2, but no encoding declared; see https://peps.python.org/pep-0263/ for details
utf_8 | Non-UTF-8 code starting with '\xe9' on line 2, but no encoding declared; see https://peps.python.org/pep-0263/ for details
UTF_8 | Non-UTF-8 code starting with '\xe9' on line 2, but no encoding declared; see https://peps.python.org/pep-0263/ for details
utf-8-sig | Non-UTF-8 code starting with '\xe9' on line 2, but no encoding declared; see https://peps.python.org/pep-0263/ for details
utf8 | 'utf-8' codec can't decode byte 0xe9 in position 20: invalid continuation byte
UTF8 | 'utf-8' codec can't decode byte 0xe9 in position 20: invalid continuation byte
u8 | 'utf-8' codec can't decode byte 0xe9 in position 18: invalid continuation byte
utf | 'utf-8' codec can't decode byte 0xe9 in position 19: invalid continuation byte
cp65001 | 'utf-8' codec can't decode byte 0xe9 in position 23: invalid continuation byte
utf8_ucs2 | 'utf-8' codec can't decode byte 0xe9 in position 25: invalid continuation byte
3.14.10
no_decl_comment_l1: msg="Non-UTF-8 code starting with '\\xe9' on line 1, but no encoding declared; see https://peps.python.org/pep-0263/ for details" lineno=1 offset=6 str="Non-UTF-8 code starting with '\\xe9' on line 1, but no encoding declared; see https://peps.python.org/pep-0263/ for details (test_m.py, line 1)"
no_decl_comment_l3: msg="Non-UTF-8 code starting with '\\xe9' on line 3, but no encoding declared; see https://peps.python.org/pep-0263/ for details" lineno=3 offset=6 str="Non-UTF-8 code starting with '\\xe9' on line 3, but no encoding declared; see https://peps.python.org/pep-0263/ for details (test_m.py, line 3)"
no_decl_string_ff: msg="Non-UTF-8 code starting with '\\xff' on line 1, but no encoding declared; see https://peps.python.org/pep-0263/ for details" lineno=1 offset=6 str="Non-UTF-8 code starting with '\\xff' on line 1, but no encoding declared; see https://peps.python.org/pep-0263/ for details (test_m.py, line 1)"
no_decl_two_bytes_l2: msg="Non-UTF-8 code starting with '\\xe9' on line 2, but no encoding declared; see https://peps.python.org/pep-0263/ for details" lineno=2 offset=3 str="Non-UTF-8 code starting with '\\xe9' on line 2, but no encoding declared; see https://peps.python.org/pep-0263/ for details (test_m.py, line 2)"
decl_utf8_comment: msg="Non-UTF-8 code starting with '\\xe9' on line 2, but no encoding declared; see https://peps.python.org/pep-0263/ for details" lineno=2 offset=6 str="Non-UTF-8 code starting with '\\xe9' on line 2, but no encoding declared; see https://peps.python.org/pep-0263/ for details (test_m.py, line 2)"
decl_utf8_string_ff: msg="Non-UTF-8 code starting with '\\xff' on line 2, but no encoding declared; see https://peps.python.org/pep-0263/ for details" lineno=2 offset=6 str="Non-UTF-8 code starting with '\\xff' on line 2, but no encoding declared; see https://peps.python.org/pep-0263/ for details (test_m.py, line 2)"
decl_utf_8_sig: msg="Non-UTF-8 code starting with '\\xff' on line 2, but no encoding declared; see https://peps.python.org/pep-0263/ for details" lineno=2 offset=6 str="Non-UTF-8 code starting with '\\xff' on line 2, but no encoding declared; see https://peps.python.org/pep-0263/ for details (test_m.py, line 2)"
bom_comment: msg="Non-UTF-8 code starting with '\\xe9' on line 1, but no encoding declared; see https://peps.python.org/pep-0263/ for details" lineno=1 offset=6 str="Non-UTF-8 code starting with '\\xe9' on line 1, but no encoding declared; see https://peps.python.org/pep-0263/ for details (test_m.py, line 1)"
bom_string: msg="Non-UTF-8 code starting with '\\xff' on line 1, but no encoding declared; see https://peps.python.org/pep-0263/ for details" lineno=1 offset=6 str="Non-UTF-8 code starting with '\\xff' on line 1, but no encoding declared; see https://peps.python.org/pep-0263/ for details (test_m.py, line 1)"
cut_at_end: msg="Non-UTF-8 code starting with '\\xc3' on line 2, but no encoding declared; see https://peps.python.org/pep-0263/ for details" lineno=2 offset=3 str="Non-UTF-8 code starting with '\\xc3' on line 2, but no encoding declared; see https://peps.python.org/pep-0263/ for details (test_m.py, line 2)"
crlf_l2: msg="Non-UTF-8 code starting with '\\xe9' on line 2, but no encoding declared; see https://peps.python.org/pep-0263/ for details" lineno=2 offset=3 str="Non-UTF-8 code starting with '\\xe9' on line 2, but no encoding declared; see https://peps.python.org/pep-0263/ for details (test_m.py, line 2)"
cr_l2: msg="Non-UTF-8 code starting with '\\xe9' on line 2, but no encoding declared; see https://peps.python.org/pep-0263/ for details" lineno=2 offset=3 str="Non-UTF-8 code starting with '\\xe9' on line 2, but no encoding declared; see https://peps.python.org/pep-0263/ for details (test_m.py, line 2)"
byte_7f_ok: ok
overlong_c0: msg="Non-UTF-8 code starting with '\\xc0' on line 1, but no encoding declared; see https://peps.python.org/pep-0263/ for details" lineno=1 offset=3 str="Non-UTF-8 code starting with '\\xc0' on line 1, but no encoding declared; see https://peps.python.org/pep-0263/ for details (test_m.py, line 1)"
surrogate_ed: msg="Non-UTF-8 code starting with '\\xed' on line 1, but no encoding declared; see https://peps.python.org/pep-0263/ for details" lineno=1 offset=3 str="Non-UTF-8 code starting with '\\xed' on line 1, but no encoding declared; see https://peps.python.org/pep-0263/ for details (test_m.py, line 1)"
```

<details><summary><code>spellings.py</code> and <code>words.py</code></summary>

```python
"""CPython's words for a comment byte that is not UTF-8, under each spelling of UTF-8."""
import sys

print(sys.version.split()[0])
for name in ["utf-8", "UTF-8", "utf_8", "UTF_8", "utf-8-sig", "utf8", "UTF8", "u8", "utf", "cp65001", "utf8_ucs2"]:
    data = ("# coding: %s\n# ok " % name).encode() + b"\xe9\n"
    try:
        compile(data, "f.py", "exec", dont_inherit=True)
        print(name, "| ok")
    except SyntaxError as error:
        print(name, "|", error.msg)

"""Full words of CPython's refusal of a byte that is not UTF-8, by case."""
import sys

CASES = {
    "no_decl_comment_l1": b"# caf\xe9\ndef test_one():\n    assert 1 == 1\n",
    "no_decl_comment_l3": b"x = 1\ny = 2\n# caf\xe9\n",
    "no_decl_string_ff": b"x = '\xff'\n",
    "no_decl_two_bytes_l2": b"x = 1\n# \xe9\xe9 \xff\n",
    "decl_utf8_comment": b"# coding: utf-8\n# caf\xe9\n",
    "decl_utf8_string_ff": b"# coding: utf-8\nx = '\xff'\n",
    "decl_utf_8_sig": b"# coding: utf-8-sig\nx = '\xff'\n",
    "bom_comment": b"\xef\xbb\xbf# caf\xe9\n",
    "bom_string": b"\xef\xbb\xbfx = '\xff'\n",
    "cut_at_end": b"x = 1\n# \xc3",
    "crlf_l2": b"x = 1\r\n# \xe9\r\n",
    "cr_l2": b"x = 1\r# \xe9\r",
    "byte_7f_ok": b"# \x7f\n",
    "overlong_c0": b"# \xc0\x80\n",
    "surrogate_ed": b"# \xed\xa0\x80\n",
}

print(sys.version.split()[0])
for name, data in CASES.items():
    try:
        compile(data, "test_m.py", "exec", dont_inherit=True)
        print(f"{name}: ok")
    except SyntaxError as e:
        print(f"{name}: msg={e.msg!r} lineno={e.lineno} offset={e.offset} str={str(e)!r}")
```

</details>

### CPython's source, at v3.14.4

- [`helpers.c` L306-L322](https://github.com/python/cpython/blob/v3.14.4/Parser/tokenizer/helpers.c#L306-L322): the reader takes `utf-8`, and each name that starts `utf-8-`, in any case and with `_` for `-`. It gives each other name to a codec.
- [`string_tokenizer.c` L61](https://github.com/python/cpython/blob/v3.14.4/Parser/tokenizer/string_tokenizer.c#L61) and [L108](https://github.com/python/cpython/blob/v3.14.4/Parser/tokenizer/string_tokenizer.c#L108): the reader turns the line ends into `\n`, then checks the bytes.
- [`helpers.c` L236-L239](https://github.com/python/cpython/blob/v3.14.4/Parser/tokenizer/helpers.c#L236-L239): `\r`, and `\r\n`, become `\n`.
- [`helpers.c` L519-L520](https://github.com/python/cpython/blob/v3.14.4/Parser/tokenizer/helpers.c#L519-L520): the check counts a line at each `\n`.
- [`helpers.c` L531-L537](https://github.com/python/cpython/blob/v3.14.4/Parser/tokenizer/helpers.c#L531-L537): the words.

### The release that checks a comment

The fix is [PR #139481](https://github.com/python/cpython/pull/139481), for [Non-UTF8 encoding line](https://github.com/python/cpython/issues/63161). Its backport to 3.14, [GH-139898](https://github.com/python/cpython/pull/139898), merged on 2025-10-19 as `9ff705c6`.

```
$ gh api repos/python/cpython/compare/v3.14.0...9ff705c6 -q .status
ahead
$ gh api repos/python/cpython/compare/v3.14.1...9ff705c6 -q .status
behind
```

[The notes of 3.14.1](https://github.com/python/cpython/blob/v3.14.1/Misc/NEWS.d/3.14.1.rst?plain=1#L1801-L1809) hold it: "Detect decoding error in comments for default (UTF-8) encoding."
So 3.14.0 runs the module, as 3.12 and 3.13 do. No 3.14.0 interpreter ran, so that line is read from the source history, and is unmeasured.

The scripts are in the session's scratchpad, and are not committed.

Assisted-by: Claude:claude-opus-5-5
