# Shared jq definitions: strip a Bash command down to its first program, classify it, mask it.

# Drop leading whitespace, comment lines, `cd X &&`, `export X=.. &&`, `X=..` assignments,
# `mise exec .. --`, and `timeout N`/`time`/`env`/`command`, until nothing more drops.
def value: "(\"[^\"]*\"|'[^']*'|\\$\\(([^()]|\\(([^()]|\\([^()]*\\))*\\))*\\)|[^ ;&\\n\"'$]|\\$)*";
def sep: "( +2>/dev/null)? *( *\\|\\| *exit( +[0-9]+)?)? *(&&|;|\\n) *";
def strip:
  def step:
    sub("^\\s+"; "")
    | sub("^(&&|;|\\(|\\{) *"; "")
    | sub("^#[^\\n]*(\\n|$)"; "")
    | sub("^cd +" + value + sep; "")
    | sub("^export +([A-Za-z_][A-Za-z0-9_]*=" + value + " *)+" + sep; "")
    | sub("^[A-Za-z_][A-Za-z0-9_]*=" + value + "(" + sep + "| +)"; "")
    | sub("^mise (exec|x)\\b[^\\n]*? -- +"; "")
    | sub("^set -[a-z]+" + sep; "")
    # a header that a loop or a chain prints before the command that fills the result
    | sub("^(echo|printf)( +(\"[^\"]*\"|'[^']*'|[^ ;&|\\n\"']+))*" + sep; "")
    | sub("^(timeout +[0-9]+[smh]? +|time +|env +|command +)"; "");
  def fix: . as $s | step | if . == $s then . else fix end;
  fix;

# The first program, with its directory dropped.
def prog: (capture("^(?<p>[^ \\t\\n;|&()<>]+)").p // "") | sub("^.*/"; "");

# Fine kind of a stripped command. A `for` or `while` loop takes the kind of its body.
def kind:
  . as $s | prog as $p
  | if ($p == "for" or $p == "while") then
      ($s | capture("(;|\\n)\\s*do\\s+(?<b>[\\s\\S]*)").b // "" | strip | kind)
    elif $p == "git" then
      ($s | capture("^git((\\s+-[Cc]\\s+\\S+)|(\\s+--?[a-z-]+(=\\S+)?))*\\s+(?<sub>[a-z][a-z-]*)").sub // "?") as $g
      | "git " + (if (["log","diff","show","commit","push","status"] | index($g)) then $g else "other" end)
    elif $p == "gh" then
      ($s | capture("^gh\\s+(?<sub>[a-z-]+)").sub // "?") as $g
      | "gh " + (if (["api","pr","issue","run"] | index($g)) then $g else "other" end)
    elif $p == "mise" then
      (if ($s | test("^mise\\s+(run|r)\\s")) then
         "mise run " + ($s | capture("^mise\\s+(run|r)\\s+(-\\S+\\s+)*[\"']?(?<t>[A-Za-z][A-Za-z0-9:_.-]*)").t // "?")
       else "mise other" end)
    elif $p == "cargo" then "cargo"
    elif $p == "sed" then (if ($s | test("^sed\\s+(-[a-zA-Z]*i|--in-place)")) then "sed -i" else "sed" end)
    elif (["grep","rg","find","ls","cat","head","tail","awk","jq","wt"] | index($p)) then $p
    else "other" end;

# Where a search or read points, from the text of its command or path. A heuristic:
# `$S` is the name sessions give the scratchpad; any other variable counts as the tree.
def target:
  if test("\\.claude/") then "~/.claude"
  elif test("/tmp/|\\$\\{?S\\}?/|scratchpad") then "scratch"
  else "tree" end;

# `git show <rev>:<path>` prints a file: a read of the tree at a revision.
def showpath: test("^git((\\s+-[Cc]\\s+\\S+)|(\\s+--?[a-z-]+(=\\S+)?))*\\s+show\\s+(-\\S+\\s+)*[^\\s:]*:[^\\s]");

def group:
  . as $k
  | if startswith("gh ") then "gh"
    elif startswith("git ") then "git"
    elif startswith("mise run ") then "mise run"
    elif (["grep","rg","find","ls"] | index($k)) then "grep/rg/find/ls"
    elif (["cat","sed","sed -i","head","tail","awk"] | index($k)) then "cat/sed/head/tail/awk"
    else $k end;

# The calls that search or read the tree: a Graphify graph could replace at most these.
# `sed` is every sed without -i: it prints.
def searchread: . as $k | (["grep","rg","find","ls","cat","sed","head","tail"] | index($k)) != null;

# A command prefix that is safe to print: secrets and e-mail shapes redacted, ids masked.
def mask:
  if test("token|secret|passw|apikey|api_key|bearer|authoriz|gh[pousr]_|sk-[A-Za-z0-9]|@[A-Za-z0-9-]+\\.[A-Za-z]"; "i") then "<redacted>"
  else gsub("/home/[a-z]+"; "~") | gsub("/tmp/claude-[0-9]+/[^ ]*"; "<scratch>") | gsub("-home-[A-Za-z0-9-]*"; "<project>")
       | gsub("[0-9a-f]{8}-[0-9a-f-]{27}"; "<uuid>") | gsub("[0-9a-f]{6,}"; "<hex>")
       | gsub("[\\n\\t]"; " ") end;

# nearest-rank percentile
def pct(p): sort | .[((p * length) | ceil) - 1];
def M: (. / 1e6 * 10 | round / 10);
def K1: (. / 1e3 * 10 | round / 10);
