# How bots lay out a long pull request comment, and whether a link to a heading works in one

This file answers [#1358](https://github.com/kalonji-tools/purba/issues/1358).
It is never merged.

## Answer

The surveyed bots open their comment with a short verdict: a heading with the tool name, then one to three result lines or a table of results.
The detail comes after the verdict, and most of the tools put the long detail in `<details>` folds.
No surveyed bot opens with a table of contents or with links to headings in the same comment.
Each tool keeps a fixed order of parts, set by a template or a config. A part with no data is usually left out, so the set of parts is not always the same.
Five of the six tools edit one comment in place on each run, and find it again by a hidden marker or a stored id. Codecov and Danger can be set to post a new comment instead.

A link to a heading does not work in a GitHub pull request or issue comment.
GitHub gives a heading in a comment no `id`. A link `[x](#the-breaches)` changes the address, but the page does not move.
A link works only to an explicit HTML anchor that the comment itself writes, for example `<a id="breaches"></a>`.
GitHub renames that anchor to `user-content-breaches`, and the link must use the renamed form `#user-content-breaches`. The short form `#breaches` does not move the page.
A link to an explicit anchor inside a closed `<details>` opens the fold and moves the page to it, in headless Chromium 158.
A link to the comment itself, `#issuecomment-<id>`, also works.

The person decides the layout. This file gives only the evidence.

The tiers: [A] a probe in this file ran it, or a line of code or documentation at the cited version says it. [B] a primary source says it, but no line was pinned. [C] not established (unmeasured). A claim marked "judgment" is my reading, not a measurement.

### The tools, side by side

| tool | version read | what opens the comment | order of the rest | folds in `<details>` | same parts each time | one comment or new |
|---|---|---|---|---|---|---|
| Codecov | `codecov/umbrella` at `5c223bd` | `## Codecov Report`, then one result line per check | header, then the middle parts (diff, flags, files, components, footer) in the order of the `layout` config | yes, all middle parts in one fold "Additional details and impacted files", if `hide_comment_details` is true | yes, set by `layout`; the code forces a header in | edits one (`behavior: default`); `new` deletes and posts; `spammy` always posts |
| Danger JS | 14.1.0 | a table "Fails", then "Warnings", then "Messages" | the three tables, then free markdown from the Dangerfile, then a signature | no fold in the template; a Dangerfile can write one in its markdown | no: an empty table is left out | edits one by default; `--newComment` posts a new one |
| Renovate | 45.6.6 | a sentence "This PR contains the following updates:" and a table of updates | header, table, warnings, notes, release notes, config, controls, footer (`prBodyTemplate`) | yes, each package's release notes fold | order fixed by `prBodyTemplate`; an empty part is left out (judgment) | the long text is the PR body, which Renovate rewrites; a comment with a topic is edited in place |
| CodeRabbit | real comments, 2026-11 | a link to the review, then `### Walkthrough` with a short prose summary | Walkthrough, Changes table, then folds: merge risk, pre-merge checks, finishing touches, review info | yes, most parts after Changes | yes in the two comments compared; the number of check folds differs | edits one summary comment (created 06:39, updated 09:21) |
| python-coverage-comment-action | v4.7 | `## Coverage report`, then badges for the coverage change | badges, a failure message if any, a summary, then the file table | yes, the file table and the footer in one fold "Click to see where and how coverage changed" | title and badges always; the file table only when files changed | edits one comment that holds its marker; else posts |
| SonarQube Cloud | real comment, 2026-12-01 | `##` with a quality gate badge and "Quality Gate passed" | "Issues" lines, then "Measures" lines, then a link to the analysis | no | yes in the comment read | unmeasured |

### What the tools share

- The verdict comes first. Codecov puts one line per check under its heading. python-coverage-comment-action puts badges. Danger puts the "Fails" table first. SonarQube Cloud puts the gate result in the heading itself.
- The long part folds. Codecov, Renovate, CodeRabbit and python-coverage-comment-action each fold the part that grows with the change: the file table, the release notes, the review details.
- The way to detail is a link out of the comment. Codecov, SonarQube Cloud and CodeRabbit link each result to their own web page. python-coverage-comment-action links each missing line to the diff, and sends a truncated report to the workflow summary page. No surveyed tool links from one part of the comment to another part of the same comment (judgment, from the six comments and templates read).
- The size limit is real. GitHub limits a comment to 65,536 characters. python-coverage-comment-action caps its file table at 25 files for this reason. Renovate truncated the body of [renovatebot/renovate#48511](https://github.com/renovatebot/renovate/pull/48511) and says so in a note at the top.

## Codecov

What opens the comment, from a real comment on [getsentry/sentry#105420](https://github.com/getsentry/sentry/pull/105420#issuecomment-3686968505), created 2025-12-23T15:08:45Z and updated 2025-12-23T16:35:55Z [A]:

```
## [Codecov](https://app.codecov.io/gh/getsentry/sentry/pull/105420?...) Report
:white_check_mark: All modified and coverable lines are covered by tests.
:white_check_mark: All tests successful. No failed tests found.

<details><summary>Additional details and impacted files</summary>
... a coverage diff table ...
</details>
```

The order. [`sections.py` L48-87](https://github.com/codecov/umbrella/blob/5c223bde6a57b530f23fa1505fee49c7111ce167/apps/worker/services/notification/notifiers/mixins/message/sections.py#L48-L87) reads the `layout` config as a comma list. It inserts `condensed_header` first if no header is in the list. It sorts each part into an upper list (header, new files), a middle list (flags, diff, files, reach, announcements, components, footer) and a lower list (new footer) [A].

The fold. [`message/__init__.py` L114-133](https://github.com/codecov/umbrella/blob/5c223bde6a57b530f23fa1505fee49c7111ce167/apps/worker/services/notification/notifiers/mixins/message/__init__.py#L114-L133) writes the whole middle list inside one `<details><summary>Additional details and impacted files</summary>` when the message is compact [A]. [`helpers.py` L386-391](https://github.com/codecov/umbrella/blob/5c223bde6a57b530f23fa1505fee49c7111ce167/apps/worker/services/notification/notifiers/mixins/message/helpers.py#L386-L391) makes it compact when `hide_comment_details` is true, on GitHub and GitLab only. Its comment says "bitbucket doesnt support <details/>" [A].

One comment or new. [`comment/__init__.py` L156-170](https://github.com/codecov/umbrella/blob/5c223bde6a57b530f23fa1505fee49c7111ce167/apps/worker/services/notification/notifiers/comment/__init__.py#L156-L170) picks the behavior: `default` edits the comment if it exists (L181-202), `once` edits but skips if the comment was deleted, `new` deletes the old comment and posts (L261-284), and `spammy` always posts (L308-309) [A]. The [documentation](https://docs.codecov.com/docs/pull-request-comments) lists `default`, `once` and `new`, and recommends `layout: "condensed_header, condensed_files, condensed_footer"` [B]. The sentry comment has an `updated_at` 87 minutes after its `created_at`, so it was edited in place [A].

## Danger JS

What opens the comment, from a real comment on [artsy/eigen#14620](https://github.com/artsy/eigen/pull/14620#issuecomment-7280942108) [A]:

```
<!--
  0 failure:
  1 warning:  ✅ **No changelog ...
  DangerID: danger-id-Danger;
-->
<table> ... <th ...>Warnings</th> ... ✅ **No changelog changes** ... </table>
<p align="right">
  Generated by :no_entry_sign: <a href="https://danger.systems/js">dangerJS</a> against 214dccbe...
</p>
```

The order. [`githubIssueTemplate.ts` L118-131](https://github.com/danger/danger-js/blob/14.1.0/source/runner/templates/githubIssueTemplate.ts#L118-L131) writes a hidden summary with the `DangerID`, then the tables "Fails", "Warnings" and "Messages", then each markdown block from the Dangerfile, then a signature [A]. [L12-14](https://github.com/danger/danger-js/blob/14.1.0/source/runner/templates/githubIssueTemplate.ts#L12-L14) return an empty string for a table with no violations, so an empty part is left out [A].

The fold. The template writes no `<details>` [A]. A Dangerfile's own markdown can hold any HTML (judgment).

One comment or new. [`Executor.ts` L328-331](https://github.com/danger/danger-js/blob/14.1.0/source/runner/Executor.ts#L328-L331) calls `createComment` if `newComment` is set, else `updateOrCreateComment` [A]. [`sharedDangerfileArgs.ts` L32-35](https://github.com/danger/danger-js/blob/14.1.0/source/commands/utils/sharedDangerfileArgs.ts#L32-L35) describe `newComment`: "Makes Danger post a new comment instead of editing its previous one", and `removePreviousComments`: "Removes all previous comment and create a new one in the end of the list" [A]. The `DangerID` in the hidden summary lets Danger find its own comment (judgment, from the call signature `updateOrCreateComment(dangerID, comment)`).

## Renovate

Renovate's long text is the body of the pull request that it opens, not a comment. Its comments are short notices. The body is included because it is the longest bot text in the survey.

What opens the body, from [renovatebot/renovate#48511](https://github.com/renovatebot/renovate/pull/48511), 49,984 characters [A]:

```
> [!NOTE]
> This PR body was truncated due to platform limits.

This PR contains the following updates:

| Package | Type | Update | Change |
...
---
### Release Notes
<details>
<summary>nodejs/node (node)</summary>
...
---
### Configuration
...
 - [ ] <!-- rebase-check -->If you want to rebase/retry this PR, check this box
```

The order. [`options/index.ts` L2941-2947](https://github.com/renovatebot/renovate/blob/45.6.6/lib/config/options/index.ts#L2941-L2947) sets the default `prBodyTemplate`: `{{{header}}}{{{table}}}{{{warnings}}}{{{notes}}}{{{changelogs}}}{{{configDescription}}}{{{controls}}}{{{footer}}}` [A].

The fold. [`hbs-template.ts` L1-8](https://github.com/renovatebot/renovate/blob/45.6.6/lib/workers/repository/update/pr/changelog/hbs-template.ts#L1-L8) opens `### Release Notes` and a `<details>` per package, with the package as the `<summary>` [A].

One comment or new. [`github/index.ts` L1842-1880](https://github.com/renovatebot/renovate/blob/45.6.6/lib/modules/platform/github/index.ts#L1842-L1880): `ensureComment` writes a comment with a topic as `### ${topic}`, looks for an existing comment that starts with that heading, and edits it (L1880) or adds a new one (L1874) [A].

## CodeRabbit

What opens the comment, from a real summary comment on [authelia/authelia#13985](https://github.com/authelia/authelia/pull/13985#issuecomment-7270877388), 10,929 characters, created 2026-11-30T06:39:42Z and updated 2026-11-30T09:21:48Z [A]:

```
<!-- This is an auto-generated comment: summarize by coderabbit.ai -->
<a href="https://app.coderabbit.ai/change-stack/...">...</a>
No actionable comments were generated in the recent review.
### Walkthrough
The change validates forwarded host, protocol, and original-URL values before use. ...
### Changes
**Forwarded URL and template safety**
|Layer / File(s)|Summary|
...
<details><summary><strong>Merge Risk:</strong> ...</summary> ... </details>
<details><summary><strong>Pre-merge checks: ...</strong></summary>
| Check name | Status | Explanation |
...
<details><summary><strong>Full details: Title check</strong></summary> ... </details>
...
<details><summary><strong>Finishing Touches</strong></summary> ... </details>
<details><summary> ... Recent review info</summary> ... </details>
```

The order. Hidden markers split the comment into parts: `review_stack_entry`, `recent_review_status`, `walkthrough`, `final_review_risk`, `pre_merge_checks_walkthrough`, `finishing_touch_checkbox`, `recent_review` [A, from the comment source]. The comments on [#13984](https://github.com/authelia/authelia/pull/13984#issuecomment-7264524939) and [#13979](https://github.com/authelia/authelia/pull/13979#issuecomment-7256011294) have the same headings in the same order. They differ in the number of "Full details" folds, one per check [A].

The fold. Each part after Changes is a `<details>`. A fold can hold folds: "Pre-merge checks" holds one "Full details" fold per check [A]. The [configuration reference](https://docs.coderabbit.ai/reference/configuration) says `reviews.collapse_walkthrough` (default true) will "Wrap the walkthrough in a Markdown collapsible section" [B]. In the authelia comments the walkthrough is not folded. The authelia repository holds no `.coderabbit.yaml` at `3f8791e`, so its setting lives outside the repository [C, unmeasured].

One comment or new. Each of the 12 authelia pull requests checked has one CodeRabbit comment. The comment on #13985 was updated 2 h 42 min after it was created, so it is edited in place [A]. CodeRabbit posts its line findings as a separate review, not in this comment (judgment, from "No actionable comments were generated in the recent review").

## python-coverage-comment-action

What opens the comment, from a real comment on [py-cov-action/python-coverage-comment-action#780](https://github.com/py-cov-action/python-coverage-comment-action/pull/780#issuecomment-6992034482) [A]:

```
## Coverage report

<img title="Coverage for the whole project went from 99.85% to 99.85%" src="...Coverage%20evolution..."> <img title="100% of the statement lines added by this PR are covered" src="...PR%20Coverage...">

_This PR does not seem to contain any modification to coverable code._

<!-- This comment was produced by python-coverage-comment-action -->
```

The order. [`comment.md.j2` L1](https://github.com/py-cov-action/python-coverage-comment-action/blob/v4.7/coverage_comment/template_files/comment.md.j2#L1) writes `## Coverage report`. The badges, a failure message, and a summary of statements and missing lines follow. The file table comes last (L124-271) [A].

The fold. [L129](https://github.com/py-cov-action/python-coverage-comment-action/blob/v4.7/coverage_comment/template_files/comment.md.j2#L129) opens `<details><summary>Click to see where and how coverage changed</summary>`. The fold holds the file table, the truncation note (L260) and the footer (L268), and closes at L271 [A]. The comment on [#777](https://github.com/py-cov-action/python-coverage-comment-action/pull/777#issuecomment-6775053721) shows the fold with a table of three files [A].

The bound. The [README L496-502](https://github.com/py-cov-action/python-coverage-comment-action/blob/v4.7/README.md?plain=1#L496-L502) sets `MAX_FILES_IN_COMMENT: 25`, and says "the higher the risk that it reaches GitHub's maximum comment size limit of 65536 characters" [A]. L260 of the template tells the reader that the report is truncated and that the full report is on the workflow summary page [A].

One comment or new. [`github.py` L181-209](https://github.com/py-cov-action/python-coverage-comment-action/blob/v4.7/coverage_comment/github.py#L181-L209) looks for a comment by the same login that holds the marker. It patches that comment (L202), or posts a new one (L209) [A]. The [README L33-35](https://github.com/py-cov-action/python-coverage-comment-action/blob/v4.7/README.md?plain=1#L33-L35) says: "If a comment had already previously be written, it will be updated" [A].

## SonarQube Cloud

What opens the comment, from a real comment on [redhat-developer/rhdh-operator#4248](https://github.com/redhat-developer/rhdh-operator/pull/4248#issuecomment-7308752223), 1,738 characters [A]:

```
## [![Quality Gate Passed](...qg-passed-20px.png 'Quality Gate Passed')](https://sonarcloud.io/dashboard?...) **Quality Gate passed**
Issues
![](...passed-16px.png '') [0 New issues](https://sonarcloud.io/project/issues?...)
![](...accepted-16px.png '') [0 Accepted issues](...)

Measures
![](...passed-16px.png '') [0 Security Hotspots](...)
![](...passed-16px.png '') [0.0% Coverage on New Code](...)
![](...passed-16px.png '') [0.0% Duplication on New Code](...)

[See analysis details on SonarQube Cloud](https://sonarcloud.io/dashboard?...)
```

The comment is an index: each line is a result with a link to its detail on the SonarQube Cloud site. It has no `<details>` [A].

One comment or new. [rhdh-operator#4243](https://github.com/redhat-developer/rhdh-operator/pull/4243) has 4 commits and one SonarQube Cloud comment, with `updated_at` equal to `created_at`. So the bot does not post one comment per commit there, but this does not show whether it edits, or deletes and posts again [C, unmeasured].

## The anchor probe

The question: does a link to a heading work in a GitHub comment, and what is the form of its anchor?

### Probe 1: headings in a comment get no id

The scratch comment, posted as `snregales-agent` on this issue (comment id `7308567111`):

```markdown
Scratch probe for this issue. It is deleted after the probe.

## Index

- [to the second heading](#the-breaches)
- [to the heading in details](#folded-detail)
- [to a heading with a number](#records-2-of-3)

## The breaches

Text.

<details>
<summary>Folded part</summary>

### Folded detail

Text inside details.

</details>

## Records: 2 of 3

Text.
```

Command and output [A]:

```
$ gh api repos/kalonji-tools/purba/issues/comments/7308567111 \
    -H 'Accept: application/vnd.github.html+json' --jq .body_html
<p dir="auto">Scratch probe for this issue. It is deleted after the probe.</p>
<h2 dir="auto">Index</h2>
<ul dir="auto">
<li><a href="#the-breaches">to the second heading</a></li>
<li><a href="#folded-detail">to the heading in details</a></li>
<li><a href="#records-2-of-3">to a heading with a number</a></li>
</ul>
<h2 dir="auto">The breaches</h2>
<p dir="auto">Text.</p>
<details>
<summary>Folded part</summary>
<h3 dir="auto">Folded detail</h3>
<p dir="auto">Text inside details.</p>
</details>
<h2 dir="auto">Records: 2 of 3</h2>
<p dir="auto">Text.</p>
```

No heading has an `id`, and no `user-content-` id occurs. The `href` stays as written.

The web page is the same. A headless Chromium 158 ran the page's JavaScript, and the DOM still had no id on the headings [A]:

```
$ chromium --headless --no-sandbox --disable-gpu --virtual-time-budget=15000 \
    --dump-dom 'https://github.com/kalonji-tools/purba/issues/1358' > dom.html
$ grep -o '<h[23][^>]*>\(The breaches\|Folded detail\|Records: 2 of 3\|Index\)' dom.html
<h2 dir="auto">Index
<h2 dir="auto">The breaches
<h3 dir="auto">Folded detail
<h2 dir="auto">Records: 2 of 3
$ grep -o 'user-content-[a-z0-9-]*' dom.html | sort -u
(no output)
```

The pull request page is the same. The DOM of [purba#1353](https://github.com/kalonji-tools/purba/pull/1353) gives no id to the headings of its post pass comment [A]:

```
$ chromium --headless ... --dump-dom 'https://github.com/kalonji-tools/purba/pull/1353' > pr1353.html
$ grep -o '<h[234][^>]*>[^<]\{0,40\}' pr1353.html | grep -v class | head -8
<h2 dir="auto">What you must decide
<h2 dir="auto">Implementation plan
<h2 dir="auto">The run of the mutant, plan step 3
<h2 dir="auto">Test critique of
<h3 dir="auto">Records
<h3 dir="auto">A behaviour that no test checks
<h3 dir="auto">A repeat
<h3 dir="auto">A wrong layer
$ grep -o 'id="user-content-[^"]*"' pr1353.html | head -3
(no output)
```

The control: a file in the repository does get an anchor per heading. So the probe can see an id when GitHub emits one [A]:

```
$ gh api repos/kalonji-tools/purba/readme -H 'Accept: application/vnd.github.html+json' | grep -B1 -A1 'href="#status"'
<div class="markdown-heading" dir="auto"><h2 class="heading-element" dir="auto">Status</h2><a id="user-content-status" class="anchor" aria-label="Permalink: Status" href="#status">...
```

GitHub's [documentation](https://github.com/github/docs/blob/e350b34925a57614128545a48f95ba18627dd84f/content/get-started/writing-on-github/getting-started-with-writing-and-formatting-on-github/basic-writing-and-formatting-syntax.md?plain=1#L127-L135) describes section links for "a heading in a file you are editing". It does not say whether they work in a comment [A].

### Probe 2: an explicit anchor survives, with a prefix

The same comment, edited to add explicit anchors and three control links:

```markdown
## Index

- [to the second heading](#the-breaches)
- [to an explicit id](#breaches-id)
- [to an explicit name](#breaches-name)
- [to an explicit id in details](#folded-id)
- [control: to the prefixed id](#user-content-breaches-id)
- [control: to the prefixed id in details](#user-content-folded-id)
- [control: to this comment](#issuecomment-7308567111)

<a id="breaches-id"></a><a name="breaches-name"></a>
## The breaches

Text.

<details>
<summary>Folded part</summary>

<a id="folded-id"></a>
### Folded detail

Text inside details.

</details>
```

The rendered HTML, lines with an `href`, `id` or `name` [A]:

```
$ gh api repos/kalonji-tools/purba/issues/comments/7308567111 \
    -H 'Accept: application/vnd.github.html+json' --jq .body_html > probe2.html
$ grep -n 'href=\|id=\|name=' probe2.html
4:<li><a href="#the-breaches">to the second heading</a></li>
5:<li><a href="#breaches-id">to an explicit id</a></li>
6:<li><a href="#breaches-name">to an explicit name</a></li>
7:<li><a href="#folded-id">to an explicit id in details</a></li>
8:<li><a href="#user-content-breaches-id">control: to the prefixed id</a></li>
9:<li><a href="#user-content-folded-id">control: to the prefixed id in details</a></li>
10:<li><a href="#issuecomment-7308567111">control: to this comment</a></li>
12:<p dir="auto"><a id="user-content-breaches-id"></a><a name="user-content-breaches-name"></a></p>
17:<p dir="auto"><a id="user-content-folded-id"></a></p>
```

GitHub adds `user-content-` to the `id` and to the `name`, but not to the `href`.

### Probe 3: which links move the page

A Node script drove headless Chromium 158 through the DevTools protocol, logged out, with a 1280 by 800 window. For each link, it loaded the issue page, waited, scrolled to the top, clicked the link in the comment, waited 2 s, and read `scrollY`, the hash, the target element and `details.open`.

The core of the script:

```js
await send('Page.navigate', { url: 'https://github.com/kalonji-tools/purba/issues/1358' });
await sleep(12000);
const out = await evalJs(`(async () => {
  window.scrollTo(0, 0);
  const a = [...document.querySelectorAll('a')].find(x => x.getAttribute('href') === HREF);
  const before = window.scrollY;
  a.click();
  await new Promise(r => setTimeout(r, 2000));
  const d = document.querySelector('details');
  const t = document.getElementById(location.hash.slice(1));
  const h = [...document.querySelectorAll('h2')].find(x => x.textContent === 'The breaches');
  return { href: HREF, before, after: window.scrollY, hash: location.hash, detailsOpen: d.open,
    targetExists: !!t, targetTop: t && Math.round(t.getBoundingClientRect().top),
    breachesHeadingTop: Math.round(h.getBoundingClientRect().top) };
})()`);
```

Output, with a 12 s wait after the load. Each prefixed link ran three times, with the same result each time [A]:

```
{"href":"#user-content-breaches-id","after":1353,"hash":"#user-content-breaches-id","detailsOpen":false,"targetExists":true,"targetTop":350,"breachesHeadingTop":358}
{"href":"#user-content-folded-id","after":1436,"hash":"#user-content-folded-id","detailsOpen":true,"targetExists":true,"targetTop":406,"breachesHeadingTop":275}
(the two lines above, three times each)
{"href":"#the-breaches","after":0,"hash":"#the-breaches","detailsOpen":false,"targetExists":false,"targetTop":null,"breachesHeadingTop":1711}
{"href":"#breaches-id","after":0,"hash":"#breaches-id","detailsOpen":false,"targetExists":false,"targetTop":null,"breachesHeadingTop":1711}
```

An earlier run with a 9 s wait also gave these lines [A]:

```
{"href":"#breaches-name","before":0,"after":0,"hash":"#breaches-name","detailsOpen":false}
{"href":"#folded-id","before":0,"after":0,"hash":"#folded-id","detailsOpen":false}
{"href":"#issuecomment-7308567111","before":0,"after":1353,"hash":"#issuecomment-7308567111","detailsOpen":false}
```

In the 9 s runs, each prefixed link once failed to move the page while the other moved it. The page was still loading. With the 12 s wait, the results did not change across runs.

What the probe shows:

| link | target exists | page moves | fold opens |
|---|---|---|---|
| `#the-breaches` (heading text) | no | no | n/a |
| `#breaches-id` (explicit `id`, as written) | no | no | n/a |
| `#breaches-name` (explicit `name`, as written) | no | no | n/a |
| `#folded-id` (explicit `id` in a fold, as written) | no | no | no |
| `#user-content-breaches-id` | yes | yes, the heading is 358 px from the top | n/a |
| `#user-content-folded-id` | yes | yes, the anchor is 406 px from the top | yes |
| `#issuecomment-7308567111` | yes | yes, the comment is 18 px from the top | n/a |

The scratch comment `7308567111` was deleted after the probe. The check after the delete:

```
$ gh api repos/kalonji-tools/purba/issues/comments/7308567111
{"message":"Not Found",...,"status":"404"}
```

### What the probe did not measure

- The click test ran on an issue page. On the pull request page, only the absence of heading ids was measured. A click on an explicit anchor in a pull request comment is unmeasured [C].
- Only headless Chromium 158 ran the clicks. Firefox and Safari are unmeasured. The fold that opens on a link to an anchor inside it depends on the browser [C].
- The GitHub mobile app and the e-mail notification are unmeasured [C].
- A logged-in view is unmeasured. The probe ran logged out [C].
- Two comments on one page can hold the same explicit id. Which one a link reaches is unmeasured [C].

## Sources not pinned

- [Codecov: pull request comments](https://docs.codecov.com/docs/pull-request-comments), read 2026-12-01. The page has no version.
- [CodeRabbit: configuration reference](https://docs.coderabbit.ai/reference/configuration), read 2026-12-01. The page has no version.

Assisted-by: Claude:claude-opus-5-5
