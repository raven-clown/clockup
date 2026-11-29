# AGENTS.md

How to work on this code. Read all of it before changing anything. These rules apply to every commit and every pull request.

## What this is

A Mumble voice server for FiveM, written in Rust. pma-voice and mumble-voip connect to it unchanged through `voice_externalAddress` and `voice_externalPort`. It keeps each FiveM server's audio apart, and it only routes Opus packets: it never decodes or mixes audio.

The design is in `docs/spec.md`. Read it before any large change.

## Layout (planned)

```
crates/
  node/      clockup binary: argument parsing and command wiring only
  cli/       one module per command (init, add, status, doctor, ...) and the output helpers
  proto/     Mumble protocol: framing, protobuf, varint, crypt
  tenant/    servers on this node: TenantId, ports, limits
  route/     voice routing by tenant, channel and voice target
  api/       HTTP API, including the rust-mumble routes
  config/    config file, defaults, reload on save
  errors/    error codes generated from errors/catalog.toml
xtask/     code generation and release helpers
errors/
  catalog.toml   the single source of truth for error codes
docs/      spec, feature matrix, errors, config, api, migrate
bench/     benchmarks against FiveM built-in voice, Murmur and rust-mumble
  swarm/   load tool that simulates thousands of FiveM clients
```

### How code is split

- One concern, one crate. One command, one module in `cli`. A reviewer opens one place and sees the whole thing.
- `proto` knows nothing about tenants or the CLI. `route` knows nothing about the CLI. Dependencies only point down.
- Every config value has a default and a one-line note next to it.
- Small functions that do one thing, named for what they do.

## Commands

```shell
cargo build --workspace
cargo nextest run --workspace
cargo test --workspace --doc
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
cargo run -p xtask -- errors           # regenerate files from errors/catalog.toml
cargo run -p xtask -- errors --check
```

CI runs all of these. A pull request that fails any of them cannot merge.

## Rules that are never broken

1. **Servers stay apart.** Every piece of state (sessions, channels, voice targets, users) has a `TenantId` in its key. No function looks up state without a tenant. Any change to routing comes with a test that proves audio does not cross tenants.
2. **The FiveM client keeps working.** Behaviour the CitizenFX Mumble client relies on, listed in section 4.1 of `docs/spec.md`, does not change. A test replays recorded client traffic.
3. **rust-mumble compatibility.** The flags and HTTP routes in section 4.3 of `docs/spec.md` keep their names, bodies and status codes.
4. **Errors.** Every error a user can see has a code from `errors/catalog.toml` and a fix. Never write an error message by hand. Add the code to the catalog and run `cargo run -p xtask -- errors`. Never change the meaning of a code or reuse one. See `docs/errors.md`.
5. **Easy to use.** A new feature works with its default. Never add a required config key or flag.
6. **Secrets.** API keys and passwords never appear in logs, errors, fixtures or test snapshots.
7. **Untrusted input.** Check the length of every packet before reading it. No `unwrap` or `expect` on network data. No `unsafe` without a benchmark that shows it is needed and a written reason.

## Versions

- Always the latest: the newest stable Rust (`rust-toolchain.toml` tracks `stable`), the newest edition (2024 today), and the newest release of every dependency and GitHub Action.
- The minimum supported Rust version is the current stable. No code paths for older compilers.
- Dependabot opens updates weekly. Take them quickly instead of pinning old versions. Actions are pinned by commit SHA with the version in a trailing comment.

## Writing code

- Write the test first, then the code that makes it pass.
- No `unwrap` or `expect` outside tests. Return a `Result` with an error code.
- Keep comments rare, short and casual, like telling another dev why. Never restate what the code says. Example: `// windows has no SO_REUSEPORT balancing, so we fan out recv on one socket`.
- The hot path (receive, decrypt, route, encrypt, send) does not allocate per packet and never holds a lock across `.await`.
- Windows is the main platform, and Linux is fully supported. Every test passes on both. Build paths with `Path`, and never assume `/` or case-sensitive file names.
- Tests never use the network outside the machine and never `sleep` to wait. Wait on something that says the work is done.

## CLI output

- Tables line up. Status words are short: `ok`, `idle`, `full`, `down`.
- Colour only on a terminal. Plain text when piped. `NO_COLOR` turns colour off.
- No emoji anywhere: CLI output, logs, docs, comments, commits, issues and pull requests.
- Every command supports `--json` with the same data as the text output.
- Problems print their code, what happened and the fix, in that order.
- Output works in Windows Terminal, PowerShell and cmd.

## Performance

A pull request that touches `crates/proto` or `crates/route` includes benchmark results from `bench/`, before and after, on Windows and Linux. It does not merge if latency, CPU or memory gets worse without an agreed reason.

Capacity targets are in section 7.1 of `docs/spec.md`: a full 2,048-player FiveM server from the first release, and 10,000 players comfortably on one node as the goal. Routing work per packet must not grow with the number of players. Recipient lists are rebuilt on change, never per packet. Every release runs the full 10,000-player swarm and publishes the result.

## Writing

- Everything in the repository is in English: docs, error messages, commit messages, pull requests and issues.
- Write plainly and briefly. No marketing language.

## Commits and pull requests

- Branch names: `feat/<topic>`, `fix/<topic>`, `docs/<topic>`, `ci/<topic>`, `chore/<topic>`.
- Commit messages follow Conventional Commits, for example `fix(route): never send audio across tenants when a voice target is empty`.
- No `Co-Authored-By` trailers.
- One topic per pull request. Pull requests are squash-merged with the title as the commit message.
- Every pull request has labels, a milestone and an assignee, and gets a code review before merge, even when CI is green.
- Add a line to `CHANGELOG.md` under Unreleased for anything users will notice.
