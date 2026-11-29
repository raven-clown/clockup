# Security policy

## Supported versions

Fixes go into the latest release. Please check that a problem still happens on the newest version before reporting it.

## Reporting a vulnerability

Do not open a public issue. Report it privately through GitHub: open the Security tab, choose "Report a vulnerability", and include:

- what an attacker can do, and what they need first
- steps or a small proof of concept
- the `clockup version` output and your OS

Never include a real API key or password. Remove them from any logs you attach.

You should get a first answer within 7 days. Once a fix is ready we publish an advisory and a release, and credit you unless you ask us not to.

## What counts

The server accepts packets from anyone on the internet and serves several FiveM servers at once, so these matter most:

- audio, channel or player data reaching a different FiveM server than the one it belongs to
- a crafted packet that crashes the server, hangs it, or makes it use far more memory or CPU than the packet costs to send
- the HTTP API accepting a request without the right key, or one key reaching another server's players
- an API key or password leaking into logs, errors or `--json` output
- a non-FiveM client getting in when only FiveM clients are allowed, beyond faking the client name, which is a known limit
