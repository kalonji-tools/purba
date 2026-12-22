## Resolved

[The findings](https://github.com/kalonji-tools/purba/issues/1650#issuecomment-7893317043) are posted to this issue. No branch was made.

The surveyed projects keep evidence past its branch in three ways:

1. **Copy the result into text that lasts.** Rust's lang team posts the findings on the tracking issue, then removes the code.
2. **Keep a ref that the host keeps.** Go keeps 31 `dev.*` branches, and GitHub keeps the commits of a closed pull request.
3. **Archive the files and leave a signpost.** Kubernetes moved its old design proposals to an archived repository.

PEPs and Go proposals keep small evidence beside the proposal, in the proposal's repository. 20 of 85 PEP links into fork branches now answer 404.
The findings choose none of the three. [What must the home of a branch's evidence guarantee, and which branches does it cover?](https://github.com/kalonji-tools/purba/issues/1647) weighs them.

The session that filed this issue checked 5 claims again on 2026-12-20:
`python/peps` holds `peps/pep-0418/bench_time.c` · `golang/proposal` holds `design/68578/spinbit.tla` · `kubernetes/design-proposals-archive` is archived · `golang/go` has 31 `dev.*` branches · `python/cpython` pull request 3534 is closed, unmerged, and its head repository is deleted.

Assisted-by: Claude:claude-opus-5-5
