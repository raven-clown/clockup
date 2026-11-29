# Feature matrix

How this server compares with the other voice servers that pma-voice and mumble-voip can use.

Words used in the tables:

- **yes:** checked in source or primary docs
- **partly:** only in part, or only from a secondary source
- **no:** does not have it
- **unchecked:** not checked yet
- **n/a:** does not apply

The last column is the plan from [spec.md](spec.md). Nothing in it is built yet. Every row has to match or beat the best of the others.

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
| Several FiveM servers on one process without hearing each other | yes, one per game server anyway | partly, virtual servers set up through Ice | no, checked in source | yes |
| One listen address (IP and port) per server, same port allowed on other IPs | n/a | partly, per virtual server | no, one `--listen` | yes, `add --listen` |
| FiveM servers on other machines share one voice node | no | yes | yes | yes |
| Adding a server takes one command | n/a | no | no | yes, `add` |
| Warns when two FiveM servers share one listen address | no | no | no | yes, `doctor` |
| Cross-server radio, opt-in | no | no | no | yes, later |

## Security

| | FiveM built-in | Murmur | rust-mumble | This project |
|---|---|---|---|---|
| Only FiveM clients by default | unchecked | no | partly, with a flag | yes |
| Packet size checked before reading | unchecked | unchecked | yes, `MAX_TCP_SIZE` | yes |
| Rate limits per IP | unchecked | partly | unchecked | yes |
| Automatic short bans for abuse | unchecked | no | no | yes |
| One HTTP API key per server | n/a | n/a | no, one basic auth user | yes |
| Player IPs hidden in status and logs by default | n/a | unchecked | unchecked | yes, `--show-ip` to see them |
| Per-player tokens | no | no | no | yes, later, with `clockup-link` |

## Performance

No numbers yet. They will come from our own benchmark, run on Windows and Linux, once there is code.

| | FiveM built-in | Murmur | rust-mumble | This project |
|---|---|---|---|---|
| Players on one node | 2,048 per server, the OneSync limit | unchecked | partly, an issue reports 1,000+ players working after a fix | goal: 2,048 in Phase 1, 10,000 later, load tested before each release |
| Load test tool included | no | no | no | yes, `bench/swarm` |
| Runs on its own machine | no | yes | yes | yes |
| Multithreaded | unchecked | partly | yes | yes |
| Sharded UDP on Linux | unchecked | unchecked | yes | yes |
| A tuned UDP path on Windows | unchecked | unchecked | unchecked | yes |
| Added latency, p50 and p99 | unchecked | unchecked | unchecked | goal: lowest measured |
| CPU per 100 talking players | unchecked | unchecked | unchecked | goal: lowest measured |
| Memory per player | unchecked | unchecked | unchecked | goal: lowest measured |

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
| Player list with channel and voice targets | no | partly, through Ice | yes, `GET /status` | yes, `status <server>` |
| Who is talking nearby, on radio and on calls | no | no | no | yes, `status <server>`, radio and calls need `clockup-link` |
| Radio channels with members and talkers | no | no | no | yes, needs `clockup-link` |
| Radio channel names | no | no | no | yes, `radio_names` in the config |
| One player: ping, loss, position, time online, client | no | partly, through Ice | partly, `GET /status` has packet counters | yes, `status <server> <id>` |
| Error codes with a fix | no | no | no | yes |
| Logs that do not flood | unchecked | unchecked | partly, open issue on crypt reset spam | yes, rate-limited |

## Sources

- rust-mumble: source of [AvarianKnight/rust-mumble](https://github.com/AvarianKnight/rust-mumble), README, `src/http/`, issues and commits up to 2026-11-15, read on 2026-11-29
- pma-voice: source of [AvarianKnight/pma-voice](https://github.com/AvarianKnight/pma-voice), its convars for external servers
- Murmur and FiveM built-in voice: not checked against primary docs yet. Every "partly" and "unchecked" there gets checked in Phase 0, including the Murmur virtual server and Ice rows.
