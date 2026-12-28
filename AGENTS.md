# Working on Typisch

- Run `scripts/check.sh` before opening a pull request.
- Linux is the main platform. macOS must keep working.
- One change per pull request. Its title becomes the commit message: `type(scope): summary`.
- The title also decides the next version and the changelog: `feat`, `fix`, `perf` and `revert` appear there, so use them only for changes users notice and write the summary for them. Mark breaking changes with `!`. A check enforces the format.
- Never edit the version, `release-date` or `CHANGELOG.md` by hand, and never merge the release pull request; releasing is the owner's decision.
- When the pull request is ready, comment `@coderabbitai review` if no review has started. Fix all findings in one push.
- Run `gh pr merge --auto --squash` only after the final review. If CodeRabbit is rate limited, wait.
- Ask the owner before merging changes to `.github/`, `.coderabbit.yaml` or the Typst version.
- Never change repository settings, bypass the merge gate or approve your own work.
