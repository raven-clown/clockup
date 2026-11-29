# clockup

A voice server for FiveM, written in Rust. pma-voice and mumble-voip use it as they are: point `voice_externalAddress` at it and you are done. One process serves many FiveM servers without their players hearing each other.

Status: design stage, no code yet. See [docs/spec.md](docs/spec.md) and [docs/feature-matrix.md](docs/feature-matrix.md).

<p align="center">
  <img src="docs/images/architecture.svg" alt="Three FiveM servers point voice_externalAddress at one clockup process, which keeps a separate lane for each server" width="820">
</p>

## Why use it

- **No changes to your voice resource.** pma-voice and mumble-voip keep their code and convars.
- **Servers stay apart.** Run your city, your police test server and your dev server on one voice process. Audio never crosses between them.
- **Fast on Windows, fine on Linux.** Built for the machine most FiveM servers run on, with published benchmarks.
- **Built for big numbers.** The target is 10,000 players on one node, well past the 2,048 a single FiveM server holds today. Every release is load tested at that size.
- **Easy to set up.** Two commands from download to talking.
- **Tells you what is wrong.** `doctor` finds blocked ports, wrong convars and shared ports, and every error has a code and a fix.
- **Switch from rust-mumble in place.** Same flags, same HTTP API.

## Why servers hear each other today

pma-voice names its Mumble channels after radio numbers, grid cells and player ids. When two FiveM servers share one Murmur or rust-mumble, radio 1 on one server is the same channel as radio 1 on the other. clockup gives every server its own copy of every channel.

<p align="center">
  <img src="docs/images/separation.svg" alt="Left: a shared Mumble server merges radio 1 from two FiveM servers. Right: clockup keeps radio 1 separate for each server" width="820">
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

More servers on the same node:

```shell
clockup add police
```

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
  <img src="docs/images/status.svg" alt="clockup status shows each server's port, players, talking count, packet loss and state, then lists problems with an error code and a fix" width="820">
</p>

| Command | What it does |
|---|---|
| `clockup` | Run |
| `clockup init` | First run setup |
| `clockup add <name>` | Add a FiveM server and print its convars |
| `clockup list` | List servers |
| `clockup remove <name>` | Remove a server |
| `clockup status` | Servers, players, packet loss and problems. `--watch` keeps it live |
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
