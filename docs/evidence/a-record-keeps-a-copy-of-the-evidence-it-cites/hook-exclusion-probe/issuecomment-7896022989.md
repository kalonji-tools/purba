## The probe of the spec, with its commands, and four claims replaced

[Post pass 1 of pull request 1661](https://github.com/kalonji-tools/purba/pull/1661) found that [the spec](https://github.com/kalonji-tools/purba/issues/1656#issuecomment-7895334316) shows results with no command, and that some of its claims are wrong. This comment holds the commands and their output, and replaces each wrong claim. The probe ran again in a clone of `main`, at the same two commits.

### Replaced

1. **A7.** [Its first replacement](https://github.com/kalonji-tools/purba/issues/1656#issuecomment-7895651970) said: "Three lines on `main` turn false: L93, L94 and L96 of that record." That is wrong, because two more lines name what `typos` leaves out: [L43 of `a-gate-owns-the-mechanical.md`](https://github.com/kalonji-tools/purba/blob/4fc8e3626f0e3c7c384058e67e29cd28e43b83da/docs/decisions/a-gate-owns-the-mechanical.md?plain=1#L43) and [L36 of `the-glossary-stays-open-and-a-gate-rewrites-each-word-it-avoids.md`](https://github.com/kalonji-tools/purba/blob/4fc8e3626f0e3c7c384058e67e29cd28e43b83da/docs/decisions/the-glossary-stays-open-and-a-gate-rewrites-each-word-it-avoids.md?plain=1#L36). The first replacement read only the record of `lint:links`.

   **A7, replaced.** Five lines on `main` turn false: L93, L94 and L96 of `an-unpublished-comment-carries-what-no-other-location-carries.md`, and the two lines above. Each names what a read leaves out, and this change leaves out `docs/evidence/` too. [Pull request 1661](https://github.com/kalonji-tools/purba/pull/1661), plan steps 8 and 11, rewrites them. The one "throwaway prototype" on `main` names no branch, and it stays.
2. **The dead links.** The spec said twice that `lint:links` refused 42 links "in the copies of 6 records": in the draft's Context and in the table of the probe. That is wrong. The 42 links sit in 3 copies, in the folders of 3 records. 6 is the count of folders that the dead links point into. **Replaced:** 42 dead links, in the copies of 3 records.
3. **The CR byte.** The spec said under "Not checked" that "0 of the 234 copies hold one". That is wrong. 2 copies hold a CR byte, and both are gzip files. Git stores each one as the same blob as its source. **Replaced:** no text copy holds a CR byte, and the 2 gzip copies keep their bytes.
4. **The other hooks.** The table of the probe said that "the 11 other builtin hooks" pass. The probe ran 10 of them. The 11th, `no-commit-to-branch`, reads no file. **Replaced:** the 10 other builtin hooks that read a file pass.

<details><summary>The grep of A7: 76 lines name a tool that this change narrows, and 2 more lines turn false</summary>

```bash
pat='typos|trailing-whitespace|end-of-file-fixer|editorconfig-checker|`ec`|lint:links|check-links|shfmt|shellcheck|lint:shell|fmt:shell|lint:style'
git grep -n -E "$pat" 4fc8e362 -- '*.md' | wc -l    # 76
git grep -n -E "$pat" 4fc8e362 -- '*.md' | grep -c -i -E 'every|each|all |any |except|left out|leaves? out|reads? (the|a|every)|whole'   # 48, each read
```

The matcher finds a line that names a tool. The three rows of `lint:links` name a leg, not a tool, so the first replacement found them by reading their record. A line turns false here when it names what a read leaves out, and this change leaves out more. These lines name no such thing, so they stay, by judgement:

- `a-link-whose-server-does-not-answer-passes-the-link-gate-with-a-warning.md` L5: "reads each web link in a file that a branch changes". It never named the generated files that the leg already left out.
- `an-interrupt-stops-the-run-and-a-second-one-exits-at-once.md` L41: the reason that a Considered Option lost.
- `a-normalisers-style-is-chosen-for-the-human-who-reads-the-code.md` L33 and `a-gate-owns-the-mechanical.md` L98: "`shfmt` rewrites every shell script" under a style of tabs. A copy is not a script of purba.
- `purba-writes-its-scripts-in-bash-until-purba-can-test-them.md` L94: "`editorconfig-checker` reads every tracked file". It still reads each copy.

</details>

<details><summary>The commands: <code>build.sh</code> makes the 234 copies, ⚠️ <b>In breach: <a href="https://github.com/kalonji-tools/purba/pull/1661#issuecomment-7896786200">post pass 2, C2</a>.</b> <code>hooks.sh</code> runs each hook and lint, and <code>rerun.sh</code> runs both at the two commits</summary>

`/tmp/1654/side.tsv` holds one row for each record link to a commit outside `main`, from [the probe of the move](https://github.com/kalonji-tools/purba/issues/1654#issuecomment-7894650398). Home paths are shortened to `~`.

```bash
#!/usr/bin/env bash
# #1656 probe: build the copies the move (#1657) would make, in a scratch clone of
# origin/main, so each hook and lint can be run on them. Reads /tmp/1654/side.tsv
# (kind anchor size sha path record branches), made on origin/main 4fc8e362.
set -euo pipefail
src=~/Projects/kalonji-tools/purba
out=/tmp/1656
clone=$out/clone
rm -rf "$clone"
git clone -q --shared "$src" "$clone"
cd "$clone"
git checkout -q --detach "$(git -C "$src" rev-parse origin/main)"
echo "clone at $(git rev-parse HEAD)"
: >"$out/copies.tsv" # copy-path sha path anchor
while IFS=$'\t' read -r kind anchor _size sha path rec _brs; do
  [[ $kind == blob || $kind == tree ]] || continue
  dir=docs/evidence/$(basename "$rec" .md)
  mkdir -p "$dir"
  full=$(git -C "$src" rev-parse "$sha^{commit}")
  if [[ $kind == blob ]]; then
    name=$(basename "$path")
    if [[ $anchor == none ]]; then
      git -C "$src" show "$full:$path" >"$dir/$name"
    else
      a=${anchor#L}; a=${a%%-*}; b=${anchor##*-L}; b=${b#L}
      git -C "$src" show "$full:$path" | sed -n "${a},${b}p" >"$dir/$name.$anchor"
      name=$name.$anchor
    fi
    printf '%s\t%s\t%s\t%s\n' "$dir/$name" "$sha" "$path" "$anchor" >>"$out/copies.tsv"
  else
    while IFS= read -r f; do
      case "$f" in *.py | *.sh) continue ;; esac
      rel=$(basename "$path")/${f#"$path"/}
      mkdir -p "$dir/$(dirname "$rel")"
      git -C "$src" show "$full:$f" >"$dir/$rel"
      printf '%s\t%s\t%s\t%s\n' "$dir/$rel" "$sha" "$f" folder >>"$out/copies.tsv"
    done < <(git -C "$src" ls-tree -r --name-only "$full" -- "$path")
  fi
done </tmp/1654/side.tsv
sort -u -o "$out/copies.tsv" "$out/copies.tsv"
echo "copies: $(cut -f1 "$out/copies.tsv" | sort -u | wc -l) files in $(ls docs/evidence | wc -l) record folders, $(du -sb docs/evidence | cut -f1) bytes"
git add -A docs/evidence
git -c user.name=probe -c user.email=probe@invalid commit -q --no-verify -m 'probe: copies'
echo "committed $(git rev-parse --short HEAD)"
```

```bash
#!/usr/bin/env bash
# #1656 probe: run each prek hook of origin/main's prek.toml on the copies alone,
# and say per hook how many copies it changes and whether it refuses them.
# Then run the lints that read the whole tree. Needs build.sh first.
set -uo pipefail
cd /tmp/1656/clone
mapfile -t files < <(cut -f1 "${LIST:-/tmp/1656/copies.tsv}")
echo "head $(git rev-parse --short HEAD), ${#files[@]} copies"
hooks=(trailing-whitespace end-of-file-fixer check-toml check-yaml check-merge-conflict
  check-added-large-files detect-private-key check-vcs-permalinks check-case-conflict
  check-illegal-windows-names check-executables-have-shebangs
  check-shebang-scripts-are-executable typos editorconfig-checker shellcheck shfmt)
for h in "${hooks[@]}"; do
  log=/tmp/1656/hook-$h.log
  mise exec -- prek run "$h" --files "${files[@]}" >"$log" 2>&1
  rc=$?
  changed=$(git diff --name-only -- docs/evidence | wc -l)
  [[ $changed -eq 0 ]] || git diff --name-only -- docs/evidence >"/tmp/1656/changed-$h.txt"
  git diff --stat -- docs/evidence | tail -1 >"/tmp/1656/stat-$h.txt"
  git checkout -q -- docs/evidence
  printf '%-38s exit %s   copies changed %s\n' "$h" "$rc" "$changed"
done
echo '--- lints (PURBA_BASE=HEAD, so lint:links reads no address on the network)'
for t in lint:style lint:links lint:readers lint:gates lint:placement lint:shell lint:records; do
  PURBA_BASE=HEAD mise run "$t" >"/tmp/1656/${t/:/-}.log" 2>&1
  printf '%-38s exit %s\n' "$t" "$?"
done
```

```bash
#!/usr/bin/env bash
# Re-run the probe of the spec of #1656 at its two commits, to post commands with output.
set -uo pipefail
cd /tmp/1656/clone
git checkout -q --detach 137721e6
echo "== 137721e6 (copies, no exclude)"
bash /tmp/1656/hooks.sh
echo "distinct copies changed by trailing-whitespace, end-of-file-fixer, typos: $(cat /tmp/1656/changed-{trailing-whitespace,end-of-file-fixer,typos}.txt | sort -u | wc -l)"
echo "copies that ec refused: $(sed 's/\x1b\[[0-9;]*m//g' /tmp/1656/lint-style.log | grep -c -E '^docs/evidence/.*:$')"
echo "ec lines 'Line too long' in copies: $(sed 's/\x1b\[[0-9;]*m//g' /tmp/1656/lint-style.log | grep -c -i 'line too long')"
echo "lint:links errors in copies: $(sed 's/\x1b\[[0-9;]*m//g' /tmp/1656/lint-links.log | grep -c -E 'ERROR.*docs/evidence/')"
echo "record folders with a dead link: $(sed 's/\x1b\[[0-9;]*m//g' /tmp/1656/lint-links.log | grep -o -E 'docs/evidence/[^/]+/' | sort -u | wc -l)"
echo "copies that hold a CR byte: $(cut -f1 /tmp/1656/copies.tsv | xargs grep -l $'\r' | wc -l), of them text: $(cut -f1 /tmp/1656/copies.tsv | xargs grep -I -l $'\r' | wc -l)"
cp /tmp/1656/lint-style.log /tmp/1656/lint-style-137.log
cp /tmp/1656/lint-links.log /tmp/1656/lint-links-137.log
git checkout -q --detach 83b90395
echo "== 83b90395 (the excludes, and docs/evidence/zz-probe/tabs.yml)"
{ cat /tmp/1656/copies.tsv; printf 'docs/evidence/zz-probe/tabs.yml\n'; } >/tmp/1656/copies-83b.tsv
LIST=/tmp/1656/copies-83b.tsv bash /tmp/1656/hooks.sh
sed 's/\x1b\[[0-9;]*m//g' /tmp/1656/hook-check-yaml.log | grep -E 'tabs.yml|Failed|Passed' | head -5
git checkout -q --detach 0d3b8c2c
echo "== back at $(git rev-parse --short HEAD)"
```

Then the files that hold each dead link, and the blob of each gzip copy against its source:

```bash
sed 's/\x1b\[[0-9;]*m//g' lint-links-137.log | awk '/^  \[docs\/evidence/{h=$0; next} /\[ERROR\]/{c[h]++} END{for(k in c) print c[k], k}'
cd clone && grep -E '\.gz' /tmp/1656/copies.tsv | while IFS=$'\t' read -r copy sha src anchor; do
  a=$(git rev-parse "137721e6:$copy"); b=$(git -C ~/Projects/kalonji-tools/purba rev-parse "$sha:$src")
  echo "$copy | copy $a | source $b | $([[ -n $a && $a == "$b" ]] && echo SAME || echo DIFFERENT)"
done
```

</details>

<details><summary>The output: at <code>137721e6</code> three hooks change 13 copies, and at <code>83b90395</code> each hook changes 0</summary>

`137721e6` holds the 234 copies on `4fc8e362`, with no exclude. `83b90395` adds the excludes of the spec, and a copy `docs/evidence/zz-probe/tabs.yml` with a tab indent and a line of 150 columns.

```text
== 137721e6 (copies, no exclude)
head 137721e6, 234 copies
trailing-whitespace                    exit 1   copies changed 1
end-of-file-fixer                      exit 1   copies changed 7
check-toml                             exit 0   copies changed 0
check-yaml                             exit 0   copies changed 0
check-merge-conflict                   exit 0   copies changed 0
check-added-large-files                exit 0   copies changed 0
detect-private-key                     exit 0   copies changed 0
check-vcs-permalinks                   exit 0   copies changed 0
check-case-conflict                    exit 0   copies changed 0
check-illegal-windows-names            exit 0   copies changed 0
check-executables-have-shebangs        exit 0   copies changed 0
check-shebang-scripts-are-executable   exit 0   copies changed 0
typos                                  exit 1   copies changed 5
editorconfig-checker                   exit 1   copies changed 0
shellcheck                             exit 0   copies changed 0
shfmt                                  exit 0   copies changed 0
--- lints (PURBA_BASE=HEAD, so lint:links reads no address on the network)
lint:style                             exit 1
lint:links                             exit 1
lint:readers                           exit 0
lint:gates                             exit 0
lint:placement                         exit 0
lint:shell                             exit 0
lint:records                           exit 0
distinct copies changed by trailing-whitespace, end-of-file-fixer, typos: 13
copies that ec refused: 155
ec lines 'Line too long' in copies: 1109
lint:links errors in copies: 42
record folders with a dead link: 8
copies that hold a CR byte: 2, of them text: 0
== 83b90395 (the excludes, and docs/evidence/zz-probe/tabs.yml)
head 83b90395, 235 copies
trailing-whitespace                    exit 0   copies changed 0
end-of-file-fixer                      exit 0   copies changed 0
check-toml                             exit 0   copies changed 0
check-yaml                             exit 1   copies changed 0
check-merge-conflict                   exit 0   copies changed 0
check-added-large-files                exit 0   copies changed 0
detect-private-key                     exit 0   copies changed 0
check-vcs-permalinks                   exit 0   copies changed 0
check-case-conflict                    exit 0   copies changed 0
check-illegal-windows-names            exit 0   copies changed 0
check-executables-have-shebangs        exit 0   copies changed 0
check-shebang-scripts-are-executable   exit 0   copies changed 0
typos                                  exit 0   copies changed 0
editorconfig-checker                   exit 0   copies changed 0
shellcheck                             exit 0   copies changed 0
shfmt                                  exit 0   copies changed 0
--- lints (PURBA_BASE=HEAD, so lint:links reads no address on the network)
lint:style                             exit 0
lint:links                             exit 0
lint:readers                           exit 0
lint:gates                             exit 0
lint:placement                         exit 0
lint:shell                             exit 0
lint:records                           exit 0
check yaml...............................................................Failed
  docs/evidence/zz-probe/tabs.yml: Failed to yaml decode (tabs disallowed within this context (block indentation) at line 2, column 2)
== back at 0d3b8c2c
```

The line "record folders with a dead link: 8" counts each folder name in the log, in the warnings and in the targets of the links too, so it answers nothing. The files that hold the 42 dead links:

```text
21   [docs/evidence/a-failures-kind-is-what-the-part-that-first-sees-it-observes/README.md]:
1   [docs/evidence/a-test-critique-reads-a-changes-tests-before-its-code-is-pushed/test-review-tools.md]:
20   [docs/evidence/a-test-module-imports-no-other-test-framework/unwanted-import.md]:
```

```text
docs/evidence/a-test-module-keeps-its-asserts-under-o/1015-rules-cost/runs/tally.tsv.gz | copy 6500679b8264b6f57c1dc0f1e9dad1d516aa6877 | source 6500679b8264b6f57c1dc0f1e9dad1d516aa6877 | SAME
docs/evidence/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query/files.tsv.gz | copy 116df06d29d29a77ef554b196ea6bee87f351e7c | source 116df06d29d29a77ef554b196ea6bee87f351e7c | SAME
```

`check-yaml` refuses only the probe copy, because YAML takes no tab in an indent. `editorconfig-checker` passes it.

</details>

<details><summary>The pull request at <code>0d3b8c2c</code>, with no copy: each gate exits 0, and <code>prek</code> changes no file</summary>

```bash
GITHUB_TOKEN=… mise run lint      # exit 0, the online leg of lint:links too
mise run test:shell               # exit 0, 1..748, no "not ok"
mise exec -- prek run --files $(git diff --name-only 4fc8e362 0d3b8c2c)   # 11 files, exit 0
git status --short | wc -l        # 0
```

[CI at `0d3b8c2c`](https://github.com/kalonji-tools/purba/actions/runs/50687923710) passes.

</details>

Assisted-by: Claude:claude-opus-5-5

