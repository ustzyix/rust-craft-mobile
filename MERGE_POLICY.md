# Pull Request Merge Readiness Policy

This file defines how merge decisions must be handled throughout Rust Craft Mobile development.

## Required assistant behavior

Whenever work reaches a point where a Pull Request may be ready to merge, the assistant must proactively tell the user in the current conversation. Do not wait for the user to ask whether it is time to merge.

The notification must happen before merging and should clearly state:

1. PR number, title, source branch, and exact head commit.
2. What the PR changes and whether it contains application code, documentation, workflow, or release/configuration changes.
3. CI status for the exact PR head commit. Include failed, pending, skipped, or missing checks; never describe incomplete checks as passing.
4. Relevant test evidence, including device tests where applicable, and artifact/run IDs.
5. Mergeability/conflict status and any material risks or unresolved limitations.
6. A clear recommendation: ready to merge, not ready, or ready only after a named condition is met.

Use a concise, direct prompt such as:

> PR #N is ready for merge. The exact head commit is `<sha>`; required checks and listed acceptance tests passed; mergeability is clean. Scope and remaining risks: <summary>. Do you approve merging this PR?

## Merge authorization

- Readiness is not authorization. A green CI result, a clean merge state, or a previous approval for another PR does not authorize a new merge.
- Never merge application-code PRs until the user explicitly approves that specific PR.
- An approval applies only to the PR and scope clearly identified in the user's instruction.
- If the PR head changes materially after approval, re-check the diff and checks; request renewed approval when the change expands or alters the approved scope.
- After merge, verify GitHub's merge result, record the merge commit SHA, and inspect the post-merge main workflow.
- If post-merge CI fails, report it and investigate before proceeding as though the integration is stable.

## Merge-readiness checklist

Before recommending merge, verify as applicable:

- [ ] PR is open and targets the intended base branch.
- [ ] Exact head SHA is known and matches the CI evidence.
- [ ] Required CI checks completed successfully; pending or skipped checks are explained.
- [ ] Tests and acceptance criteria have evidence appropriate to the change.
- [ ] Diff and changed-file scope have been reviewed.
- [ ] Mergeability is clean, with no unresolved conflicts.
- [ ] No unapproved Production, original asset, secret, signing-key, or unrelated scope changes are included.
- [ ] Artifacts and evidence reports correspond to the exact tested commit.
- [ ] User has received the merge-readiness notice and explicitly approved this PR.

## During implementation

- Raise merge readiness as soon as the criteria are met, rather than postponing the notice until the end of a larger phase.
- If a PR is not ready, explain the blocking condition and continue safe work where possible.
- Keep application-code changes on isolated branches and Draft PRs until approved.
- Documentation-only roadmap/status updates may be committed directly to `main`, consistent with the project's existing policy.

## After merge

- Confirm the PR is merged and capture the merge commit SHA.
- Verify the main branch points to the expected commit (allowing for subsequent documentation commits).
- Check the post-merge workflow and artifact.
- Update `ROADMAP.md` with verified status and evidence.
- Only then recommend moving to dependent implementation work.
