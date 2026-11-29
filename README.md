# clockup

A Mumble voice server for FiveM, written in Rust. pma-voice and mumble-voip connect to it through `voice_externalAddress` and `voice_externalPort`, with no changes to their code. One process can serve several FiveM servers and keeps each server's voice separate.

Status: design stage, no code yet. See [docs/spec.md](docs/spec.md) and [docs/feature-matrix.md](docs/feature-matrix.md).

<p align="center">
  <img src="docs/images/architecture.svg" alt="FiveM servers on any machine give their players the voice address. Players connect to clockup directly, and each listen address has its own lane" width="820">
</p>

## What it does

- **Works with your voice resource as it is.** pma-voice and mumble-voip keep their code and convars.
- **Keeps servers apart.** A main server, a test server and a dev server can share one voice process without hearing each other.
- **Windows and Linux.** Windows is the main platform, and Linux is fully supported.
- **Capacity goals.** One full 2,048-player FiveM server in the first release, and 10,000 players on one node later. Benchmarks and load test results will be published with releases.
- **Short setup.** `clockup init` prints the lines to paste into `server.cfg`.
- **Clear errors.** `doctor` checks ports, firewall and convars. Every error has a code and a fix.
- **Same flags and HTTP API as rust-mumble,** so switching means replacing the binary.

## Why servers hear each other today

pma-voice puts each player in a Mumble channel named after their grid cell, and reaches other players by their FiveM server id. Both repeat across FiveM servers. When two servers share one Murmur or rust-mumble, players in grid 214 on one server land in the same channel as players in grid 214 on the other, and hear each other. clockup gives every server its own channels, sessions and voice targets. Phase 0 records a real client to confirm the exact names.

<p align="center">
  <img src="docs/images/separation.svg" alt="Left: a shared Mumble server puts grid 214 from two FiveM servers in one channel. Right: clockup keeps a channel 214 for each server" width="820">
</p>

## Getting started (planned)

1. Download `clockup` for Windows or Linux from the releases page, or use the Docker image.
2. Run the first-time setup:

   ```shell
   clockup init
   ```

   It picks a port, makes a certificate, adds your first server and prints the lines for its `server.cfg`:

   ```
   setr voice_externalAddress "203.0.113.10"
   setr voice_externalPort 64738
   setr voice_externalDisallowJoin 1
   setr voice_hideEndpoints 1
   ```

3. Paste them into `server.cfg` and restart the FiveM server.

More servers on the same node, each on its own port:

```shell
clockup add police
```

If the machine has more than one IP, servers can use the same port on different IPs:

```shell
clockup add police --listen 203.0.113.11:64738
```

The FiveM servers can run anywhere, on this machine or others. Players connect to clockup directly, so only the listen address tells servers apart.

Radio and call detail in `clockup status` (optional). Add the small `clockup-link` resource next to your voice resource. It changes nothing in pma-voice or mumble-voip. `clockup add` prints these lines:

```
ensure pma-voice
ensure clockup-link
set clockup_api "http://203.0.113.10:8080"
set clockup_key "ck_police_..."
```

Use `set` for the key, not `setr`, so players never receive it. Without `clockup-link`, everything else works and radio or call audio shows as `direct`.

Something not working:

```shell
clockup doctor --cfg path/to/server.cfg
```

Run it in the background:

```shell
clockup service install
```

## Commands

<p align="center">
  <img src="docs/images/status.svg" alt="clockup status shows each server's listen address, players, how many are talking, on radio and on calls, packet loss and state, then lists problems with an error code and a fix" width="820">
</p>

<p align="center">
  <img src="docs/images/status-server.svg" alt="clockup status city shows who is talking nearby, on each radio channel and on calls, the radio channels with members, and a player table with id, name, state, grid, radio, call, ping, loss, link and time online" width="820">
</p>

| Command | What it does |
|---|---|
| `clockup` | Run |
| `clockup init` | First run setup |
| `clockup add <name>` | Add a FiveM server and print its convars. `--listen <ip>:<port>` picks the address |
| `clockup list` | List servers |
| `clockup remove <name>` | Remove a server |
| `clockup status` | All servers: players, talking, radio, calls, packet loss and problems. `--watch` keeps it live |
| `clockup status <server>` | Who is talking nearby, on radio and on calls, radio channels and every player |
| `clockup status <server> <id>` | One player: state, position, radio, call, ping, loss and client |
| `clockup doctor` | Find problems and say how to fix them |
| `clockup check` | Check the config file |
| `clockup logs` | Logs, filtered by server, level or error code |
| `clockup service install` | Install as a Windows service or a systemd unit |
| `clockup firewall` | Show or apply the firewall rule for the ports |
| `clockup migrate <file>` | Import rust-mumble flags or `murmur.ini` |

Every command takes `--json`. Errors are listed in [docs/errors.md](docs/errors.md).

## Coming from rust-mumble

Replace the binary. The flags and the HTTP API (`/mute`, `/deaf`, `/status`, `/metrics`) are the same. Run `clockup migrate` with your old command line to move to a config file if you want one.

## Contributing

Issues and pull requests are welcome. Read [CONTRIBUTING.md](CONTRIBUTING.md) first, pick an issue labelled `good first issue` or `help wanted`, and ask questions in Discussions. The code rules are in [AGENTS.md](AGENTS.md). Report security problems privately as described in [SECURITY.md](SECURITY.md).

## License

[Apache-2.0](LICENSE)

## Credits

- [rust-mumble](https://github.com/AvarianKnight/rust-mumble) is the reference for FiveM client behaviour and the benchmark baseline.
- [pma-voice](https://github.com/AvarianKnight/pma-voice) and [mumble-voip](https://github.com/FrazzIe/mumble-voip-fivem) are the voice resources this server is built for.
