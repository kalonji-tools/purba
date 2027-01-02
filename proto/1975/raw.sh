#!/usr/bin/env bash
# PROTOTYPE (#1975), throwaway: writes raw/, each measure on its own. raw.sh <group>...
# A group is a word of the case below. Groups that time something want a quiet machine.
set -uo pipefail
cd "$(dirname "$0")" || exit 1
T=/tmp/claude-1975 R=$PWD/raw; mkdir -p raw
py=$T/venv-main-3.12/bin/python
at() { echo "$T/venv-main-$1/bin/purba $T/venv-proto-$1/bin/purba"; }
for group in "$@"; do
  case $group in
    probe) for v in 3.12 3.13 3.14; do
        WAYS="off folder record mark" SHOW=1 PROBE_JOBS=6 $py -I probe.py $(at $v) >"$R/probe-$v.txt" 2>&1 &
      done; wait ;;
    libraries) $py -I libraries.py $(at 3.12) $T/packages-3.12 numpy pandas scipy matplotlib matplotlib.pyplot \
        requests httpx aiohttp sqlalchemy django flask fastapi pydantic attrs click rich jinja2 yaml lxml.etree \
        PIL.Image cryptography.fernet boto3 redis celery hypothesis networkx sklearn trio anyio coverage tqdm \
        freezegun zope.interface >"$R/libraries.txt" 2>&1 ;;
    small) for p in click jinja attrs rich; do
        $py -I suites.py $(at 3.12) $T/packages-3.12 $T/repos/$p 3
      done >"$R/suites-small.txt" 2>&1 ;;
    pydantic) $py -I suites.py $(at 3.12) $T/packages-3.12 $T/repos/pydantic 3 >"$R/suites-pydantic.txt" 2>&1 ;;
    networkx) for way in main record folder mark; do
        WAYS=$way $py -I suites.py $(at 3.12) $T/packages-3.12 $T/repos/networkx 1 >"$T/nx-$way" 2>&1 &
      done; wait; cat $T/nx-{main,record,folder,mark} >"$R/suites-networkx.txt" ;;
    memory) for p in click jinja attrs rich pydantic networkx; do
        WAYS="main folder folder+KEEP" MEMORY=1 $py -I suites.py $(at 3.12) $T/packages-3.12 $T/repos/$p 1 >"$T/mem-$p" 2>&1 &
      done; wait; cat $T/mem-{click,jinja,attrs,rich,pydantic,networkx} >"$R/memory.txt" ;;
    one) ./one.sh $(at 3.12) $T/packages-3.12 30 networkx numpy click PIL.Image >"$R/one-module.txt" 2>&1 ;;
    *) echo "no group $group" ;;
  esac
done
