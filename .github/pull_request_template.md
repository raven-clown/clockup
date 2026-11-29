## What and why

<!-- One or two sentences. Link the issue: Closes #123 -->

## Checks

- [ ] Tests added or updated, and they fail without this change
- [ ] Audio still cannot cross tenants (needed for any routing change)
- [ ] FiveM client behaviour and rust-mumble flags and HTTP API unchanged, or the change is in `docs/migrate.md`
- [ ] New user-facing errors are in `errors/catalog.toml` and the generated files are up to date
- [ ] Benchmark before and after on Windows and Linux attached (needed for `crates/proto` and `crates/route`)
- [ ] `CHANGELOG.md` updated under Unreleased, if users will notice
