#!/usr/bin/env bash
set -e
s=$1/settings.json
jq '.permissions.defaultMode="default"| .' $s >$s.n && mv $s.n $s
mkdir -p $2/purba/.claude
jq -n --slurpfile off skills-off.json '{enableArtifact:false,permissions:{deny:["Workflow","ReportFindings","Agent(statusline-setup)","Agent(Plan)","Agent(claude)"]},skillOverrides:$off[0],enabledPlugins:{"superpowers@superpowers-marketplace":false,"property-based-testing@trailofbits":false},disableClaudeAiConnectors:true}' >$2/purba/.claude/settings.json
