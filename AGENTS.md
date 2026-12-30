# Working on XenoLib

- Run the checks in [README](README.md#verify-a-change) with the pinned toolchain.
  Keep application code in the consuming repositories.
- Keep wire identifiers, signature inputs and storage formats stable. Review
  fixture changes independently. Use synthetic examples and test keys only.
- Keep personal paths, hosts, credentials, session data and planning notes out
  of Git. Check the staged diff and commit only your own changes.
- Use Conventional Commits with a plain subject and a body explaining why.
  Use Will's established author and committer identity. Omit trailers.
- When updating both consumers, pin them to the same full Git revision and
  check each application's lockfile, tests and documentation.
