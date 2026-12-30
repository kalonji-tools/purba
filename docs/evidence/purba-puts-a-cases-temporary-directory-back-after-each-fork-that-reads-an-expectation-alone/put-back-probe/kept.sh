#!/usr/bin/env bash
# Reads facts of a file on the purba of two builds, on ext4 and on tmpfs.
# Usage: kept.sh <bin of main> <bin of the build> <a folder on ext4> <a folder on tmpfs>
set -euo pipefail
for folder in "$3" "$4"; do
  for bin in "$1" "$2"; do
    [[ ${bin} == "$1" ]] && build=main || build=build
    work=$(mktemp -d "${folder}/kept-XXXXXX")
    echo "== ${build}, on $(stat -f --format=%T "${folder}")"
    TMPDIR=${work} "${bin}/purba" test_kept.py --random-seed 81 || echo "exit $?"
    rm -f -- "${work}/row"
    [[ ! -d ${work}/box ]] || rmdir "${work}/box/in" "${work}/box"
    [[ ! -d ${work}/five ]] || rm -f -- "${work}"/five/[a-e]
    [[ ! -d ${work}/five ]] || rmdir "${work}/five"
    rmdir "${work}"
  done
done
