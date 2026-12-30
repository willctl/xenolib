# Working on XenoLib

- Run the checks in [Contributing](CONTRIBUTING.md#run-the-checks) with the pinned toolchain.
  Keep application code in the consuming repositories.
- Keep wire identifiers, signature inputs and storage formats stable. Review
  fixture changes independently. Use synthetic examples and test keys only.
- Keep personal paths, hosts, credentials, session data and planning notes out
  of Git. Check the staged diff and commit only your own changes.
- Use Conventional Commits with a plain subject and a body explaining why.
  Use Will's established author and committer identity. Omit trailers.
- Keep crate tests and known answers here. Test application behavior in the
  app that owns it. Update both consumers to the same full Git revision.
