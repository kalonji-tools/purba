### Probe: the wordings of criteria 3, 5 and 6 in the 28 prompts

Run in the worktree of this branch, after `git fetch origin` on 2026-12-11, with `main` at `dacb290c`. The first command reads each `RATER_PROMPT` path once, from the first `proto/*` branch that holds it, as the probe in the issue's body does. Each line of the counts is cut at 150 characters.

```text
$ for b in $(git branch -r --format='%(refname:short)' | grep '^origin/proto/'); do git ls-tree -r --name-only "$b" | grep RATER_PROMPT | sed "s|^|$b:|" || true; done | sort -t: -k2,2 -u > prompts.txt; wc -l < prompts.txt
28
$ for n in 3 5 6; do echo "== criterion $n"; while read -r p; do git show "$p" | grep -E "^$n\. \*\*" | cut -c1-150; done < prompts.txt | sort | uniq -c | sort -rn; done
== criterion 3
     24 3. **Ease of use** — writing and changing tests: do this for real in each version — add one new case to the `test_format` cases (message "g", format "
      3 3. **Ease of use** — writing and changing tests: do this for real in each version — add one new case to the `test_exists_required` cases (path "/3/upd
      1 3. **Ease of use** — writing and changing tests: do this for real in each version — add one new check to the `tail` test (`tail(2, iter("ABC"))` gives
== criterion 5
     21 5. **Complexity of the implementation** — what the form/framework itself must be to support this (for the two ports: read their framework or runner co
      7 5. **Complexity of the implementation** — what the form/framework itself must be to support this (for the ports: read their framework or runner code w
== criterion 6
     24 6. **Minimum working test** — write, in each version, the smallest passing test that checks that `logger.add(writer, format="{message}")` followed by 
      3 6. **Minimum working test** — write, in each version, the smallest passing test that checks that an anonymous `GET /` on the app, with its test databa
      1 6. **Minimum working test** — write, in each version, the smallest passing test that checks that each window that `sliding_window(2, iter([1, 2, 3, 4]
```

Criteria 3 and 6 name a task on the ported test: loguru's `test_format`, flaskr's `test_exists_required` and toolz's `tail`. Criterion 5 says "the two ports" or "the ports".
