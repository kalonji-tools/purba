#!/usr/bin/env bash
set -e
s=$1/settings.json
jq '.permissions.defaultMode="default"' $s >$s.n && mv $s.n $s
mkdir -p $2/.claude
jq -n --slurpfile off skills-off.json '{enableArtifact:false,permissions:{deny:["Workflow","ReportFindings"]},skillOverrides:$off[0],disableClaudeAiConnectors:true}' >$2/.claude/settings.json
