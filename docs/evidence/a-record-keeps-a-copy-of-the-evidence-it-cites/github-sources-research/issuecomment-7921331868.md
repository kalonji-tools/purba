## Findings

Measured on 2026-12-21 at `origin/main` `de3e48e6`. The commands are under [How I measured](#how-i-measured). Appendix A lists each comment. Appendix B lists each link, and sits in the next comment, because both do not fit in one.

**What I found.** A cited source holds its fact in a small part of itself. A copy of only those parts holds about a ninth of the bytes of a copy of each whole source. No comment that a record links changed after the commit that added the link, so for a comment, "as it read when cited" and "as it reads now" are the same text today. Four links to a whole issue cite a body that changed later, and each of their spans reads the same at both times. Readers found a span for 460 of the 461 comment links. 64 of those spans back only part of the claim, often because the record states a sum or a count that the comment does not write. 9 spans need another source to make sense. Of the 108 other links to a whole issue, 66 name where a choice was made, and 42 say that a measurement or a result sits there. For 2 of the 42, nobody found a span that holds the fact.

### At a glance

| question | answer | tier |
|---|---|---|
| comment links | 461 links in 105 records, to 236 comments on 197 threads (395 links to 193 comments by `/issues/`, 66 links to 43 comments by `/pull/`) | [A] |
| kind of comment | probe or findings 119, resolution 78, spec 24, other 7, post pass 4, critique 4, the words of the person 0 | [A], read |
| author | 228 by `snregales-agent`, 8 by the person's account | [A] |
| size | 1,901,050 bytes; median 5,189; largest 54,897 | [A] |
| changed after the commit that added the link | 0 of 236 comments. 32 have an edit history, and each edit came before that commit | [A] |
| span of each comment link | exact 396, partial 64, [C] 1 | [A], read |
| span needs another source | 9 links: 8 need another comment, 1 needs a record at a commit | [A], read |
| comments that link another comment | 110 of 236 | [A] |
| 44 fact rows to a whole issue (step 2) | body 40, a comment 4, not found 0; exact 38, partial 6 | [A], read |
| 108 other whole-issue links (step 3) | provenance 66, evidence 42 | [A], read |
| where the 42 evidence facts sit | body 13, a comment 27, not found 2 | [A], read |
| a whole copy (step 4) | 3,094,833 bytes | [A] |
| a copy of the spans only | 346,922 bytes | [A] |
| `docs/decisions/` and `docs/evidence/` on `main` | 1,336,607 bytes and 3,864,858 bytes | [A] |

"Read" means that a reader agent opened the lines this session and judged the match. Each span gives its lines, so anyone can check it (see [How I measured](#how-i-measured)).

## How I measured

The scope is the one in the issue body above. The CI run logs are out of it.

```bash
git fetch origin && git rev-parse --short origin/main   # de3e48e6
# every comment link (461), on an issue or a pull request
git grep -n -o -I -E 'https://github\.com/kalonji-tools/purba/(issues|pull)/[0-9]+#issuecomment-[0-9]+' origin/main -- 'docs/decisions/*.md'
# every link to a whole issue or pull request (152)
git grep -n -o -I -E 'https://github\.com/kalonji-tools/purba/(issues|pull)/[0-9]+\)' origin/main -- 'docs/decisions/*.md'
# each comment; size = .body | utf8bytelength
gh api repos/kalonji-tools/purba/issues/comments/<id>
# its edit history; diff holds the whole body of each version
gh api graphql -f id=<node_id> -f query='query($id:ID!){node(id:$id){... on IssueComment{userContentEdits(first:100){nodes{editedAt diff}}}}}'
# the commit that added a link: the oldest line of
git log origin/main --follow --format='%h %cI' -S'<url>' -- docs/decisions/<record>.md
# a span
gh api repos/kalonji-tools/purba/issues/comments/<id> --jq .body | sed -n '<a>,<b>p'
# a whole issue, and its comments
gh api repos/kalonji-tools/purba/issues/<n>
gh api --paginate 'repos/kalonji-tools/purba/issues/<n>/comments?per_page=100'
# the size of the folders on main
git ls-tree -r -l origin/main docs/decisions docs/evidence
```

- A link is in a fact row when its line starts with `|` under `## Context and Problem Statement`.
- Thirteen reader agents read the 236 comments, and five read the whole issues. Each wrote the heading and the lines of each span, a match (`exact`, `partial`, `C`), and what the span needs.
- I checked their work two ways. I read five random spans by hand, and all five hold. A script checked each number of each claim against its span. It flagged 18 exact spans. I read 7 of them, and in each the number comes from another source of the same row, such as a commit or a line of code.
- Each number of the Starting evidence reproduces at `de3e48e6`, except one. The median of the 193 comments is 5,592 characters. 5,390 is the 96th of the 193 sizes, and the median is the 97th.

## Step 1: the comments that a record links

**Kind.** The readers judged each kind by its content, not by its first heading. 88 of the 236 open with `## Resolved` or `## Resolution`. 19 comments under such a heading hold only scores or findings, so they count as probe or findings. One reader typed four of these as resolution, and I set them to match the others. No comment is chiefly the person's own words. The 8 comments by the person's account date from 2026-09-06 to 2026-09-09. One of them says that the account was then shared with agents (comment 5589479943, L17). So whether any of the 8 holds the person's own words is [C].

**Change after citing.** 32 comments have an edit history, with 2 to 7 versions. 77 links point to them. For each of the 77, the last edit came before the commit that added the link, by its commit date and by its author date. So no span needs a check at two times. [A]

**Links to other comments.** 110 of the 236 link at least one other comment (`grep -oE 'issuecomment-[0-9]+'` on the body, the comment itself left out). Only 9 spans need another source to make sense:

| link | comment | needs | why |
|---|---|---|---|
| 195 | 6962528365 | 6962099556 | the helper and both sources sit only there |
| 204, 213 | 6964246485 | 6964071736 | "200 more functions" and "20,000 calls" are stated only there |
| 105, 285 | 7262590493 | 7262173080 | "the arrow" is defined only in that spec correction |
| 247 | 7848478911 | 7848036768 | that rating defines the version "containers" |
| 122 | 7895360314 | 7894761301 | "imported alone" comes from round 1 |
| 310 | 7670976587 | 7660310004 | that script sets which loop closed |
| 228 | 7629067748 | `a-suppression-is-an-outcome-and-not-a-switch.md` L52-L53 at `06210fe5` | "the two tiers that are never suppressed" is only in that record |

No record links 7262173080 or 7848036768. The other four needed comments are linked.

**Spans.** 396 spans state the fact. 64 hold part of it: 23 of their notes name a derivation, such as a sum or a count that the comment does not write (matcher: `grep -ciE 'deriv|summ|sum of|counted|count(s|ing)? |worked out|rounds|= [0-9]+ \+|adding|computed'` on the notes). The rest lack a name or a part of the claim. Each partial span gives its reason in Appendix B. One link is [C]: link 74 (see Observations).

**Span size.** The spans of a comment, with their lines joined, hold 236,815 bytes. That is 12% of the 1,901,050 bytes of the whole comments.

## Step 2: the 44 fact rows that link a whole issue or pull request

The 44 rows sit in 33 records and point to 35 issues. 40 facts sit in the body, and 4 sit in a comment. Each fact was found. 38 spans are exact and 6 are partial.

Four of these links cite a body that changed after the commit that added the link: R10, R20, R34 and R35, on three issues. I took the body as it read at that commit from `userContentEdits`. Each line of each span reads the same in both versions. [A]

<details><summary>The 44 rows</summary>

| # | record:line | thread | where the fact sits | heading | lines | match | note |
|---|---|---|---|---|---|---|---|
| R01 | a-blind-rating-shows-each-forms-strong-a…:12 | 1455 | body | Facts | L21,L25-L75 | exact |  |
| R02 | a-case-picks-a-fixture-sets-a-fixtures-p…:14 | 1427 | body | Question | L5-L11 | partial | Only a code comment in a sketch, L9-L10: "the test's line hides that it runs twice", for two values. No general statement. |
| R03 | a-case-sits-in-the-module-of-its-test:18 | 637 | body | Question | L1-L3,L24-L25 | partial | States the open question; L28-L32 lists its choices. That an import gives selection a module name is not here; the row cites facts.rs for it. |
| R04 | a-case-that-holds-a-shared-mapping-it-ma…:16 | 1621 | body | What happens | L33,L35-L180 | exact |  |
| R05 | a-case-that-holds-a-shared-mapping-it-ma…:17 | 1624 | body | What happens | L3-L36,L38-L113 | exact |  |
| R06 | a-claim-links-what-decides-it:11 | 1052 | body | Notes | L9 | exact |  |
| R07 | a-command-test-checks-only-commands-rule…:13 | 748 | body | Facts | L43 | exact |  |
| R08 | a-load-that-leaves-a-file-descriptor-or-…:14 | 1617 | body | What happens | L3-L26 | exact |  |
| R09 | a-load-that-leaves-a-file-descriptor-or-…:15 | 1624 | body | What happens | L3-L36,L38-L113 | exact |  |
| R10 | a-pinned-candidate-decides-when-a-milest…:19 | 463 | body | Out of scope | L60 | exact |  |
| R11 | a-process-that-a-test-forks-has-the-sign…:10 | 846 | comment 6721918500 | Today and after | L17-L18,L36-L37 | exact |  |
| R12 | a-raises-or-a-warns-in-a-helper-of-the-t…:12 | 1641 | body | Facts | L39 | exact |  |
| R13 | a-stand-in-enters-a-test-as-an-argument:10 | 1031 | body | Task | L8-L25 | exact |  |
| R14 | a-test-carries-only-purbas-own-decorator…:11 | 707 | body | What it does today | L7-L36 | exact |  |
| R15 | a-test-carries-only-purbas-own-decorator…:12 | 707 | body | What it does today | L39 | exact |  |
| R16 | a-test-carries-only-purbas-own-decorator…:13 | 811 | body | What it actually does | L20-L44 | exact |  |
| R17 | a-test-critique-reads-a-changes-tests-be…:13 | 1047 | body | Implementation plan | L53,L76-L78 | partial | Step 11 adds the test. The body never says it came after its code; post pass 3, comment 6946446735 L89, shows the any() code already read every item. |
| R18 | a-test-module-keeps-its-asserts-under-o:12 | 1027 | body | Task | L13-L31 | exact |  |
| R19 | a-test-names-the-fixture-of-each-input:10 | 700 | body | Facts | L25 | exact |  |
| R20 | a-test-returns-nothing-and-the-first-par…:13 | 670 | body | What it does today | L12-L20 | exact |  |
| R21 | a-test-that-a-finding-asks-for-may-pass-…:20 | 1593 | comment 7783395371 | Judgements | L105,L109 | partial | Judgement 3 says the test passes before the code and held through that reading. It names the test, not "finding 2"; body L34 ties them. Probe is 7783017002. |
| R22 | a-test-that-expects-a-raise-names-more-t…:13 | 1034 | body | Task | L49-L74,L105-L118 | exact |  |
| R23 | a-test-with-cases-has-no-default-and-no-…:13 | 1458 | body | Question | L1-L8,L20 | exact |  |
| R24 | a-tuple-assert-keeps-cpythons-warning-an…:11 | 812 | body | What it actually does | L16-L40 | partial | Shows passed and exit 0 on 78232b7, and says purba prints no warning. It never says stderr is empty. Spec 6741346148 L88 says so, on e9c833e. |
| R25 | a-tuple-assert-keeps-cpythons-warning-an…:13 | 875 | comment 6742101857 | Breaches, each fixed in `0324f55` | L11 | exact |  |
| R26 | an-error-says-its-kind-and-reporting-tak…:14 | 748 | body | Facts | L39-L40 | exact |  |
| R27 | an-outcome-and-an-error-live-in-a-crate-…:14 | 1194 | comment 7098505488 | What each crate uses after it | L76 | exact |  |
| R28 | an-outside-contribution-is-applied-not-m…:21 | 102 | body | The problem, measured 2026-09-17 | L13-L15 | exact |  |
| R29 | assertions-rewrite-crosses-each-part-who…:11 | 720 | body | Facts | L21 | exact |  |
| R30 | assertions-rewrite-crosses-each-part-who…:12 | 720 | body | Facts | L22 | exact |  |
| R31 | assertions-rewrite-crosses-each-part-who…:14 | 720 | body | Facts | L24 | exact |  |
| R32 | each-part-is-a-crate:18 | 1193 | body | What the gates do today | L27-L41 | exact |  |
| R33 | fixtures-undoes-stocks-in-reverse-order-…:29 | 1511 | body | Facts | L18,L25-L58 | exact |  |
| R34 | liability-is-recorded-from-the-act-that-…:50 | 106 | body | Measured 2026-09-17 | L25 | exact |  |
| R35 | liability-is-recorded-from-the-act-that-…:52 | 106 | body | Measured 2026-09-17 | L29 | exact |  |
| R36 | of-the-exceptions-cpython-ignores-only-a…:12 | 816 | body | What it actually does | L16-L40 | exact |  |
| R37 | purba-checks-a-stocks-undo-gives-each-ca…:11 | 692 | body | Facts | L24 | exact |  |
| R38 | purba-is-always-strict:14 | 32 | body | What oxitest measured — the inputs | L23 | exact |  |
| R39 | purba-is-always-strict:16 | 32 | body | What oxitest measured — the inputs | L22 | exact |  |
| R40 | purba-is-always-strict:22 | 32 | body | ⚠️ Measured: what oxitest's strict actua… | L40-L42 | exact |  |
| R41 | purba-picks-a-test-by-its-name-and-the-t…:30 | 1308 | body | What it actually does | L16-L46 | exact |  |
| R42 | purba-picks-a-test-by-its-name-and-the-t…:34 | 1323 | body | What it actually does | L16-L45 | partial | Body at 5b656606 measures `def test_a·b():` only. The class `TestA·B` run is in spec comment 7278134901 L19-L22, at 8c8f152c, not 5b656606. |
| R43 | purba-puts-a-cases-temporary-directory-b…:17 | 1621 | body | What happens | L33,L35-L180 | exact |  |
| R44 | the-refusal-of-a-check-in-the-practice-t…:16 | 1544 | body | What | L5-L39 | exact |  |

</details>

## Step 3: the 108 other links to a whole issue or pull request

I sorted each record line by its words. "Decided", "asks", "built", "answers", "chose" and the like name where a choice was made: provenance. "Measured", "holds the measurement", "holds the probe", "is recorded on", "counted" and "found" say that a result sits there: evidence. That gave 62 provenance and 46 evidence. The readers of the issues moved 4 of the 46 to provenance: rows 12, 43, 58 and 59. Each names where an option was set aside or a path was designed, and holds no measurement. So the split is 66 provenance and 42 evidence, on 41 issues.

Where the 42 evidence facts sit: the body for 13 (9 exact, 4 partial), a comment for 27 (14 exact, 13 partial), and nowhere found for 2 ([C]). The edit check of step 2 also covers the 40 places found: none of them changed after the commit that added the link. [A]

<details><summary>The 108 links</summary>

| # | record:line | thread | class | the words that decide it | where the fact sits |
|---|---|---|---|---|---|
| 1 | a-blind-rating-shows-each-forms-strong-a…:95 | 1455 | provenance | decided the rule |  |
| 2 | a-bool-equals-only-a-bool-in-an-expectat…:80 | 1598 | provenance | decided the rule |  |
| 3 | a-case-that-holds-a-file-descriptor-it-o…:73 | 1601 | provenance | decided the rule |  |
| 4 | a-case-that-holds-a-shared-mapping-it-ma…:70 | 1621 | provenance | decided the rule |  |
| 5 | a-change-to-the-landscape-starts-no-job-…:53 | 1452 | provenance | a bare title at the end of Confirmation |  |
| 6 | a-claim-links-what-decides-it:97 | 1053 | provenance | decided the rule |  |
| 7 | a-claim-links-what-decides-it:98 | 1054 | provenance | decided the borrowed concept |  |
| 8 | a-claim-links-what-decides-it:99 | 1064 | provenance | decided the post pass |  |
| 9 | a-claim-links-what-decides-it:100 | 1065 | provenance | decided the table |  |
| 10 | a-claim-links-what-decides-it:101 | 1077 | provenance | decided the reach |  |
| 11 | a-claim-links-what-decides-it:102 | 1079 | provenance | decided the lines |  |
| 12 | a-concerns-shared-names-may-live-in-a-pa…:22 | 1090 | provenance (reader) | as the issue says under Out of scope | (the fact it names: body L55, exact) |
| 13 | a-concerns-shared-names-may-live-in-a-pa…:52 | 1090 | provenance | a bare title at the end of Confirmation |  |
| 14 | a-crate-joins-when-its-relief-exceeds-it…:37 | 957 | provenance | the map looked for crates |  |
| 15 | a-design-in-depth-waits-for-what-it-assu…:72 | 636 | evidence | as the issue shows | body L14-L32, exact |
| 16 | a-failed-expectation-shows-its-expected-…:102 | 1024 | provenance | built it |  |
| 17 | a-failed-line-quotes-the-last-assert-tha…:76 | 848 | provenance | weighed the options |  |
| 18 | a-failure-report-comments-only-on-an-iss…:34 | 813 | evidence | holds the reproduction | body L18-L33, exact |
| 19 | a-form-that-a-tester-meets-is-rated-blin…:19 | 700 | evidence | as on the input issue | comment 6469302973 L1,L45,L61, exact |
| 20 | a-form-that-a-tester-meets-is-rated-blin…:69 | 1055 | provenance | decided the rule |  |
| 21 | a-form-that-a-tester-meets-is-rated-blin…:70 | 1455 | provenance | decided step 6 |  |
| 22 | a-gate-counts-only-by-a-token-github-sig…:73 | 899 | evidence | holds the probe | comment 6830125891 L9-L16, exact |
| 23 | a-gate-owns-the-mechanical:13 | 32 | provenance | drew the line |  |
| 24 | a-gate-owns-the-mechanical:93 | 186 | evidence | measured in | comment 5855778342 L132-L138, partial |
| 25 | a-gate-owns-the-mechanical:105 | 251 | evidence | ran green and red in | body L30-L34, partial |
| 26 | a-gate-owns-the-mechanical:105 | 737 | evidence | its types in | comment 6563322864 L29-L39, exact |
| 27 | a-gate-owns-the-mechanical:117 | 738 | evidence | planted, found, in | body L47, exact |
| 28 | a-gate-owns-the-mechanical:131 | 252 | evidence | ran green and red in | body L15-L18, partial |
| 29 | a-known-failure-is-an-outcome-and-fails-…:73 | 1388 | provenance | this record answers |  |
| 30 | a-line-of-a-breach-starts-with-its-test-…:92 | 1606 | provenance | decided the layout |  |
| 31 | a-link-whose-server-does-not-answer-pass…:66 | 938 | evidence | holds the runs | body L3-L9, partial |
| 32 | a-link-whose-server-does-not-answer-pass…:67 | 1615 | evidence | holds the runs | comment 7893623588 L83-L108, partial |
| 33 | a-load-that-leaves-a-file-descriptor-or-…:67 | 1617 | provenance | decided the rule |  |
| 34 | a-load-that-leaves-a-file-descriptor-or-…:67 | 1624 | provenance | decided the rule |  |
| 35 | a-location-inherits-its-readers:6 | 21 | provenance | its rule |  |
| 36 | a-location-inherits-its-readers:19 | 28 | provenance | settled the form |  |
| 37 | a-module-whose-load-fails-leaves-sys-mod…:60 | 637 | provenance | decides when |  |
| 38 | a-part-of-speech-tagger-decides-the-tens…:28 | 311 | provenance | was the alternative |  |
| 39 | a-part-of-speech-tagger-decides-the-tens…:76 | 219 | provenance | refused those lints |  |
| 40 | a-raises-or-a-warns-in-a-helper-of-the-t…:86 | 1630 | provenance | decided the rule |  |
| 41 | a-record-names-every-location-where-it-a…:72 | 374 | evidence | were counted on | comment 6063127102 L7-L16, partial |
| 42 | a-required-check-of-main-counts-only-fro…:58 | 814 | evidence | holds the measurements | comment 6748904927 L5-L16, partial |
| 43 | a-stand-in-enters-a-test-as-an-argument:22 | 1031 | provenance (reader) | the first spec held it | (the fact it names: body L43-L48, partial) |
| 44 | a-standard-a-gate-cannot-decide-does-not…:42 | 96 | evidence | was measured on | body L25-L35, exact |
| 45 | a-task-is-named-for-what-it-does-to-the-…:75 | 341 | evidence | measurements were made on | comment 6044797557 L48, partial |
| 46 | a-term-belongs-to-the-glossary:96 | 89 | evidence | holds the link graph | comment 5730409104 L70-L103, exact |
| 47 | a-test-carries-a-purba-comment-for-what-…:57 | 1384 | provenance | this record answers |  |
| 48 | a-test-causes-an-internal-error-through-…:5 | 652 | provenance | ends with a test |  |
| 49 | a-test-critique-reads-a-changes-tests-be…:116 | 1059 | provenance | decided the rule |  |
| 50 | a-test-critique-reads-a-changes-tests-be…:116 | 1061 | provenance | decided the rule |  |
| 51 | a-test-critique-reads-a-changes-tests-be…:116 | 1062 | provenance | decided the rule |  |
| 52 | a-test-expects-a-raise-by-raises-and-a-w…:91 | 1600 | provenance | decided the form |  |
| 53 | a-test-module-imports-no-other-test-fram…:67 | 1030 | provenance | chose to refuse |  |
| 54 | a-test-of-the-wheel-makes-each-fork-fail…:70 | 1154 | provenance | asks the question |  |
| 55 | a-test-that-a-finding-asks-for-may-pass-…:64 | 1594 | provenance | decided the rule |  |
| 56 | a-test-that-expects-a-raise-names-more-t…:24 | 1034 | provenance | asked for it as filed |  |
| 57 | a-warning-that-the-test-does-not-expect-…:77 | 1603 | provenance | decided the rule |  |
| 58 | a-workflow-is-granted-an-identity-not-a-…:93 | 190 | provenance (reader) | hold those reporting paths | (the fact it names: comment 5846198636 L58-L62, partial) |
| 59 | a-workflow-is-granted-an-identity-not-a-…:93 | 280 | provenance (reader) | hold those reporting paths | (the fact it names: body L22, partial) |
| 60 | an-actor-is-what-it-does-not-what-it-is:8 | 21 | provenance | already requires |  |
| 61 | an-artifact-is-rewritten-until-its-direc…:8 | 53 | evidence | a reader read the body first | none found, [C] |
| 62 | an-expectation-that-reads-only-inputs-th…:91 | 1605 | provenance | decided the rule |  |
| 63 | an-input-may-sit-inside-the-expected-lis…:76 | 1602 | provenance | decided the rule |  |
| 64 | an-outcome-and-an-error-live-in-a-crate-…:64 | 1191 | provenance | asks the question |  |
| 65 | an-outside-contribution-is-applied-not-m…:16 | 102 | evidence | prototypes held by | comment 5727881253 L3-L23, partial |
| 66 | dependabot-proposes-each-newer-action:50 | 282 | provenance | the number of |  |
| 67 | each-fact-is-found-once-by-the-part-that…:54 | 1174 | provenance | the tasks of |  |
| 68 | each-test-runs-in-a-process-of-its-own:118 | 691 | provenance | may replace it |  |
| 69 | each-test-runs-in-a-process-of-its-own:119 | 693 | provenance | decides what |  |
| 70 | isinstance-takes-a-class-by-its-name-and…:87 | 1604 | provenance | decided the rule |  |
| 71 | liability-is-recorded-from-the-act-that-…:200 | 611 | evidence | measurement is recorded on | body L5-L18, exact |
| 72 | liability-is-recorded-from-the-act-that-…:235 | 80 | evidence | measurements recorded on | comment 5713708511 L5-L17, exact |
| 73 | liability-is-recorded-from-the-act-that-…:235 | 103 | evidence | measurements recorded on | comment 5715650326 L11-L17, exact |
| 74 | liability-is-recorded-from-the-act-that-…:235 | 105 | evidence | measurements recorded on | comment 5720004252 L18-L32, exact |
| 75 | liability-is-recorded-from-the-act-that-…:237 | 166 | evidence | measured, recorded on | comment 5820855129 L3-L18, partial |
| 76 | liability-is-recorded-from-the-act-that-…:255 | 888 | evidence | measurement is recorded on | comment 6753947762 L5-L16, partial |
| 77 | liability-is-recorded-from-the-act-that-…:259 | 754 | evidence | measurement is recorded on | comment 6626569873 L5-L11, exact |
| 78 | one-pull-request-answers-one-issue:49 | 116 | evidence | measurements were made on | comment 5871401515 L3-L16, exact |
| 79 | one-workflow-runs-every-gate-of-a-pull-r…:99 | 926 | evidence | measured | comment 6779485337 L26-L34, partial |
| 80 | one-workflow-runs-every-gate-of-a-pull-r…:100 | 927 | evidence | measured | comment 6782482331 L36-L54, exact |
| 81 | one-workflow-runs-every-gate-of-a-pull-r…:101 | 928 | evidence | measured | comment 6790637782 L43-L52, partial |
| 82 | one-workflow-runs-every-gate-of-a-pull-r…:102 | 929 | evidence | found the race, measured | comment 6793828704 L3-L5,L41-L43,L47-L54,L68-L74, exact |
| 83 | one-workflow-runs-every-gate-of-a-pull-r…:103 | 918 | evidence | counted | none found, [C] |
| 84 | one-workflow-runs-every-gate-of-a-pull-r…:104 | 917 | provenance | weighed the merge queue |  |
| 85 | parsing-decodes-a-module-by-its-declarat…:63 | 1137 | evidence | holds the measurement | comment 7060907518 L5-L31, exact |
| 86 | parsing-matches-the-shape-of-each-expect…:46 | 1128 | evidence | holds the measurement | comment 7046130155 L5-L21, exact |
| 87 | parsing-refuses-a-byte-that-is-not-utf-8…:57 | 1138 | evidence | holds the measurement | comment 7063716653 L8-L37,L62-L107,L180-L297, exact |
| 88 | parsing-refuses-a-module-that-opens-a-br…:66 | 1163 | evidence | holds the measurement | comment 7087813195 L30-L71, partial |
| 89 | parsing-refuses-a-module-whose-chain-of-…:83 | 1192 | evidence | hold the measurement | comment 7098381994 L28-L64, partial |
| 90 | parsing-refuses-a-module-whose-chain-of-…:83 | 1195 | evidence | hold the measurement | body L21-L34, exact |
| 91 | parsing-refuses-a-module-whose-chain-of-…:83 | 1198 | evidence | hold the measurement | body L13-L26, exact |
| 92 | purba-picks-a-test-by-its-name-and-the-t…:193 | 1232 | provenance | asks the question |  |
| 93 | purba-puts-a-cases-temporary-directory-b…:76 | 1622 | provenance | decided the rule |  |
| 94 | purba-ranks-an-honest-outcome-first:56 | 10 | provenance | gave no design |  |
| 95 | purba-reads-configuration-from-six-level…:122 | 1219 | provenance | asks the question |  |
| 96 | purba-reads-configuration-from-six-level…:123 | 1241 | provenance | built the steps |  |
| 97 | purba-records-delegation-and-does-not-pr…:50 | 204 | evidence | records every measurement | body L24-L32,L38-L50, partial |
| 98 | purba-runs-on-linux-and-macos:5 | 42 | provenance | chose |  |
| 99 | purba-supports-a-python-with-two-years-l…:51 | 24 | provenance | split the word |  |
| 100 | purba-supports-a-python-with-two-years-l…:75 | 63 | provenance | decided this floor |  |
| 101 | purba-writes-its-scripts-in-bash-until-p…:32 | 6 | provenance | out of scope |  |
| 102 | reporting-writes-each-line-as-dispatch-h…:7 | 652 | provenance | ends with a panic |  |
| 103 | the-person-owns-the-decision-outcome:42 | 96 | evidence | versions measured in | body L13-L19, exact |
| 104 | the-report-names-only-the-free-threaded-…:58 | 845 | provenance | researched where |  |
| 105 | the-report-names-only-the-free-threaded-…:59 | 854 | provenance | built the prototype |  |
| 106 | the-rust-python-seam-is-a-kit-of-pieces-…:8 | 1124 | evidence | found that | body L8, exact |
| 107 | the-rust-python-seam-is-a-kit-of-pieces-…:91 | 1124 | provenance | this record answers |  |
| 108 | the-sign-job-signs-only-the-pull-request…:67 | 949 | evidence | holds the probe | comment 6837060678 L7-L15, partial |

</details>

## Step 4: totals

| a copy of | bytes | against `docs/decisions/` (1,336,607 bytes, 171 files) | against `docs/evidence/` (3,864,858 bytes, 142 files) |
|---|---|---|---|
| each whole comment (236) | 1,901,050 | 1.42× | 0.49× |
| each whole issue cited for a fact: its body and every comment (74 issues) | 1,434,179 | 1.07× | 0.37× |
| both, with the 27 linked comments that sit on those issues counted once | 3,094,833 | 2.32× | 0.80× |
| the spans of the comments, lines joined per comment | 236,815 | 0.18× | 0.06× |
| the spans in the whole issues | 110,107 | 0.08× | 0.03× |
| both spans | 346,922 | 0.26× | 0.09× |

- A span counts each of its lines whole, with its line end. A span in a table counts the whole row.
- The bodies alone of the 74 issues hold 303,111 bytes.
- 9 comments that hold a whole-issue fact are also linked comments. Their span lines may count twice in "both spans". That bounds the error to the bytes of those spans.

## Observations for the parent session to triage

These came up while reading. I filed nothing, as the task asked.

1. **Link 74 is [C].** `a-crate-joins-when-its-relief-exceeds-its-pain.md` L194 quotes Zheng on popularity and cites comment 6848867938. The quote is not in that comment. Its L3 sends the answer to `research/crate-criteria.md`.
2. **E061 is [C].** `an-artifact-is-rewritten-until-its-direction-is-agreed.md` L8 says that on [Post the mandatory review threads that must be resolved before a merge](https://github.com/kalonji-tools/purba/issues/53), a reader read the body first and built questions on a dead premise. No span of the body or of its 3 comments records that.
3. **E083 is [C].** `one-workflow-runs-every-gate-of-a-pull-request.md` L103 says that [How do a composite action and a reusable workflow name their check runs, and which can the sign job read as a gate?](https://github.com/kalonji-tools/purba/issues/918) counted the files of a composite action. That issue counts no files.
4. **A number differs.** `a-gate-owns-the-mechanical.md` L99 says that a style demanding tabs draws seventy-two errors. Its source at L93, [Should shellcheck and shfmt gate purba's shell, and at what severity and style?](https://github.com/kalonji-tools/purba/issues/186), says 49 errors for shell (comment 5855778342, L138). Neither 72 nor "seventy" appears on that issue (`grep -rniE 'seventy|\b72\b'` on the body and each comment).
5. **A commit differs.** `purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query.md` L34 cites "the probe at `5b656606`" for a failing function and a blocked class. The body of [A test whose name holds a character that no id can hold runs, and purba `@.purba/failed.q` then refuses every failure](https://github.com/kalonji-tools/purba/issues/1323) runs only the function at `5b656606`. The class run sits in comment 7278134901, L19-L22, at `8c8f152c`.
6. **"Blind" and what the raters knew.** Ten comments that hold the scores of a rating say that each rater knew which change it scored (3 of 3): 7694619751, 7700805863, 7733207754, 7734639349, 7746954313, 7751349626, 7766127049, 7766458585, 7767406875, 7767693185. 31 links point to them, and 23 of those record lines call the rating blind. I did not judge whether this breaks the sense of "blind" in the records.

## Appendix A: each linked comment

"versions" counts the versions in `userContentEdits`, or 1 when the comment has none. "links to other comments" counts the distinct comment ids in its body. The tables name each comment by its id, with no link, so that this comment posts no cross-reference on 197 threads.

<details><summary>The 236 comments</summary>

| comment | thread | kind | account | bytes | versions | links to other comments | links from records |
|---|---|---|---|---|---|---|---|
| 5560504787 | issues/4 | probe or findings | person's account | 18529 | 1 | 0 | 1 |
| 5570527130 | issues/5 | resolution | person's account | 9377 | 1 | 0 | 1 |
| 5589479943 | issues/8 | resolution | person's account | 6620 | 1 | 0 | 1 |
| 5593350290 | issues/10 | resolution | person's account | 9301 | 1 | 0 | 8 |
| 5597159743 | issues/10 | resolution | person's account | 3116 | 1 | 0 | 1 |
| 5561583582 | issues/16 | resolution | person's account | 9149 | 1 | 0 | 3 |
| 5591870546 | issues/19 | resolution | person's account | 6435 | 1 | 0 | 1 |
| 5600829294 | issues/32 | resolution | person's account | 9356 | 1 | 0 | 8 |
| 5713494711 | issues/80 | probe or findings | agent | 4300 | 1 | 0 | 1 |
| 5713708511 | issues/80 | probe or findings | agent | 2649 | 1 | 0 | 1 |
| 5727881253 | issues/102 | probe or findings | agent | 11197 | 1 | 0 | 1 |
| 6078214981 | issues/391 | resolution | agent | 3706 | 1 | 0 | 1 |
| 6099871177 | issues/462 | probe or findings | agent | 38796 | 1 | 0 | 6 |
| 6100239730 | issues/464 | probe or findings | agent | 47208 | 1 | 0 | 10 |
| 6100161159 | issues/465 | probe or findings | agent | 30475 | 1 | 0 | 4 |
| 6107174085 | issues/481 | probe or findings | agent | 22437 | 2 | 0 | 1 |
| 6107327309 | issues/482 | probe or findings | agent | 4332 | 1 | 0 | 3 |
| 6127311542 | issues/512 | spec | agent | 8491 | 1 | 0 | 3 |
| 6141818801 | issues/512 | probe or findings | agent | 2199 | 1 | 0 | 1 |
| 6152849037 | issues/535 | spec | agent | 5977 | 1 | 0 | 2 |
| 6161936709 | issues/536 | spec | agent | 7603 | 1 | 0 | 3 |
| 6146303766 | issues/538 | probe or findings | agent | 2587 | 1 | 0 | 1 |
| 6168468953 | issues/556 | resolution | agent | 6180 | 2 | 0 | 10 |
| 6170716506 | issues/556 | probe or findings | agent | 1538 | 2 | 0 | 3 |
| 6291610911 | issues/563 | probe or findings | agent | 4716 | 1 | 0 | 3 |
| 6252106214 | issues/564 | probe or findings | agent | 706 | 1 | 0 | 1 |
| 6311718092 | issues/570 | spec | agent | 8387 | 1 | 0 | 1 |
| 6316969184 | issues/572 | spec | agent | 11042 | 3 | 1 | 1 |
| 6176414882 | issues/578 | resolution | agent | 2009 | 1 | 0 | 1 |
| 6179050920 | issues/580 | probe or findings | agent | 2176 | 1 | 0 | 3 |
| 6185440346 | issues/580 | probe or findings | agent | 2802 | 1 | 0 | 3 |
| 6222966987 | issues/580 | probe or findings | agent | 1625 | 1 | 0 | 1 |
| 6318260548 | issues/608 | probe or findings | agent | 778 | 1 | 0 | 2 |
| 6398220855 | issues/627 | spec | agent | 6987 | 1 | 0 | 1 |
| 6403261116 | issues/652 | probe or findings | agent | 10247 | 1 | 0 | 1 |
| 6415193768 | issues/657 | probe or findings | agent | 3756 | 1 | 0 | 4 |
| 6421294717 | issues/658 | probe or findings | agent | 4095 | 1 | 0 | 1 |
| 6439623735 | issues/660 | probe or findings | agent | 4543 | 1 | 0 | 1 |
| 6444973004 | issues/660 | spec | agent | 7244 | 1 | 0 | 2 |
| 6467653807 | issues/670 | spec | agent | 15849 | 1 | 0 | 1 |
| 6491871031 | issues/671 | probe or findings | agent | 3260 | 1 | 0 | 2 |
| 6498427165 | issues/671 | spec | agent | 15963 | 1 | 0 | 3 |
| 6915316724 | issues/683 | resolution | agent | 4689 | 1 | 0 | 2 |
| 6452745989 | issues/688 | resolution | agent | 5842 | 1 | 0 | 1 |
| 7437032417 | issues/692 | resolution | agent | 3036 | 1 | 0 | 1 |
| 6521169909 | issues/714 | probe or findings | agent | 4453 | 1 | 0 | 1 |
| 6528571812 | issues/716 | resolution | agent | 9271 | 1 | 0 | 2 |
| 6626393301 | issues/765 | probe or findings | agent | 1928 | 1 | 0 | 2 |
| 6643493328 | issues/782 | resolution | agent | 9192 | 1 | 0 | 1 |
| 6739544129 | issues/816 | spec | agent | 8086 | 1 | 0 | 1 |
| 6753175210 | issues/887 | probe or findings | agent | 2043 | 1 | 0 | 1 |
| 6779485337 | issues/926 | probe or findings | agent | 12082 | 1 | 0 | 1 |
| 6816451402 | issues/934 | probe or findings | agent | 5128 | 1 | 0 | 1 |
| 6848867938 | issues/958 | resolution | agent | 1919 | 1 | 0 | 3 |
| 6876192563 | issues/962 | resolution | agent | 10675 | 1 | 0 | 1 |
| 6865928954 | issues/966 | resolution | agent | 5040 | 2 | 2 | 1 |
| 6876537645 | issues/967 | probe or findings | agent | 4438 | 1 | 0 | 1 |
| 6884183158 | issues/968 | resolution | agent | 12891 | 1 | 0 | 4 |
| 6878233468 | issues/975 | resolution | agent | 3594 | 1 | 0 | 1 |
| 6883556794 | issues/981 | resolution | agent | 797 | 1 | 0 | 1 |
| 6891284107 | issues/994 | probe or findings | agent | 2744 | 1 | 0 | 1 |
| 6891407459 | issues/995 | resolution | agent | 2479 | 1 | 0 | 1 |
| 6891765982 | issues/996 | resolution | agent | 4783 | 1 | 0 | 2 |
| 6892647843 | issues/999 | spec | agent | 14321 | 1 | 0 | 1 |
| 6901755382 | issues/1010 | other | agent | 478 | 1 | 0 | 2 |
| 6902837623 | issues/1010 | resolution | agent | 8943 | 1 | 0 | 2 |
| 6913962314 | issues/1016 | resolution | agent | 6221 | 1 | 0 | 1 |
| 6917084829 | issues/1019 | resolution | agent | 9734 | 2 | 1 | 4 |
| 6918443908 | issues/1020 | resolution | agent | 9243 | 1 | 0 | 2 |
| 6919967513 | issues/1021 | resolution | agent | 7625 | 1 | 0 | 5 |
| 6923849485 | issues/1025 | resolution | agent | 7146 | 1 | 0 | 1 |
| 6928107634 | issues/1030 | resolution | agent | 7172 | 2 | 3 | 3 |
| 6953449447 | issues/1053 | probe or findings | agent | 681 | 1 | 0 | 1 |
| 6954006519 | issues/1055 | resolution | agent | 8117 | 1 | 0 | 1 |
| 6954555526 | issues/1059 | resolution | agent | 7937 | 1 | 0 | 1 |
| 6954959500 | issues/1062 | resolution | agent | 3751 | 1 | 0 | 1 |
| 6956259715 | issues/1065 | resolution | agent | 5144 | 1 | 0 | 1 |
| 6961283743 | issues/1067 | probe or findings | agent | 20892 | 3 | 2 | 4 |
| 6962491831 | issues/1067 | spec | agent | 5602 | 2 | 3 | 1 |
| 6962099556 | issues/1082 | probe or findings | agent | 10335 | 1 | 0 | 2 |
| 6962528365 | issues/1082 | probe or findings | agent | 8175 | 1 | 0 | 3 |
| 6963072388 | issues/1082 | probe or findings | agent | 2396 | 1 | 0 | 1 |
| 6963636690 | issues/1084 | probe or findings | agent | 12051 | 2 | 1 | 2 |
| 6964071736 | issues/1084 | probe or findings | agent | 15262 | 2 | 2 | 4 |
| 6964246485 | issues/1084 | probe or findings | agent | 2432 | 2 | 2 | 2 |
| 6964498683 | issues/1084 | probe or findings | agent | 7914 | 2 | 4 | 1 |
| 7046130155 | issues/1128 | probe or findings | agent | 2648 | 1 | 0 | 6 |
| 7061770130 | issues/1130 | probe or findings | agent | 2101 | 1 | 0 | 1 |
| 7063614288 | issues/1131 | probe or findings | agent | 42168 | 1 | 0 | 2 |
| 7060907518 | issues/1137 | probe or findings | agent | 4307 | 1 | 0 | 5 |
| 7063716653 | issues/1138 | probe or findings | agent | 38520 | 1 | 0 | 4 |
| 7064632646 | issues/1144 | probe or findings | agent | 9623 | 1 | 0 | 2 |
| 7066152058 | issues/1144 | probe or findings | agent | 2034 | 1 | 0 | 2 |
| 7108457009 | issues/1154 | resolution | agent | 5646 | 1 | 0 | 4 |
| 7087813195 | issues/1163 | spec | agent | 10173 | 7 | 5 | 2 |
| 7095967261 | issues/1163 | spec | agent | 4823 | 2 | 2 | 2 |
| 7096543745 | issues/1163 | spec | agent | 3112 | 1 | 0 | 2 |
| 7077713723 | issues/1171 | probe or findings | agent | 3578 | 1 | 0 | 1 |
| 7095856444 | issues/1191 | resolution | agent | 3344 | 1 | 0 | 2 |
| 7098505488 | issues/1194 | spec | agent | 12370 | 1 | 0 | 2 |
| 7112327125 | issues/1212 | probe or findings | agent | 3528 | 1 | 0 | 4 |
| 7112950928 | issues/1213 | probe or findings | agent | 7362 | 1 | 0 | 2 |
| 7114096339 | issues/1217 | probe or findings | agent | 3737 | 1 | 0 | 3 |
| 7159176416 | issues/1238 | probe or findings | agent | 4040 | 1 | 0 | 2 |
| 7160743608 | issues/1239 | probe or findings | agent | 3349 | 1 | 0 | 1 |
| 7279107741 | issues/1300 | probe or findings | agent | 3662 | 1 | 0 | 1 |
| 7262590493 | issues/1307 | spec | agent | 1550 | 3 | 2 | 2 |
| 7273175685 | issues/1308 | spec | agent | 3275 | 2 | 3 | 1 |
| 7279061350 | issues/1323 | spec | agent | 5985 | 1 | 0 | 1 |
| 7277543944 | issues/1324 | resolution | agent | 3398 | 1 | 0 | 1 |
| 7285225021 | issues/1333 | probe or findings | agent | 6882 | 1 | 0 | 1 |
| 7291715083 | issues/1346 | probe or findings | agent | 3352 | 1 | 0 | 1 |
| 7292644881 | issues/1347 | resolution | agent | 5030 | 1 | 0 | 2 |
| 7338398489 | issues/1382 | resolution | agent | 2904 | 1 | 0 | 1 |
| 7339119804 | issues/1383 | resolution | agent | 5316 | 1 | 0 | 4 |
| 7344092400 | issues/1386 | resolution | agent | 5294 | 1 | 0 | 1 |
| 7344640376 | issues/1387 | probe or findings | agent | 662 | 1 | 0 | 1 |
| 7375691074 | issues/1397 | resolution | agent | 2213 | 1 | 0 | 1 |
| 7415874388 | issues/1407 | probe or findings | agent | 4031 | 1 | 0 | 2 |
| 7420252506 | issues/1427 | other | agent | 3393 | 1 | 0 | 1 |
| 7425214375 | issues/1427 | resolution | agent | 3921 | 1 | 0 | 1 |
| 7423054887 | issues/1429 | resolution | agent | 4545 | 1 | 0 | 1 |
| 7424718533 | issues/1430 | probe or findings | agent | 5675 | 1 | 0 | 3 |
| 7431417199 | issues/1437 | resolution | agent | 4466 | 1 | 0 | 2 |
| 7436457590 | issues/1438 | probe or findings | agent | 3595 | 1 | 0 | 1 |
| 7624870175 | issues/1451 | other | agent | 2840 | 1 | 0 | 2 |
| 7629067748 | issues/1451 | resolution | agent | 4016 | 1 | 0 | 2 |
| 7628727058 | issues/1457 | probe or findings | agent | 4553 | 1 | 0 | 1 |
| 7629517686 | issues/1458 | resolution | agent | 5006 | 1 | 0 | 2 |
| 7650031404 | issues/1467 | resolution | agent | 6765 | 1 | 0 | 2 |
| 7649991888 | issues/1470 | probe or findings | agent | 7202 | 1 | 0 | 2 |
| 7702241589 | issues/1471 | resolution | agent | 3752 | 1 | 0 | 1 |
| 7653886004 | issues/1479 | spec | agent | 6485 | 2 | 0 | 1 |
| 7660310004 | issues/1482 | probe or findings | agent | 7783 | 1 | 0 | 2 |
| 7660339064 | issues/1482 | resolution | agent | 5609 | 1 | 0 | 1 |
| 7669800530 | issues/1483 | probe or findings | agent | 4883 | 1 | 0 | 2 |
| 7670080096 | issues/1484 | probe or findings | agent | 6125 | 1 | 0 | 6 |
| 7670493460 | issues/1487 | probe or findings | agent | 20087 | 1 | 0 | 6 |
| 7675351664 | issues/1487 | resolution | agent | 11825 | 2 | 4 | 1 |
| 7673108595 | issues/1493 | probe or findings | agent | 6313 | 1 | 0 | 1 |
| 7673585836 | issues/1494 | resolution | agent | 8534 | 1 | 0 | 1 |
| 7673968601 | issues/1495 | probe or findings | agent | 11901 | 1 | 0 | 1 |
| 7675066128 | issues/1495 | probe or findings | agent | 5650 | 1 | 0 | 3 |
| 7674168424 | issues/1498 | resolution | agent | 8886 | 1 | 0 | 2 |
| 7674449036 | issues/1499 | resolution | agent | 14163 | 1 | 0 | 3 |
| 7674678351 | issues/1501 | probe or findings | agent | 23576 | 1 | 0 | 1 |
| 7675360699 | issues/1501 | resolution | agent | 6897 | 1 | 0 | 4 |
| 7679802449 | issues/1502 | resolution | agent | 3479 | 1 | 0 | 1 |
| 7676094541 | issues/1505 | resolution | agent | 10177 | 1 | 0 | 1 |
| 7679651583 | issues/1517 | probe or findings | agent | 5054 | 1 | 0 | 2 |
| 7680267590 | issues/1519 | probe or findings | agent | 2600 | 1 | 0 | 1 |
| 7693185066 | issues/1524 | resolution | agent | 16554 | 1 | 0 | 1 |
| 7694619751 | issues/1526 | resolution | agent | 4566 | 1 | 0 | 1 |
| 7700805863 | issues/1534 | resolution | agent | 6332 | 1 | 0 | 8 |
| 7700645764 | issues/1541 | probe or findings | agent | 5125 | 1 | 0 | 3 |
| 7701774604 | issues/1543 | probe or findings | agent | 5420 | 1 | 0 | 2 |
| 7733207754 | issues/1548 | resolution | agent | 7236 | 1 | 0 | 3 |
| 7734639349 | issues/1551 | resolution | agent | 7852 | 1 | 0 | 2 |
| 7746954313 | issues/1554 | resolution | agent | 8667 | 3 | 2 | 4 |
| 7750587195 | issues/1554 | other | agent | 2386 | 2 | 3 | 2 |
| 7751349626 | issues/1558 | resolution | agent | 11230 | 2 | 1 | 6 |
| 7767406875 | issues/1561 | resolution | agent | 5033 | 1 | 0 | 2 |
| 7766127049 | issues/1563 | resolution | agent | 4663 | 1 | 0 | 3 |
| 7767204058 | issues/1568 | probe or findings | agent | 2627 | 1 | 0 | 2 |
| 7767693185 | issues/1568 | resolution | agent | 4272 | 1 | 0 | 1 |
| 7766458585 | issues/1569 | resolution | agent | 4465 | 1 | 0 | 1 |
| 7787553743 | issues/1594 | spec | agent | 9495 | 2 | 4 | 1 |
| 7836309708 | issues/1600 | other | agent | 10707 | 1 | 0 | 1 |
| 7836877852 | issues/1601 | probe or findings | agent | 28289 | 1 | 0 | 8 |
| 7848478911 | issues/1602 | probe or findings | agent | 3769 | 1 | 0 | 1 |
| 7850699410 | issues/1603 | other | agent | 17652 | 1 | 0 | 1 |
| 7852162307 | issues/1604 | other | agent | 20868 | 1 | 0 | 1 |
| 7880706070 | issues/1605 | probe or findings | agent | 22146 | 1 | 0 | 1 |
| 7800924047 | issues/1611 | probe or findings | agent | 3664 | 2 | 1 | 1 |
| 7801546704 | issues/1611 | resolution | agent | 2777 | 1 | 0 | 4 |
| 7803130498 | issues/1611 | probe or findings | agent | 16890 | 1 | 0 | 2 |
| 7894108050 | issues/1615 | probe or findings | agent | 2487 | 1 | 0 | 1 |
| 7837984993 | issues/1616 | resolution | agent | 4800 | 1 | 0 | 1 |
| 7894761301 | issues/1617 | probe or findings | agent | 10499 | 1 | 0 | 2 |
| 7895360314 | issues/1617 | probe or findings | agent | 2518 | 1 | 0 | 1 |
| 7841311830 | issues/1621 | probe or findings | agent | 15641 | 2 | 0 | 3 |
| 7841406782 | issues/1621 | spec | agent | 15313 | 1 | 0 | 1 |
| 7882840298 | issues/1622 | spec | agent | 16666 | 6 | 7 | 1 |
| 7884948444 | issues/1630 | spec | agent | 17426 | 1 | 0 | 1 |
| 7851492428 | issues/1631 | resolution | agent | 5333 | 1 | 0 | 1 |
| 7881323476 | issues/1637 | resolution | agent | 6081 | 1 | 0 | 1 |
| 7893450708 | issues/1648 | resolution | agent | 1812 | 1 | 0 | 1 |
| 7893356865 | issues/1649 | resolution | agent | 1691 | 1 | 0 | 1 |
| 7893327213 | issues/1650 | resolution | agent | 1327 | 1 | 0 | 1 |
| 7894316538 | issues/1653 | resolution | agent | 6644 | 1 | 0 | 1 |
| 7895003656 | issues/1655 | resolution | agent | 7760 | 1 | 0 | 1 |
| 7896022989 | issues/1656 | probe or findings | agent | 15783 | 2 | 4 | 1 |
| 7909773759 | issues/1666 | resolution | agent | 9741 | 1 | 0 | 1 |
| 6152302976 | pull/544 | probe or findings | agent | 406 | 1 | 0 | 1 |
| 6963959117 | pull/1085 | critique | agent | 29805 | 1 | 0 | 1 |
| 7061183650 | pull/1139 | probe or findings | agent | 5189 | 1 | 0 | 1 |
| 7062425778 | pull/1140 | probe or findings | agent | 5455 | 1 | 0 | 2 |
| 7063300104 | pull/1142 | probe or findings | agent | 3797 | 1 | 0 | 1 |
| 7099433380 | pull/1199 | probe or findings | agent | 7351 | 1 | 0 | 2 |
| 7099977780 | pull/1199 | probe or findings | agent | 17397 | 1 | 0 | 3 |
| 7100987388 | pull/1199 | probe or findings | agent | 21029 | 1 | 0 | 4 |
| 7101046225 | pull/1199 | probe or findings | agent | 3975 | 1 | 0 | 2 |
| 7101776390 | pull/1199 | probe or findings | agent | 9811 | 1 | 0 | 3 |
| 7099754797 | pull/1200 | probe or findings | agent | 1199 | 1 | 0 | 2 |
| 7109295100 | pull/1210 | critique | agent | 18000 | 1 | 0 | 1 |
| 7109790442 | pull/1210 | probe or findings | agent | 3069 | 1 | 0 | 4 |
| 7126279475 | pull/1224 | probe or findings | agent | 2190 | 1 | 0 | 1 |
| 7279029085 | pull/1328 | probe or findings | agent | 9756 | 1 | 0 | 1 |
| 7288535327 | pull/1340 | probe or findings | agent | 2813 | 1 | 0 | 1 |
| 7292450549 | pull/1348 | probe or findings | agent | 2006 | 1 | 0 | 1 |
| 7599809382 | pull/1453 | probe or findings | agent | 4012 | 2 | 0 | 2 |
| 7625490683 | pull/1459 | probe or findings | agent | 2282 | 1 | 0 | 1 |
| 7625742340 | pull/1459 | post pass | agent | 10223 | 2 | 4 | 1 |
| 7671162121 | pull/1496 | probe or findings | agent | 3020 | 2 | 0 | 2 |
| 7670976587 | pull/1497 | probe or findings | agent | 1527 | 1 | 0 | 1 |
| 7675678034 | pull/1510 | probe or findings | agent | 4401 | 1 | 0 | 1 |
| 7676564736 | pull/1513 | probe or findings | agent | 2075 | 1 | 0 | 1 |
| 7677771081 | pull/1514 | probe or findings | agent | 4004 | 1 | 0 | 1 |
| 7678441552 | pull/1515 | probe or findings | agent | 5133 | 2 | 0 | 2 |
| 7697825099 | pull/1531 | probe or findings | agent | 5503 | 2 | 1 | 5 |
| 7698242251 | pull/1531 | probe or findings | agent | 1120 | 1 | 0 | 1 |
| 7715377248 | pull/1555 | probe or findings | agent | 3459 | 1 | 0 | 1 |
| 7735086036 | pull/1564 | critique | agent | 31193 | 1 | 0 | 1 |
| 7752324332 | pull/1567 | post pass | agent | 54897 | 1 | 0 | 2 |
| 7768664223 | pull/1573 | probe or findings | agent | 2882 | 1 | 0 | 2 |
| 7768828420 | pull/1574 | critique | agent | 32618 | 1 | 0 | 1 |
| 7771294076 | pull/1577 | probe or findings | agent | 2568 | 1 | 0 | 1 |
| 7772822250 | pull/1578 | post pass | agent | 30658 | 1 | 0 | 1 |
| 7776945547 | pull/1582 | probe or findings | agent | 1546 | 1 | 0 | 1 |
| 7783017002 | pull/1593 | probe or findings | agent | 1212 | 1 | 0 | 1 |
| 7783395371 | pull/1593 | post pass | agent | 28638 | 1 | 0 | 1 |
| 7801955308 | pull/1613 | probe or findings | agent | 4686 | 1 | 0 | 1 |
| 7803136290 | pull/1613 | probe or findings | agent | 1714 | 1 | 0 | 1 |
| 7849010922 | pull/1629 | probe or findings | agent | 13340 | 1 | 0 | 1 |
| 7854045491 | pull/1632 | probe or findings | agent | 1404 | 1 | 0 | 1 |
| 7884485320 | pull/1642 | probe or findings | agent | 5282 | 1 | 0 | 1 |

</details>

Assisted-by: Claude:claude-opus-5-5
