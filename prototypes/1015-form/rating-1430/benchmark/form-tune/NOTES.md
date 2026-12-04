# Notes on the port

24 cases, 24 passed: one per pytest item.

## Where the port differs, and why

- **Autouse `reset_logger`** → `@before(reset_logger)` on each loguru test. The reset after a case is dropped: "nothing runs after a case".
- **`writer`** → a `Writer` class, so that the type checkers accept it. Loguru calls it, so its paths are free.
- **`test_invalid_format`**: `format: object` ("declare the input `object`"), and a `match=` on the message's fixed start: "a raise is not checked by its type alone".
- **The platformdirs check**: `dict.fromkeys(["foo", "sub"], oct(expected))` is a computed expected value. The comparison moved into the reading, `{name: mode == expected …} == {"foo": True, "sub": True}`. The root mode depends on the umask, so no literal can hold it. Cost: a failure shows `False`, not the mode.
- **`monkeypatch.setenv`** → `os.environ[…] = …`. **`mocker.patch`** → `mock.patch(…).start()`, never stopped. Each case runs in its own process, and a fixture may not `yield`.
- **`tmp_path`** → `TmpPath`, a stock (`Samples` + `Fingerprints`).
- **`usefixtures`** → an input, `root_owned = use(root_owned_paths)`.
- **`uid`**: `request.param` → the input `value`, set by `uid=use(uid, value=0)`. The test names `uid`, so no case needs `tune=[…]`.
- **Autouse `_reload_after_test`** dropped: a forked case cannot leak the "warn once" state.
- For the checkers: `import loguru._logger` and `cast(Any, …)` in `reset_logger`, and a `# type: ignore` on the wrong-type call.

## Missing, wrong or unclear rules

1. **"Declare the input `object`"** helps only the case line. The act passes the input on, and both checkers refuse it: pyright `Argument of type "object" cannot be assigned to parameter "format"`, ty `no-matching-overload`.
2. **`discard` runs in the case's process, with the act's patches still on.** The rules say only "after it". In the first run, all 4 cases failed, but each check held: `TmpPath was not discarded or restored: TypeError: root_owned_paths.<locals>.lstat() got an unexpected keyword argument 'dir_fd'`. Now `discard` calls `mock.patch.stopall()` first.
3. The refusal says "write a literal, or take it as an input of the case". Neither works for an expected value that the environment decides.
4. No rule says if a temp directory is a stock, or what replaces `tmp_path`.

## Surprises in the output

- The inputs line hides a fixture's input: `uid=use(uid, value=…)`.
- A fixture's patch (`os.lstat`, `geteuid`) gets no `⚠ the act replaced` line.
