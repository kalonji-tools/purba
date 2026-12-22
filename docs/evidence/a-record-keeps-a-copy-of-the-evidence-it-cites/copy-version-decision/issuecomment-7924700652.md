## Resolved

The person agreed four answers in two rounds of grilling on 2026-12-21.
The counts come from the data of [What does each GitHub source that a record cites hold, and which part of it backs the claim?](https://github.com/kalonji-tools/purba/issues/1695) at `de3e48e6`, unless a line names `origin/main` at `f8bf0c3b`.

**The answer.** A copy keeps the whole comment or the whole issue body that holds the fact, as it read at the commit that added the link.
The file holds the Markdown body of that version, byte for byte.
When a span needs a comment that no record line links, the item keeps a copy of that comment too.

### 1. The whole object that holds the fact

A copy keeps one whole comment or one whole issue body, not only the lines that back the claim.
For a link to a whole issue, the copy keeps the body or the comment where the fact sits.

- 301 objects hold the facts: 258 comments and 43 issue bodies. Their bodies hold 2,251,743 bytes.
- A copy of only the spans holds 346,922 bytes. A copy of each whole issue holds 3,094,833 bytes.
- The span was set aside. 64 spans back only part of their claim, and 9 need another source. A whole object keeps the lines that a derived count or sum reads.
- [A record keeps a copy of the evidence it cites](https://github.com/kalonji-tools/purba/blob/f8bf0c3b/docs/decisions/a-record-keeps-a-copy-of-the-evidence-it-cites.md#considered-options) already set aside a copy of the cited lines of a file.
- The whole issue was set aside. It adds comments that no record cites.
- The copies of the CI run logs keep each whole job log, in the same way.

### 2. As it read when the record cited it

A copy keeps the version at the commit that added the link.
GitHub keeps the body of each version in the edit history of a comment or an issue, so an older version can be rebuilt.

- 298 of the 301 objects did not change after that commit. For them, both times give the same text.
- 3 issue bodies grew after that commit. Each span reads the same at both times.
  - The body of issue 463: 11,286 bytes at `c215783c`, 15,088 bytes now.
  - The body of issue 670: 2,875 bytes at `dbe207a9`, 3,102 bytes now.
  - The body of issue 106: 3,637 bytes at `f340b8cf`, 4,011 bytes now.
- "As it reads now" was set aside. It puts words in the copy that the writer of the record never read.
- A new record and its copy land in the same change, so both times give the same text.

### 3. The Markdown body, byte for byte

The file holds the body of that version as GitHub stores it, and nothing more.

- None of the 301 bodies holds a carriage return or an image.
- At `origin/main` `f8bf0c3b`, `docs/evidence/` holds 82 `.md` copies, and 44 records link the lines of a Markdown file with `?plain=1`.
- The JSON that the API serves was set aside. It holds the body as one escaped line, so no link can name a line in it. GitHub also keeps no JSON of an older version, only its body.
- The file holds no author, time or address of its source.

### 4. A comment that a span needs

When a span needs a comment to make sense, and no record line links that comment, the item keeps a copy of it too.

- 9 spans need another source. 8 need a comment. 1 needs a record at `06210fe5`, which `main` holds.
- At `origin/main` `f8bf0c3b`, the record of the span links 4 of the 6 needed comments, so the record copies them anyway.
- No record links the other 2. They hold 8,690 bytes today.
  - Comment 7262173080. `a-gate-refuses-each-invariant-a-tool-can-see.md` L23 and `each-part-is-a-crate.md` L20 need it, for "the arrow".
  - Comment 7848036768. `an-input-may-sit-inside-the-expected-list-tuple-set-or-dict.md` L18 needs it, for the version "containers".
- A copy of only the linked objects was set aside. After a move to another host, those 3 lines lose the words that make them clear.
- The writer judges whether a span needs another source. No gate can check that.

### With no case today

- When one record cites two versions of one object, the item keeps a copy of each version.
- No rule covers an image in a comment, because none of the 301 holds one.

### Handed on

[How does a record cite the copy of a GitHub source, and what stops a new record from citing GitHub alone?](https://github.com/kalonji-tools/purba/issues/1698) decides the name of each copy file.
It also decides where a record names the author, the time and the address of a source.

Assisted-by: Claude:claude-opus-5-5
