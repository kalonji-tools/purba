#!/usr/bin/env bash
set -e
s=$1/settings.json
jq '.permissions.defaultMode="default"| .permissions.deny=["Agent(statusline-setup)","Agent(Plan)","Agent(claude)"]' --slurpfile off skills-off.json $s >$s.n && mv $s.n $s
