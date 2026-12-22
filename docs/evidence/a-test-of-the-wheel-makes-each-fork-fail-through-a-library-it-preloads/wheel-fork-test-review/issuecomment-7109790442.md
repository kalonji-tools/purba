## Probes

Each probe ran on Linux 7.3.4, CPython 3.12, as uid 1000. macOS is unmeasured for each.

### No test reached a refused fork before this change

```
$ git grep -n 'cannot fork' 50a85ffe -- tests
$ echo $?
1
```

### The mutants, on the final `tests/fork.bats`

`tests/fork.bats` of `59459cf7` ran on a wheel of `50a85ffe`, with one mutant at a time. Each mutant was reverted.

```
$ sed -i '<the line below>' crates/...   # one mutant
$ maturin build --quiet --out target/wheels-<m>
$ python -m venv --clear target/venv-<m> && target/venv-<m>/bin/python -m pip install --no-index --find-links target/wheels-<m> purba
$ PATH="target/venv-<m>/bin:$PATH" bats tests/fork.bats
$ pgrep -f target/venv-<m>/bin/purba | wc -l
```

| mutant | the line it changes at `50a85ffe` | `not ok` | seconds | processes left |
|---|---|---|---|---|
| ① the refusal drops the error of the system | [`zygote.rs` L590](https://github.com/kalonji-tools/purba/blob/50a85ffe/crates/execution/src/zygote.rs#L590): `format!("purba cannot fork: {}", error.raw_os_error().unwrap_or(0))` | 1 | 1 | 0 |
| ② the zygote sends a test's refusal as the refusal of a replay | [L1135](https://github.com/kalonji-tools/purba/blob/50a85ffe/crates/execution/src/zygote.rs#L1135): `Message::Refused(format!("purba cannot fork: {error}"))` | 2 | 1 | 0 |
| ③ the zygote sends a replay's refusal as a project error | [L1131-L1133](https://github.com/kalonji-tools/purba/blob/50a85ffe/crates/execution/src/zygote.rs#L1131-L1133): `Message::Error(Error::project(format!(…)))` | 4 | 1 | 0 |
| no `Ended(0)` after a refusal | [L1139](https://github.com/kalonji-tools/purba/blob/50a85ffe/crates/execution/src/zygote.rs#L1139) deleted | 2, 3, 4 | 91 | 0 |
| ④ the reader's refusal is dropped | [`load.rs` L664](https://github.com/kalonji-tools/purba/blob/50a85ffe/crates/assertion/src/load.rs#L664): `let _dropped = Some(format!(` | 5 | 1 | 0 |

Case 3 reaches the line of mutant ③ and stays green, because both messages print the same line. Only case 4, where a raise comes first, tells them apart.
Mutant ① as `format!("purba cannot fork")` did not compile, since `error` was then unused.

### A process that outlives purba ends with the run

A stand-in for purba runs `sleep 35 &` and exits 4. The Python of `refusing` at `59459cf7` ran it:

```
$ cat fake-purba
#!/bin/sh
sleep 35 &
exit 4
$ PURBA=fake-purba python refusing.py X=1; echo "status=$? seconds=…"
status=4 seconds=0
$ ps -eo comm,args | awk '$1=="sleep" && $3=="35"' | wc -l
0
```

### A Python file can refuse a fork with no library

```
$ python -c '
import os, resource
resource.setrlimit(resource.RLIMIT_NPROC, (1, 1))
try:
    pid = os.fork()
    if pid == 0: os._exit(0)
    print("forked", pid)
except OSError as e:
    print("refused:", e)'
refused: [Errno 11] Resource temporarily unavailable
```

A test or a module could refuse the forks ② to ④ this way. It cannot refuse ①, because main forks the zygote before any file of the tester runs. #1154 did not weigh this route.

Assisted-by: Claude:claude-opus-5-5
