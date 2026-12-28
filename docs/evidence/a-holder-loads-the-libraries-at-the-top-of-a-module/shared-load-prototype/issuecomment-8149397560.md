Two behaviours of the prototype that [the findings](https://github.com/kalonji-tools/purba/issues/1903#issuecomment-8145687204) leave out. Post pass 2 of #1908 found them in the code, and this run shows them.

1. **A holder that another holder forked drops the `atexit` functions of the first.** Each holder clears them as it starts ([`holder.rs` L403](https://github.com/kalonji-tools/purba/blob/d4852eb00aa2bdce87b14b9f8e8d5645b9b75b67/crates/execution/src/holder.rs#L403)), and a holder of more libraries is forked from one of fewer ([L434-L440](https://github.com/kalonji-tools/purba/blob/d4852eb00aa2bdce87b14b9f8e8d5645b9b75b67/crates/execution/src/holder.rs#L434-L440)). So the zygote does not run them. The `atexit` scenario has one library, and does not show it.
2. **When the import of a library ends the holder, a process that the library started lives on.** Only a holder that is still alive ends it ([L404-L416](https://github.com/kalonji-tools/purba/blob/d4852eb00aa2bdce87b14b9f8e8d5645b9b75b67/crates/execution/src/holder.rs#L404-L416)). On `main`'s way that process lives on too, so the holder adds one more.

A third is in the code alone, and no run shows it. A holder that waits for purba is not on the list that the guard and the first interrupt signal ([`death.rs` L238-L244](https://github.com/kalonji-tools/purba/blob/d4852eb00aa2bdce87b14b9f8e8d5645b9b75b67/crates/execution/src/death.rs#L238-L244)). It ends when purba's end of its socket closes ([`holder.rs` L421-L424](https://github.com/kalonji-tools/purba/blob/d4852eb00aa2bdce87b14b9f8e8d5645b9b75b67/crates/execution/src/holder.rs#L421-L424)).

The run used Linux, CPython 3.12.15 and the wheel of `d4852eb0`, built with `proto/1903/build.sh`. `off` is `main`'s way, and `always` is a holder for each module.

```text
$ bash run2.sh venv/bin/purba
off, two modules: exit 0, atexit ran: 2 aone 1 atwo
off, a library that ends the process: exit 4, children alive: 1
always, two modules: exit 0, atexit ran: 1 aone 1 atwo
  holder: holds aone
  holder: holds aone atwo
always, a library that ends the process: exit 4, children alive: 2
  holder: refuses lboth: its import ended the process
```

<details><summary><code>run2.sh</code></summary>

```bash
#!/usr/bin/env bash
# Two holders in a row, and an import that ends its holder while its child runs.
# usage: run2.sh <purba>
purba=$1
way() {
  home=$(mktemp -d); mkdir -p "$home/libs" "$home/chain" "$home/ends"
  for name in aone atwo; do
    printf 'import atexit\nimport os\n\n\ndef bye():\n    with open(os.environ["LOG"], "a") as f:\n        f.write("%s\\n")\n\n\natexit.register(bye)\n' "$name" > "$home/libs/$name.py"
  done
  printf 'import os\nimport subprocess\n\nP = subprocess.Popen(["sleep", "%s"])\nos._exit(3)\n' "$2" > "$home/libs/lboth.py"
  body='\n\ndef test_a() -> None:\n    got = 1\n    assert got == 1\n'
  printf '[tool.purba]\n' | tee "$home/chain/pyproject.toml" > "$home/ends/pyproject.toml"
  printf "import aone\n$body" > "$home/chain/test_1.py"
  printf "import aone\nimport atwo\n$body" > "$home/chain/test_2.py"
  printf "import lboth\n$body" > "$home/ends/test_1.py"
  export PYTHONPATH=$home/libs LOG=$home/log PURBA_PROTO_TOLD=1 PURBA_PROTO_SHARE=$3
  (cd "$home/chain" && timeout 20 "$purba" >out 2>err; echo "$1, two modules: exit $?, atexit ran: $(sort "$LOG" | uniq -c | xargs)"; sed 's/^/  /' err)
  (cd "$home/ends" && timeout 20 "$purba" >out 2>err; echo "$1, a library that ends the process: exit $?, children alive: $(pgrep -fc "^sleep $2\$")"; sed 's/^/  /' err)
}
way off 9.1 off
PURBA_PROTO_ALWAYS=1 way always 9.2 lead
```

</details>

Assisted-by: Claude:claude-opus-5-6
