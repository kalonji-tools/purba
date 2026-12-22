## The probe

Head: `ee8ac2725ae76f8ca233c4e926be03332b577770`, `main`.

```console
$ git grep -l -E '^\| *fact *\| *source' ee8ac27 -- docs/decisions | wc -l
58
$ git ls-tree --name-only ee8ac27 docs/decisions/ | grep -vc template
118
$ git grep -n -iE 'fact *\| *source' ee8ac27 -- docs/decisions/.template.md AGENTS.md CONTEXT.md docs/agents scripts .config; echo "exit $?"
exit 1
$ git grep -l -wiE 'probe|probes|probed' ee8ac27 -- docs/decisions | wc -l
18
$ git show ee8ac27:CONTEXT.md | grep -c -E '^### (Claim|Probe)$'
0
```

The third command reads only the literal table header.
A file that states the rule in other words escapes it.

Assisted-by: Claude:claude-opus-5-5
