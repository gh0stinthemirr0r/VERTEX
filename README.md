<p align="center"><img src="docs/pictures/icon.png" alt="" width="96" height="96"></p>
<h1 align="center">VERTEX</h1>
<p align="center">
  <b>Ask your firewall policy anything, and get an answer that is proven.</b><br>
  A desktop program and a command line for Palo Alto Networks firewalls and Panorama.
</p>
<p align="center">
  <a href="https://github.com/gh0stinthemirr0r/VERTEX/actions/workflows/ci.yml"><img src="https://github.com/gh0stinthemirr0r/VERTEX/actions/workflows/ci.yml/badge.svg" alt="Checks"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/licence-MIT-2a78d6" alt="Licence: MIT"></a>
</p>

<picture>
  <source media="(prefers-color-scheme: light)" srcset="docs/pictures/policy-light.png">
  <img src="docs/pictures/policy.png" alt="The rules of a device group. One of them is open and says: It never matches. Everything it could match is taken by the rule Warehouse-Users above it.">
</picture>

VERTEX reads the configuration of your firewalls, live or from a file, and answers questions about it exactly:
what a session meets on its way, which rules do nothing, what a change opens, who can reach the domain
controllers. It treats a policy as sets of sessions and calculates with those sets. Nothing is sampled, and where
only the firewall can know an answer, VERTEX says so. [How it decides](docs/how-it-decides.md)

It also watches devices, works through faults step by step, opens consoles, and keeps what you found as
evidence.

- **It stays on your computer.** No account, no cloud, no telemetry. It talks to the devices you add, and to
  nothing else unless you use a tool that does.
- **It only reads, until you say otherwise.** Every connection starts without the right to change anything.
- **You can try it without a firewall.** A simulated Panorama with nine firewalls is built in. It speaks the
  real API over TLS and has consoles over SSH. Everything from it is marked LAB and goes when VERTEX ends.

## A look around

All pictures show the lab, so you can walk through each of them yourself.

### What a session meets on its way

From firewall to firewall, through forwarding, routing, NAT, policy and decryption. This session leaves
headquarters and ends in the data centre. VERTEX names the rule that stops it, those that almost applied, and
what would change the answer: here, a user of the right group. On request it puts the same question to the
firewall's own test commands and compares.

![A session on its way through two firewalls, blocked at the second one](docs/pictures/trace.png)

### From a request to the smallest rule

Say who needs what. VERTEX finds out whether it works already, whether an existing rule could take it in, or
which rule is the smallest that does it, and shows exactly what that opens. This one would break a guardrail,
which you learn before the firewall does. The commands are ready, and so are those that take everything back.

![A request for access with the new rule, its effect, a broken guardrail and the commands](docs/pictures/request.png)

### What a change really means

Two configurations, compared by what they do to traffic and not only by what is written. Of 23 differences in
the text, a single one matters here: a whole network now reaches a server by SSH. In the other four places,
every session is proven to be treated as before.

![Two configurations compared: one opening, one guardrail broken, four places proven to be the same](docs/pictures/compare.png)

### Cleaning up without fear

Rules that are shadowed, redundant or expired, and objects nobody refers to, across a whole Panorama. They are
taken out one at a time, and at the end the policy before and after is compared as a whole. You get the commands,
the way back, and the proof that no session is treated differently.

![Six rules and sixteen objects that can go, with the proof that no session is treated differently](docs/pictures/cleanup.png)

### Good practice, with reasons

49 checks. Each says what was found, why it matters and what to do about it, and most name the requirement of CIS,
NIST 800-53 or PCI DSS 4 they belong to.

![The audit of a device group: 66 of 100, and a rule through which anyone outside reaches remote desktop](docs/pictures/audit.png)

### From an alert to its cause

VERTEX watches the devices you choose, learns what is usual for each hour of the week, and says what is probably
wrong instead of only that a number is high.

![A flood of connections, as measurements and as an alert that explains it](docs/pictures/observe.png)

**Find the cause** goes on from there. A procedure asks the firewall, weighs what speaks for and against each
cause, and names the most likely one.

![A procedure that has found the cause: an attack from the internet](docs/pictures/diagnose.png)

### And the rest of the day

<table>
  <tr>
    <td><img src="docs/pictures/overview.png" alt="Everything that needs attention, in one list"></td>
    <td><img src="docs/pictures/fleet.png" alt="The health of ten devices"></td>
  </tr>
  <tr>
    <td align="center">What needs attention</td>
    <td align="center">The health of all devices</td>
  </tr>
  <tr>
    <td><img src="docs/pictures/network.png" alt="A map of firewalls, networks, tunnels and BGP neighbours"></td>
    <td><img src="docs/pictures/terminal.png" alt="Two consoles side by side that are typed into together"></td>
  </tr>
  <tr>
    <td align="center">The network as a map</td>
    <td align="center">Consoles, typed into together</td>
  </tr>
</table>

## Everything in it

| | |
|---|---|
| **Policy** | All rules of a device group or firewall in the order they apply, with those from Panorama. Which are never reached, make no difference or do nothing. What may pass between zones, what can be reached from outside, and who reaches what. |
| **Trace** | A session through one firewall or the whole way, with the routes as configured or as they are right now. |
| **Audit** | 49 checks, findings you can accept with a reason, and how the result develops. |
| **Change** | Compare, request access, clean up. Each change shows its effect before it is applied, and can be taken back. The traffic log can be replayed against a request and against a comparison. |
| **Guardrails** | Statements such as "visitors never reach 10.0.0.0/8", proven for all traffic there can be, held against every change and in pipelines. |
| **Fleet** | The health of all devices: licences, content, load, disks, high availability, neighbours and tunnels. |
| **Network** | Routes, BGP, OSPF with its database, tunnels, users, a map, and the address plan. |
| **Observe** | Live measurements, alerts, logs, sessions, and a syslog receiver. |
| **Diagnose** | 32 guided procedures, 214 explained commands on many devices at once, tech-support files, packet captures, and the counters that matter. |
| **Terminal** | Consoles over SSH and serial lines, files over SFTP, and a drop box that firewalls can send files to. |
| **Toolkit** | Subnets, DNS, reachability, certificates, SNMP, encodings, and the API by hand. |
| **Cases** | What you found, with evidence, as a report in HTML, PDF, Word, Excel and Markdown. |

`Ctrl K` finds rules, objects, devices, commands and procedures, and understands questions such as
`10.1.1.5 -> 8.8.8.8:443 ssl`. Ten thousand rules are audited, or cleaned up with proof, in one to two seconds.

## Start

There is no installer to download yet, so [build it](#build) first. The release 1.0.0 is the program before this one,
and has little in common with it. Then:

1. Choose **Practise in the lab** on the first screen to look around without a firewall.
2. Choose **Connect a firewall or Panorama** to work with your own. An administrator who may only read is enough
   for everything except changes. [Which rights are needed](docs/using-it.md#rights-on-the-firewall)
3. Or drop a file on the window: an exported configuration, a tech-support file or a packet capture.

### On the command line

The same engines are in one program without a window, for scripts and pipelines:

```console
$ vertex diff before.xml after.xml --guards guardrails.txt --fail-on opened
$ vertex trace firewall.xml "10.1.1.5 -> 8.8.8.8:443 ssl" --expect allowed
$ vertex audit panorama.xml --target Branches --format sarif --out audit.sarif
$ vertex cleanup panorama.xml --commands
$ vertex serve
```

The last one opens the whole application in a browser on the same computer.
[More about the command line and guardrails](docs/pipelines.md)

## How far it has come

Version 2 is complete, and it is new. So that you know what to expect:

- **It has not worked with a real firewall yet.** It was developed and tested against its own lab, which speaks the
  documented API. Some points can only be settled on real devices. They are
  [listed](docs/how-it-decides.md#what-was-never-tried-on-a-real-device), and are the first to look at if something
  is not as it should be. Begin with an administrator who may only read.
- **Windows is where it was developed and tried.** Its tests also run on macOS and Linux, but nobody has worked with
  it there yet. One thing it cannot do there is show the routers on the way to a host.
- **The installers you build are not signed**, so Windows asks before it starts one.

If something is wrong, an [issue](https://github.com/gh0stinthemirr0r/VERTEX/issues) with the smallest
configuration that shows it helps most. Please leave out real names and addresses.

## Build

Needed are [Rust](https://rustup.rs) 1.98 or newer, [Node.js](https://nodejs.org) 24 and what
[Tauri needs](https://v2.tauri.app/start/prerequisites/) on your system.

```console
$ git clone https://github.com/gh0stinthemirr0r/VERTEX
$ cd VERTEX/ui
$ npm ci
$ npm run package
```

This puts the installers, the command line program, the licences of everything inside, a list of components
for scanners and the checksums into `target/package`. It takes a while.
[Development](docs/development.md) tells how to run it without packing it, how it is put together, and how to add
to it.

## Read on

- [Using it](docs/using-it.md): devices, rights, and the ways through the program
- [Pipelines and guardrails](docs/pipelines.md): the command line, and the language of statements
- [How it decides](docs/how-it-decides.md): what is exact, what is assumed, and what only the firewall knows
- [Security](docs/security.md): what is kept where, what is sent, and how changes are made
- [What has changed](CHANGELOG.md)

## Licence

[MIT](LICENSE). The licences of all components are in the program, under Settings or with `vertex licences`.

VERTEX is not a product of Palo Alto Networks and is not supported by them. PAN-OS and Panorama are their
trademarks.
