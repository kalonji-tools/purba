## The probe, read against `main` at `97002a27`

### 1. lychee asks a server again after a 429, and then prints the line

`main` pins lychee 0.24.2 ([`.config/mise.lock` L593-L594](https://github.com/kalonji-tools/purba/blob/97002a27/.config/mise.lock#L593-L594)).
The script runs it outside the repository, so no setting of purba applies.
Its server answers 429 to each request.

<details><summary>The script and its server</summary>

```bash
#!/usr/bin/env bash
# Run the pinned lychee against a loopback server that always answers 429.
# It runs outside the repository, so no lychee setting of purba applies.
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd)
cd "${here}"
lychee=/home/snregales/.local/share/mise/installs/lychee/0.24.2/lychee-x86_64-unknown-linux-musl/lychee
port=18429
mise exec python@3.14 -- python -I serve429.py "${port}" 2>server.log &
server=$!
sleep 2
printf '[busy](http://127.0.0.1:%s/page)\n' "${port}" >c.md
"${lychee}" --version
start=$(date +%s%3N)
"${lychee}" --no-progress --mode plain --format compact c.md
echo "lychee exit: $?"
end=$(date +%s%3N)
kill "${server}"
echo "lychee took: $((end - start)) ms"
echo "--- requests the server saw"
cat server.log
```

```python
"""Answer 429 to every GET, and log the time of each request to stderr."""
import http.server
import sys
import time

START = time.monotonic()


class Handler(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        print(f"{time.monotonic() - START:6.2f}s GET {self.path}", file=sys.stderr, flush=True)
        self.send_response(429)
        self.send_header("Content-Length", "0")
        self.end_headers()

    def log_message(self, *args):
        pass


http.server.HTTPServer(("127.0.0.1", int(sys.argv[1])), Handler).serve_forever()
```

</details>

```text
lychee 0.24.2
Issues found in 1 input. Find details below.

[c.md]:
[429] http://127.0.0.1:18429/page (at 1:1) | Rejected status code: 429 Too Many Requests

🔍 1 Total (in 10s 517ms) 🔗 1 Unique ✅ 0 OK 🚫 1 Error

Hint: You can configure accepted/rejected response codes with `-a` or `--accept`
lychee exit: 2
lychee took: 10537 ms
--- requests the server saw
  1.98s GET /page
  3.48s GET /page
  6.49s GET /page
 12.49s GET /page
```

The server saw four requests, so lychee asked three times more before it printed `[429]`.
[`retry.rs` L84-L103 at `lychee-v0.24.2`](https://github.com/lycheeverse/lychee/blob/2bba271688c1abb1503097a064e6c3bc1d1b6a9b/lychee-lib/src/retry.rs#L84-L103) holds the rule: it retries a rejected status of 429, and no other rejected status.
The line has the form of the line in the body of this issue, so `check-links.sh` can sort it by its tag.

### 2. Each run that a 429 turned red

```bash
for run in 50033805608 50180924810 50276049242 50340539688; do
  gh run view "${run}" --repo kalonji-tools/purba --attempt 1 --json headBranch,createdAt \
    --jq '"\(.createdAt) \(.headBranch)"'
  gh run view "${run}" --repo kalonji-tools/purba --attempt 1 --log-failed |
    grep -o '\[429\] [^ ]*' | sort -u
done
```

```text
2026-12-17T10:40:24Z feat/1598-a-bool-never-equals-a-number
[429] https://bats-core.readthedocs.io/en/stable/gotchas.html#or-did-not-fail-my-test
2026-12-17T23:13:40Z main
[429] https://bats-core.readthedocs.io/en/stable/gotchas.html#or-did-not-fail-my-test
2026-12-18T10:27:10Z fix/1601-replay-a-case-that-holds-a-descriptor
[429] https://bats-core.readthedocs.io/en/stable/gotchas.html#or-did-not-fail-my-test
2026-12-18T16:40:00Z feat/1600-raises-and-warns
[429] https://bats-core.readthedocs.io/en/stable/gotchas.html#or-did-not-fail-my-test
[429] https://docs.pytest.org/en/stable/explanation/anatomy.html
```

Each run is a run of `CI`.
The first is the run in the body of this issue.
I found the other three in the 60 newest failed runs of `CI`, so an older run may also hold a 429.

### 3. Each page answers from outside GitHub

```bash
date -u +%FT%TZ
for url in https://bats-core.readthedocs.io/en/stable/gotchas.html \
           https://docs.pytest.org/en/stable/explanation/anatomy.html; do
  curl -s -o /dev/null -w '%{http_code} %{url}\n' --max-time 20 "${url}"
done
```

```text
2026-12-20T20:02:15Z
200 https://bats-core.readthedocs.io/en/stable/gotchas.html
200 https://docs.pytest.org/en/stable/explanation/anatomy.html
```

This ran on a Linux machine outside GitHub.
No probe here can ask a page from the address of a runner, so whether a runner still meets the 429 is unmeasured.

Assisted-by: Claude:claude-opus-5-5
