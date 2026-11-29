# Contributing

Thanks for wanting to help. Bug reports, ideas, docs fixes, benchmarks and code are all welcome.

## Before you start

- Look through the open issues first. `good first issue` marks small, well scoped work. `help wanted` marks work nobody has picked up yet.
- For anything bigger than a small fix, open an issue or a discussion first so we agree on the approach before you write code.
- Say on the issue that you are working on it, so two people do not do the same work.
- Questions go to Discussions, not issues.
- Security problems never go in a public issue. See [SECURITY.md](SECURITY.md).

## Set up

You need the latest stable Rust and `cargo-nextest`.

```shell
git clone https://github.com/raven-clown/clockup
cd clockup
cargo build --workspace
cargo nextest run --workspace
```

Tests need no network and no FiveM server. Windows and Linux are both supported for development.

The code rules are in [AGENTS.md](AGENTS.md). The most important ones:

- Audio must never cross from one FiveM server to another. Routing changes come with a test that proves it.
- The FiveM Mumble client and the rust-mumble flags and HTTP API keep working exactly as before.
- Every user-facing error has a code in `errors/catalog.toml`. See [docs/errors.md](docs/errors.md).
- Changes to the hot path include benchmark results.

## Reporting a bug

Use the bug report form. The error code (for example `NET-0003`) is the most useful thing you can give us. Include the output of `clockup doctor` and remove any keys, passwords and IPs first.

## Pull requests

1. Fork the repository and create a branch named `feat/<topic>`, `fix/<topic>`, `docs/<topic>`, `ci/<topic>` or `chore/<topic>`.
2. Write [Conventional Commits](https://www.conventionalcommits.org/) messages, for example `fix(proto): reject voice packets shorter than the header`.
3. Add a line to `CHANGELOG.md` under Unreleased for anything users will notice.
4. Keep one topic per pull request. Small pull requests get reviewed faster.
5. Fill in the pull request template and link the issue with `Closes #123`.

CI runs the tests on Windows and Linux, clippy, rustfmt, the error catalog check and a dependency audit. Only the parts your change touches run, so a docs-only pull request finishes in seconds. Workflows from first-time contributors wait for a maintainer to approve them, so a pending check right after you open the pull request is normal.

Pull requests are squash-merged, so the title becomes the commit on main. Write it as a Conventional Commit too.

## Code of conduct

Everyone taking part follows the [Code of Conduct](CODE_OF_CONDUCT.md).

## License

By contributing you agree that your work is licensed under the [Apache License 2.0](LICENSE), the same as the rest of the project. Code adapted from rust-mumble keeps its MIT notice and credit.
