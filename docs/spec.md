# Spec: clockup, a voice server for FiveM

Status: design, no code yet. Feature comparison: [feature-matrix.md](feature-matrix.md).

## 1. Goal

A Mumble voice server written in Rust that pma-voice and mumble-voip use as they are, by pointing `voice_externalAddress` and `voice_externalPort` at it. Compared with FiveM's built-in voice, Murmur and rust-mumble, it should be:

1. **Compatible:** pma-voice and mumble-voip work with no changes to their code or their convars.
2. **Separated:** many FiveM servers share one process, and audio never crosses from one server to another.
3. **Faster and lighter:** lower added latency, less CPU and memory per player, measured with published benchmarks. One node handles a full 2,048-player FiveM server from the first release, and the goal is 10,000 players comfortably.
4. **Easy:** it runs with no config file, on Windows first and Linux too, and connecting a FiveM server takes one command.
5. **Clear:** the CLI shows what is happening and explains every problem with an error code and a fix.

## 2. Not in scope

- A Lua resource that replaces pma-voice or mumble-voip. They stay as they are.
- Decoding or mixing audio. The server only routes Opus packets. Radio and phone effects stay on the client, done by pma-voice through FiveM's submixes.
- TeamSpeak and SaltyChat.
- A small companion resource is possible later, only for things that cannot work without one, such as per-player tokens. The core never needs it.

## 3. Who uses it

- **A small server** keeps using FiveM's built-in voice. It does not need this.
- **A server that grows,** runs several FiveM servers, or wants voice off the game machine runs this on the same or another machine.
- **A server already on rust-mumble or Murmur** switches with `migrate`, keeping the same flags and HTTP API.

## 4. Compatibility

### 4.1 FiveM's Mumble client

Everything pma-voice and mumble-voip make the CitizenFX Mumble client send has to work:

- Version, Authenticate, CryptSetup, Ping, PermissionQuery, CodecVersion, UserStats
- ChannelState with temporary channels, and UserState
- VoiceTarget with at least 30 targets, the limit rust-mumble raised to
- Opus voice packets with positional data
- UDP, with tunnelling over TCP when UDP is blocked

The exact message set is confirmed in Phase 0 by recording a real FiveM client against rust-mumble.

### 4.2 Convars on the FiveM side

pma-voice and mumble-voip reach an external server through these. `add` prints the right values:

- `voice_externalAddress`, `voice_externalPort`
- `voice_externalDisallowJoin`, set to 1 so outside Mumble apps cannot join
- `voice_hideEndpoints`, set to 1 so players never see the voice server's address

### 4.3 Drop-in for rust-mumble

People on rust-mumble switch by changing the binary:

- **Same flags:** `--listen`, `--http-listen`, `--http-user`, `--http-password`, `--https`, `--http-log`, `--key`, `--cert`, `--restrict-to-version`, `--single-user-temporary-channels`
- **Same HTTP routes and bodies:**
  - `POST /mute` and `POST /deaf` take `{"user": "<name>", "mute": true}` and `{"user": "<name>", "deaf": true}`, and answer 200, or 404 when the user is not found
  - `GET /mute/:player_id` and `GET /deaf/:player_id` return the same shape
  - `GET /status` returns a map of session id to `name`, `session_id`, `channel`, `mute`, `good`, `late`, `lost`, `resync`, `last_good_duration` and `targets`
  - `GET /metrics` serves Prometheus metrics

### 4.4 Murmur

`migrate murmur.ini` carries over the port, bandwidth, user limit and certificate.

## 5. Keeping servers apart

**The problem:** several FiveM servers point at one Mumble server. pma-voice names channels and voice targets after grid numbers, radio channel numbers and player server ids. Those repeat across servers, so radio channel 1 on server A and radio channel 1 on server B become the same Mumble channel. Neither Murmur nor rust-mumble has any notion of separate servers.

**The design:**

- **Tenants:** each FiveM server is a tenant with its own id.
- **Keys include the tenant:** every piece of state (sessions, channels, voice targets, users) has the tenant in its key, and routing tables are per tenant. A packet cannot reach another tenant, because no lookup exists without one. Separation never relies on names being unique.
- **One port per tenant, one process:** FiveM only lets a resource set an address and a port, so unchanged pma-voice can only tell servers apart by port. `add` picks the next free port.
- **To check in Phase 0:** whether the FiveM client sends the TLS server name (SNI). If it does, every tenant could share one port by hostname.
- **Later, opt-in:** a cross-server radio bridge that links channel X on tenant A with channel X on tenant B, switched on at both ends.

## 6. Access control

- **FiveM clients only:** only CitizenFX clients are accepted by default, like rust-mumble's `--restrict-to-version CitizenFX`. This is one layer only, since the client name can be faked.
- **Limits:** a player cap per tenant, and connection and packet rate limits per IP.
- **Automatic bans:** short bans for IPs that keep sending bad packets.
- **HTTP API keys:** one key per tenant, plus basic auth for rust-mumble compatibility.
- **Later:** a companion resource with per-player tokens, for servers that want a stronger lock.

## 7. Performance

- **No allocation per packet** on the hot path (receive, decrypt, route, encrypt, send), and no lock held across `.await`.
- **Linux:** UDP receive is sharded with `SO_REUSEPORT`.
- **Windows:** Windows is the main platform but has no `SO_REUSEPORT` load balancing. Phase 0 measures several receive threads on one socket against registered I/O, and picks the faster one.
- **Benchmarks:** compare added latency (p50 and p99), CPU per 100 talking players and memory per player against FiveM's built-in voice, Murmur and rust-mumble, on Windows and Linux. The script and the results are published.

### 7.1 Capacity

The busiest FiveM servers today hold 2,048 players, the OneSync limit. One node has to go well past that, across all its servers together, with no hard cap on a single server in case FiveM raises the limit.

| Load | Requirement |
|---|---|
| 2,048 players on one node, one full FiveM server | Must work in Phase 1 |
| 10,000 players on one node | Must run comfortably: p99 added latency under 5 ms, no dropped packets, CPU under 60% |

The test load at 10,000 players:

- 1,500 talking at once
- 12 listeners per talker on average
- radio channels of up to 300 listeners
- players switching channels and voice targets at the rate pma-voice does when people drive across grid cells

The reference machine is 8 cores, 16 GB RAM and a 10 Gbps network, on Windows Server and on Linux.

**The network is the real limit, not the CPU.** At that load the node sends about 1,500 x 12 x 50 = 900,000 packets per second. At roughly 130 bytes each, that is about 940 Mbps going out, so a 1 Gbps link is full. Phase 0 measures FiveM's real Opus bitrate and frame size to confirm this figure. `doctor` warns when the link is too small for the player count. The node also never sends audio to a client that cannot hear it (deafened, out of range, or holding a stale voice target), so real traffic stays below the worst case.

How it gets there:

- **No per-packet work that grows with the server.** Every client keeps a recipient list. The list is rebuilt when its channel or voice targets change, never on each packet. Reads are lock-free (an atomic swap of the list), so routing one packet costs the same at 100 players or 10,000.
- **Batching.** On Linux, `recvmmsg` and `sendmmsg` move many packets per system call. On Windows, Phase 0 picks between registered I/O and several receive threads by measurement.
- **Fixed cost per client.** Under 16 KB of state for each connected client, not counting socket buffers. Buffers come from a pool, never from a per-packet allocation.
- **Encryption at line rate.** Mumble encrypts each packet separately for each recipient (OCB2-AES128). AES hardware instructions are required, and the encrypt step is benchmarked on its own.
- **Reconnect storms.** After a restart, 10,000 clients reconnect within seconds. TLS session tickets make a reconnect cheap, and new connections are admitted at a steady rate instead of all at once.
- **Tuned machines.** `doctor` checks the open file limit and the UDP socket buffer sizes, and prints the setting to change for Windows or Linux.
- **A load tool.** `bench/swarm` simulates thousands of FiveM-like clients with realistic talking, radio and grid movement. It can spread across several machines. CI runs a small swarm on every hot-path pull request. A full 10,000-player run happens before each release, and its results are published with the release.

## 8. CLI

### Commands

| Command | What it does |
|---|---|
| `clockup` | Run. Uses the config file if there is one, defaults otherwise |
| `clockup init` | First run: picks a port, makes a certificate, adds the first server and prints its convars |
| `clockup add <name>` | Add a FiveM server, pick a port and print the lines for its `server.cfg` |
| `clockup list` | List servers with port, players and state |
| `clockup remove <name>` | Remove a server |
| `clockup status` | One screen with servers, players, packet loss and problems. `--watch` keeps it live |
| `clockup doctor` | Find problems and say how to fix each one (below) |
| `clockup check` | Check the config file without starting |
| `clockup logs` | Show logs, filtered by server, level or error code |
| `clockup service install` | Run as a Windows service, or a systemd unit on Linux |
| `clockup firewall` | Show the Windows Firewall or ufw rule the ports need, and apply it after asking |
| `clockup migrate <file>` | Import rust-mumble flags or `murmur.ini` |
| `clockup version` | Version and build info |

### What `doctor` checks

- the ports are free and UDP really arrives (it sends a test packet to itself)
- Windows Firewall or ufw lets the ports through
- the certificate is valid and not about to expire
- when given a `server.cfg`: the voice convars point at this server, `voice_hideEndpoints` is on, `voice_externalDisallowJoin` is on, only one voice resource is started, and two FiveM servers do not share one port

### Output

- **Readable:** aligned tables, short status words, colour only on a terminal, no emoji
- **Scriptable:** plain text when piped, `NO_COLOR` respected, `--json` on every command
- **Problems first:** every problem shows its code, what happened and how to fix it
- **Every terminal:** works in Windows Terminal, PowerShell and cmd, turning on VT sequences where needed

Example of `clockup status`:

```
clockup 0.1.0   up 3d 4h   cpu 3%   mem 41 MB

SERVER   PORT    PLAYERS   TALKING   LOSS    STATE
city     64738   212/300   18        0.1%    ok
police   64739   48/64     3         0.0%    ok
test     64740   0/32      0         -       idle

1 problem
  NET-0003  4 clients on "city" cannot reach UDP and use TCP, voice lags
            fix: open UDP 64738 in Windows Firewall, run: clockup firewall
```

## 9. Errors

Every error has a permanent `AREA-NNNN` code, a severity, a message and a fix. The full list and the rules are in [errors.md](errors.md). One catalog file generates the Rust enum and the docs page, and CI checks they match.

## 10. Config

- **No config file needed.** Every key has a default.
- **One short YAML file when wanted.** Servers live in it, so `add` and `remove` edit it.
- **Reloads on save** for limits, bans and the server list. Keys that need a restart are named in `check`.

## 11. Observability

- Prometheus `/metrics`, labelled by server
- structured logs, as text or JSON
- an optional read-only status page

## 12. Phases

| Phase | What |
|---|---|
| 0 | Research: record the FiveM client message set, measure FiveM's Opus bitrate and frame size, test SNI, measure Windows UDP options, build `bench/swarm`, baseline benchmarks of built-in voice, Murmur and rust-mumble |
| 1 | MVP: one server, full Mumble support for the FiveM client, works with pma-voice and mumble-voip unchanged, `init`, `status`, `doctor`, error catalog, Windows and Linux binaries. Passes 2,048 players. |
| 2 | Many servers: one port per server, `add`, `list`, `remove`, per-server limits and metrics. Passes 10,000 players across servers. |
| 3 | Switching: rust-mumble flags and HTTP API, `migrate` |
| 4 | Running it: `service install`, `firewall`, reload on save, `status --watch`, status page |
| 5 | Extras: SNI on one port, cross-server radio, companion resource with tokens, restarting without dropping players |

## 13. Risks

- The FiveM client may rely on Mumble behaviour that is not written down. Phase 0 records it from a real client.
- Windows UDP throughput needs its own design, since the Linux approach does not carry over.
- FiveM updates can change the client.

## 14. Decisions

1. Rust, as one binary split into crates inside.
2. Our own server, not a fork of rust-mumble or Murmur. rust-mumble is the reference for client behaviour and the benchmark baseline.
3. No Lua resource that replaces pma-voice or mumble-voip.
4. Windows is the main platform, and Linux is fully supported.
5. Always the latest versions: newest stable Rust (1.100.1 when this was written), edition 2024, and the newest release of every dependency and action.

6. License: Apache-2.0.
7. Name: clockup, for both the project and the binary.

## 15. Open questions

1. Whether the FiveM client sends SNI
2. Which Windows UDP approach is fastest
