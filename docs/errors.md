# Error codes

Every error has a permanent code. Look it up on this page to see what happened and how to fix it.

## Format

```
NET-0001 [fatal] port 64738 is already in use by another program
fix: stop that program, or pick another port with: clockup add city --port 64750
```

- A code is `AREA-NNNN`.
- The first line says what happened. The second line says how to fix it. Each is one sentence.
- No stack trace unless the server runs with `--debug`.

JSON logs, `--json` output and the HTTP API use the same fields:

```json
{"error": {"code": "API-0002", "severity": "error", "message": "this key has no access to server \"city\"", "fix": "use the key shown by clockup list --keys"}}
```

## Severity

| Level | Meaning |
|---|---|
| `fatal` | The process stops. Fix it before starting again. |
| `error` | That command or connection failed. Everything else keeps running. |
| `warn` | Still works, but something is risky or slower than it should be. |
| `info` | For your information. Nothing to do. |

## Areas

| Area | Covers |
|---|---|
| `CFG` | Config file and flags |
| `NET` | Sockets, ports and reachability |
| `TLS` | Certificates and keys |
| `AUTH` | Who may connect: client checks, bans, API keys |
| `TEN` | FiveM servers on this node: add, remove, limits |
| `PROTO` | Mumble protocol packets from clients |
| `VOICE` | Routing, channels, voice targets and capacity |
| `API` | Requests to the HTTP API |
| `FIVEM` | Problems `doctor` finds in a FiveM `server.cfg` |
| `HOST` | The machine: service install, firewall, permissions |
| `MIG` | Importing rust-mumble flags or `murmur.ini` |
| `SYS` | Internal errors that should never happen (bugs) |

Each area numbers its codes from 0001 to 0999.

## Rules

1. **Codes are permanent.** A published code never changes meaning and is never reused. A retired code stays on this page, marked retired.
2. **One source of truth.** Every code lives in `errors/catalog.toml`, which generates the Rust enum and this page. CI fails when they do not match.
3. **Every code has a fix.** No error only says that something failed.
4. **No secrets.** Messages never contain an API key or a password.
5. **Logs do not flood.** Errors caused by clients (`PROTO`, `AUTH`) fold into one line with a count per time window.
6. **Tested.** Every code has at least one test that triggers it.

## Catalog entry

```toml
[[error]]
code = "NET-0001"
severity = "fatal"
message = "port {port} is already in use by another program"
fix = "stop that program, or pick another port with: clockup add {name} --port {free}"
shown_in = ["run", "doctor"]
```

`shown_in` lists where the code can appear: `run` (the server log), `check`, `doctor`, `api` and `cli` (any other command).

## Codes (first draft)

### CFG: config

| Code | Level | Message | Fix |
|---|---|---|---|
| CFG-0001 | fatal | cannot read config file `{path}` | check that the file exists and can be read, or start without it to use defaults |
| CFG-0002 | fatal | invalid YAML at line {line} | check the indentation and the `:` on that line |
| CFG-0003 | error | unknown key `{key}` | this may be a typo, the closest key is `{suggest}` |
| CFG-0004 | error | `{key}` must be {type} | change it to that type, for example `{example}` |
| CFG-0005 | error | `{key}` must be between {min} and {max} | set a value in that range |
| CFG-0006 | warn | `{key}` changed, but it only applies after a restart | restart with: clockup service restart |

### NET: network

| Code | Level | Message | Fix |
|---|---|---|---|
| NET-0001 | fatal | port {port} is already in use by another program | stop that program, or pick another port with: clockup add {name} --port {free} |
| NET-0002 | fatal | cannot use address `{addr}` on this machine | use `0.0.0.0` or an IP this machine has |
| NET-0003 | warn | {count} clients on `{name}` cannot reach UDP and use TCP, voice lags | open UDP {port}, run: clockup firewall |
| NET-0004 | error | a UDP test packet to port {port} never arrived | a firewall or router drops UDP, run: clockup firewall |
| NET-0005 | warn | the UDP socket buffer is {size}, below the {recommended} needed for {players} players | raise it, the exact setting for this OS is: {setting} |
| NET-0006 | warn | {players} players need about {needed} Mbps out, the link is {link} Mbps | use a faster link or split servers across nodes |

### TLS: certificates

| Code | Level | Message | Fix |
|---|---|---|---|
| TLS-0001 | fatal | cannot create a certificate in `{dir}` | check write access to that folder |
| TLS-0002 | fatal | the key does not match the certificate | use the key made with this certificate, or delete both so new ones are made |
| TLS-0003 | warn | the certificate expires in {days} days | delete both files and restart to get a new one, or replace them with yours |

### AUTH: who may connect

| Code | Level | Message | Fix |
|---|---|---|---|
| AUTH-0001 | warn | refused {count} clients that are not FiveM in {window} | nothing to do, set `allow_external_clients: true` to let outside Mumble apps in |
| AUTH-0002 | warn | banned {ip} for {minutes} minutes after {count} bad packets | nothing to do, lift it early with: clockup ban remove {ip} |
| AUTH-0003 | error | wrong user or password for the HTTP API | use the `--http-user` and `--http-password` the server runs with |

### TEN: FiveM servers on this node

| Code | Level | Message | Fix |
|---|---|---|---|
| TEN-0001 | error | a server named `{name}` already exists | pick another name, see them with: clockup list |
| TEN-0002 | error | no server named `{name}` | see them with: clockup list |
| TEN-0003 | warn | `{name}` is full at {max} players | raise its limit with: clockup add {name} --max-players {more} |
| TEN-0004 | error | port {port} already belongs to `{other}` | pick another port, or leave `--port` out to get a free one |

### PROTO: Mumble protocol

| Code | Level | Message | Fix |
|---|---|---|---|
| PROTO-0001 | warn | dropped a client that sent a packet over {max} bytes | nothing to do, repeated cases from one IP get banned |
| PROTO-0002 | info | voice could not be decrypted and crypt was reset {count} times in {window} | nothing to do, if one player keeps causing it, check that player's connection |
| PROTO-0003 | error | client uses unsupported Mumble protocol version {version} | the player needs to update FiveM |

### VOICE: routing

| Code | Level | Message | Fix |
|---|---|---|---|
| VOICE-0001 | warn | a client set more than {max} voice targets, the rest were dropped | check the voice resource settings on `{name}` |
| VOICE-0002 | warn | the node fell behind and dropped {count} packets in {window} | check CPU on this machine, or move a server to another node |

### API: HTTP API

| Code | Level | Message | Fix |
|---|---|---|---|
| API-0001 | error | the request has no key | send the key in the `Authorization` header |
| API-0002 | error | this key has no access to server `{name}` | use the key shown by clockup list --keys |
| API-0003 | error | invalid request body at `{field}` | see the request format in docs/api.md |
| API-0004 | error | no player `{user}` on `{name}` | the player may have left, check with: clockup status |
| API-0005 | warn | more than {limit} requests per second | send fewer requests |

### FIVEM: server.cfg checks

| Code | Level | Message | Fix |
|---|---|---|---|
| FIVEM-0001 | error | `voice_externalAddress` points to `{addr}`, not this node | set it to `{expected}` |
| FIVEM-0002 | error | `voice_externalPort` is {port}, but `{name}` listens on {expected} | set `voice_externalPort` to {expected} |
| FIVEM-0003 | warn | `voice_hideEndpoints` is off, players can see the voice server's address | add: setr voice_hideEndpoints 1 |
| FIVEM-0004 | warn | `voice_externalDisallowJoin` is off, outside Mumble apps can join | add: setr voice_externalDisallowJoin 1 |
| FIVEM-0005 | error | `{a}` and `{b}` both use port {port}, their players will hear each other | give each its own server with: clockup add {b} |
| FIVEM-0006 | error | more than one voice resource is started: {names} | keep one and remove the other `ensure` lines |

### HOST: the machine

| Code | Level | Message | Fix |
|---|---|---|---|
| HOST-0001 | error | installing the service needs administrator rights | run the terminal as administrator, or with sudo on Linux |
| HOST-0002 | warn | the firewall blocks port {port}/{proto} | run: clockup firewall |
| HOST-0003 | error | cannot write `{path}` | check the folder's permissions |
| HOST-0004 | warn | the open file limit is {limit}, below the {needed} needed for {players} players | raise it, the exact setting for this OS is: {setting} |

### MIG: imports

| Code | Level | Message | Fix |
|---|---|---|---|
| MIG-0001 | fatal | cannot read `{path}` | pass the right path |
| MIG-0002 | warn | `{setting}` has no equivalent here | see the options in docs/migrate.md |

### SYS: internal

| Code | Level | Message | Fix |
|---|---|---|---|
| SYS-0001 | error | internal error, reference {id} | open an issue with the reference and the output of clockup status |
