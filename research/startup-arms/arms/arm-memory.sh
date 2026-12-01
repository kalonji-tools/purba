#!/usr/bin/env bash
set -e
s=$1/settings.json
jq '.permissions.defaultMode="default"| .autoMemoryEnabled=false' --slurpfile off skills-off.json $s >$s.n && mv $s.n $s
