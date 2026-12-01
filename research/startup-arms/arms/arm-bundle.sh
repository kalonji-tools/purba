#!/usr/bin/env bash
set -e
s=$1/settings.json
jq '.permissions.defaultMode="default"| . * {enableArtifact:false,permissions:{deny:["Workflow","ReportFindings","Agent(statusline-setup)","Agent(Plan)","Agent(claude)"]},skillOverrides:$off[0],enabledPlugins:{"superpowers@superpowers-marketplace":false,"property-based-testing@trailofbits":false},disableClaudeAiConnectors:true}' --slurpfile off skills-off.json $s >$s.n && mv $s.n $s
