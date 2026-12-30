#!/usr/bin/env bash
# run.sh <venv> <folder>: what purba prints for each test module of the folder
cd "$2" || exit 2
for f in test_*.py; do
  PYTHONPATH="${PWD}" "$1/bin/purba" "${f}" --random-seed 81 2>&1 | grep -E '^test_|^ +⚠|^[0-9]+ cases?:'
done
