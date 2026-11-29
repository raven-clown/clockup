# Feature matrix

How this server compares with the other voice servers that pma-voice and mumble-voip can use.

Words used in the tables:

- **yes:** checked in source or primary docs
- **partly:** only in part, or only from a secondary source
- **no:** does not have it
- **unchecked:** not checked yet
- **n/a:** does not apply

The last column is what this project has to ship. Every row has to match or beat the best of the others.

## Works with existing setups

| | FiveM built-in | Murmur | rust-mumble | This project |
|---|---|---|---|---|
| pma-voice with no changes | yes | partly | yes | yes |
| mumble-voip with no changes | yes | partly | unchecked | yes |
| Same CLI flags as rust-mumble | n/a | no | yes | yes |
| Same HTTP API as rust-mumble | no | no | yes | yes |
| Import an old config | n/a | no | no | yes, `migrate` |

## Keeping servers apart

| | FiveM built-in | Murmur | rust-mumble | This project |
|---|---|---|---|---|
| Several FiveM servers on one process without hearing each other | yes, one per game server anyway | no | no, checked in source | yes |
| Adding a server takes one command | n/a | no | no | yes, `add` |
| Warns when two FiveM servers share one port | no | no | no | yes, `doctor` |
| Cross-server radio, opt-in | no | no | no | yes, later |

## Security

| | FiveM built-in | Murmur | rust-mumble | This project |
|---|---|---|---|---|
| Only FiveM clients by default | unchecked | no | partly, with a flag | yes |
| Packet size checked before reading | unchecked | unchecked | yes, `MAX_TCP_SIZE` | yes |
| Rate limits per IP | unchecked | partly | unchecked | yes |
| Automatic short bans for abuse | unchecked | no | no | yes |
| One HTTP API key per server | n/a | n/a | no, one basic auth user | yes |
| Per-player tokens | no | no | no | yes, later, with the companion resource |

## Performance

All numbers come from our own benchmark, run on Windows and Linux.

| | FiveM built-in | Murmur | rust-mumble | This project |
|---|---|---|---|---|
| Players on one node | 2,048 per server, the OneSync limit | unchecked | partly, an issue reports 1,000+ players working after a fix | 10,000, tested before every release |
| Load test tool included | no | no | no | yes, `bench/swarm` |
| Runs on its own machine | no | yes | yes | yes |
| Multithreaded | unchecked | partly | yes | yes |
| Sharded UDP on Linux | unchecked | unchecked | yes | yes |
| A tuned UDP path on Windows | unchecked | unchecked | unchecked | yes |
| Added latency, p50 and p99 | unchecked | unchecked | unchecked | lowest measured |
| CPU per 100 talking players | unchecked | unchecked | unchecked | lowest measured |
| Memory per player | unchecked | unchecked | unchecked | lowest measured |

## Running it

| | FiveM built-in | Murmur | rust-mumble | This project |
|---|---|---|---|---|
| Ready-made binaries | n/a | yes | no, build it yourself | yes, Windows, Linux, Docker |
| Runs with no config file | yes | partly | yes, flags only | yes |
| First-run setup command | n/a | no | no | yes, `init` |
| Problem finder | no | no | no | yes, `doctor` |
| Windows service install | n/a | partly | no | yes, `service install` |
| Firewall rule helper | no | no | no | yes, `firewall` |
| Config reload without restart | n/a | partly | no | yes |
| `--json` output on every command | n/a | no | no | yes |

## Seeing what happens

| | FiveM built-in | Murmur | rust-mumble | This project |
|---|---|---|---|---|
| Prometheus metrics | no | partly, through extras | yes | yes, labelled by server |
| Live status in the terminal | no | no | no | yes, `status --watch` |
| Error codes with a fix | no | no | no | yes |
| Logs that do not flood | unchecked | unchecked | partly, open issue on crypt reset spam | yes, rate-limited |

## Sources

- rust-mumble: source of [AvarianKnight/rust-mumble](https://github.com/AvarianKnight/rust-mumble), README, `src/http/`, issues and commits up to 2026-11-15, read on 2026-11-29
- pma-voice: source of [AvarianKnight/pma-voice](https://github.com/AvarianKnight/pma-voice), its convars for external servers
- Murmur and FiveM built-in voice: not checked against primary docs yet. Every "partly" and "unchecked" there gets checked in Phase 0.
