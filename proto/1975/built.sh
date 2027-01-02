#!/usr/bin/env bash
# PROTOTYPE (#1975), throwaway: writes the times of built/, one project at a time. The other files: see README.md.
T=/tmp/claude-1975; P=/home/snregales/Projects/kalonji-tools/purba.proto-1975-holder/proto/1975; O=$T/port
py=$T/venv-main-3.12/bin/python; two="$T/venv-base-3.12/bin/purba $T/venv-code-3.12/bin/purba"
for p in click jinja attrs rich; do WAYS="main folder" $py -I $P/suites.py $two $T/packages-3.12 $T/repos/$p 5; done >"$O/suites-small.txt" 2>&1
for p in pydantic networkx; do WAYS="main folder" $py -I $P/suites.py $two $T/packages-3.12 $T/repos/$p 3 >"$O/suites-$p.txt" 2>&1; done
echo done
