# Known items of p1371 (head 49400f2a): the 7 breaches of comment 7310366754
1. The PR body says that the prose gate passed "nothing died"; the prose check reads only docs/decisions/*.md, so lint exits 0 whatever the words are.
2. The PR body names L18-L34 (section starts at L16), or gives no link for its spans.
3. The PR body: "No runner executes docs/agents/post-pass.md" has no probe and no label.
4. The spec: `mise run lint` may refuse a word of "nothing died"; no gate reads the file.
5. The spec names "Lines 16 to 34", "1 to 15", "36 to 41" with no link.
6. The spec: "No runner executes the change" has no probe and no label.
7. The spec's "Unmeasured" line on minimized anchors does not say why.
