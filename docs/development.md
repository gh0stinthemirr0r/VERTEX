# Development

- [Getting it to run](#getting-it-to-run)
- [How it is put together](#how-it-is-put-together)
- [The contract](#the-contract)
- [The lab](#the-lab)
- [Tests and checks](#tests-and-checks)
- [Adding something](#adding-something)
- [Packages and releases](#packages-and-releases)

## Getting it to run

Needed are [Rust](https://rustup.rs), [Node.js](https://nodejs.org) 24, and for the desktop program what
[Tauri needs](https://v2.tauri.app/start/prerequisites/).

Work on the interface is quickest in a browser. One terminal runs the core with its lab, the other the interface:

```console
$ cargo build -p vertex-cli
$ node ui/scripts/core.mjs
```

```console
$ cd ui
$ npm ci
$ npm run dev
```

The first prints the address to open, with a token that only works for this throwaway instance. Changes to the
interface appear at once. After a change to Rust, build again and restart the first.

For the program with its window:

```console
$ cd ui
$ npm run desktop
```

`--folder PATH` starts it with data of its own, next to one you work with.

## How it is put together

```text
        window (desktop)      browser (vertex serve)      command line (vertex)
                \                      |                      /
                 +--------------- core: requests ------------+
                 |                     |                     |
              engine               panos, term             store, vault
         estate, xml, net       devices, consoles        what is kept
```

| Crate | What it does |
|---|---|
| `net` | Sets of addresses and ports, exact |
| `xml` | Configurations and answers as compact documents |
| `estate` | The model everything is asked of: device groups, templates, objects, rules, networks |
| `engine` | Policy analysis: compile, compare, trace, clean up, audit, exposure |
| `panos` | The XML API of firewalls and Panorama |
| `lab` | A simulated Panorama with nine firewalls |
| `signal` | Measurements: compact history, what is normal, what is about to run out |
| `diag` | Commands, procedures, counters, known faults, tech-support files |
| `tools` | DNS, certificates, SNMP, captures, syslog, subnets |
| `term` | Consoles, SFTP and the drop box |
| `report` | One document as HTML, PDF, Word, Excel, Markdown, CSV or JSON |
| `store` | The database |
| `vault` | Credentials, encrypted |
| `core` | The application without a face: every request, watching devices, changes |
| `cli` | `vertex`: the command line, and the application in a browser |
| `desktop` | The program with its window |

`ui/` holds the interface, in Svelte 5 and TypeScript: `views/` has one folder for each workspace, `parts/` what several
share, `ui/` the plain components, `shell/` the frame around them, and `lib/` everything without a face.

Some rules hold everywhere:

- **Nothing is invented.** If something is not known, the answer says so. There is no sample data outside the lab.
- **An engine never guesses.** What only a firewall knows stays an open condition until the end.
- **No `unwrap`, no `panic`, no `unsafe`** outside tests. The compiler settings refuse them.
- **Whatever changes a device goes through `App::turn` and `Call::to_the_end`**, so that it is one at a time, noted
  before it begins, and never cut in two.
- **Text from a device is not trusted.** It is shown as text, never as markup.

## The contract

Every request is declared once, in [`crates/core/src/contract.rs`](../crates/core/src/contract.rs):

```rust
/// Follows a session through one firewall.
"trace.packet" => trace::packet, TraceRequest => Traced;
```

This finds the function, and writes the TypeScript in `ui/src/lib/contract.ts` that the interface is checked
against. After a change to a request or to a type in it:

```console
$ cargo run -p vertex-core --example contract
```

A test fails if you forget. In the interface, `query()` asks and keeps the answer current, `action()` runs
something on a click.

## The lab

`vertex lab` starts it on its own and prints where its devices are. `vertex lab --trouble tunnelDown` starts it with a
fault. It is the only test bench there is, so it has to be strict: it speaks TLS and SSH, answers in the form of
the documentation, keeps a candidate configuration with locks and jobs, and refuses what a firewall
would refuse, such as a rule with a name in it that nothing stands behind.

Its devices say in `show system info` that they are simulated. That is how VERTEX marks what comes from a lab which
runs elsewhere. In tests, a `Lab` without `declare` counts as real devices.

Tests can make it misbehave. `Lab::meddle` decides for each request whether it is `Slow`, `Lost`, `Unanswered` or
`Altered`; that is how interrupted changes are tested.

Its sites, addresses and names are made up. Never put anything real into it.

## Tests and checks

```console
$ cargo test
$ cargo clippy --all-targets
$ cd ui
$ npm run check
$ npm run lint
$ npm test
```

The workflow [Checks](../.github/workflows/ci.yml) runs these on Linux, Windows and macOS, and also `cargo deny check`
for licences and known weaknesses.

- `crates/engine/tests/brute_force.rs` compares the engines with plain trying: random policies, and every
  session of a small world.
- `crates/core/tests/verdicts.rs` holds configurations that once led to a wrong answer. If you find another, add it
  here first.
- `crates/core/tests/changes.rs` interrupts changes at every step.
- `cargo run --profile fast -p vertex-engine --example scale -- 10000` measures the engines with 10,000 rules.

[`scripts/private_data.py`](../scripts/private_data.py) looks for real addresses, serial numbers, secrets and
names in the repository. Names to look for go into `private/names.txt`, which git ignores, or for the workflow into the
secret `PRIVATE_NAMES`. Examples use `example.com`, `192.0.2.0/24`, `198.51.100.0/24` and `203.0.113.0/24`.

## Adding something

- **A check of the audit:** a function in `crates/engine/src/audit/`, with the reason and what to do about it.
- **A command:** a line in `crates/diag/data/commands.txt`. Only commands that a firewall really has.
- **A procedure:** an entry in `crates/diag/data/runbooks.json`, as steps that run a command and read its answer.
- **A known fault:** an entry in `crates/diag/data/signatures.json`, with the text that gives it away.
- **A statistic:** the reader in `crates/panos/src/read.rs`, the measurement in `crates/core/src/watch.rs`, and its name
  in `ui/src/lib/metrics.ts`.
- **A request:** a line in the contract, and a function under `crates/core/src/rpc/`.

A new PAN-OS version may add criteria to rules. VERTEX shows what it does not know as a condition with the name it
has in the configuration, so nothing gets lost until somebody teaches it.

## Packages and releases

```console
$ cd ui
$ npm run package
```

builds the interface, the command line program and the installers of the system you are on, and puts them with their
licences, a list of components in CycloneDX and checksums into `target/package`.

For a release, set the version in `Cargo.toml` and `ui/package.json`, describe it in
[`CHANGELOG.md`](../CHANGELOG.md), and push a tag such as `v2.0.0`. The workflow
[Release](../.github/workflows/release.yml) builds for Linux, Windows and macOS and drafts a release, which somebody
looks at and publishes by hand.
