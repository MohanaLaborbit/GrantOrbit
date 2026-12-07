#!/bin/bash
# Run from the Actions checkout after a successful public-data sync.
# Git worktrees share the checkout's existing credential configuration.
set -euo pipefail
: "${RUNNER_TEMP:?RUNNER_TEMP must name the runner temporary directory}"
publish_dir="$RUNNER_TEMP/funding-publish"
if git ls-remote --exit-code origin refs/heads/funding-data >/dev/null 2>&1; then
  git fetch origin funding-data
  git worktree add --detach "$publish_dir" FETCH_HEAD
else
  git worktree add --detach "$publish_dir" HEAD
  git -C "$publish_dir" checkout --orphan funding-data-initial
  git -C "$publish_dir" rm -r -q --cached .
fi
cp funding.db catalogue.json "$publish_dir/"
git -C "$publish_dir" config user.name 'GrantOrbit catalogue bot'
git -C "$publish_dir" config user.email 'github-actions[bot]@users.noreply.github.com'
git -C "$publish_dir" add -f funding.db catalogue.json
if git -C "$publish_dir" diff --cached --quiet; then exit 0; fi
git -C "$publish_dir" commit -m 'Refresh verified public funding catalogue'
git -C "$publish_dir" push origin HEAD:refs/heads/funding-data
