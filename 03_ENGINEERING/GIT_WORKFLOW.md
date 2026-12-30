# Git workflow

- Inspect `git status` before editing; preserve unrelated changes.
- Keep `target/`, secrets, local databases, logs and machine-specific files out of Git.
- Review `git diff` and `git diff --staged`.
- Keep changes small and logically grouped; add tests/docs with behavior changes.
- Never rewrite shared history or force-push.
- Do not commit, push, merge, tag, deploy or release unless asked.
- Never commit keys, tokens or credentials.
