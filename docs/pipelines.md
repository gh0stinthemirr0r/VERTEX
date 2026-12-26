# Pipelines and guardrails

`vertex` is one program without a window. It reads exported configurations, tech-support files or a device,
and needs nothing else.

| Command | What it answers |
|---|---|
| `vertex audit CONFIG` | What goes against good practice? |
| `vertex diff BEFORE AFTER` | What was written differently, and what does it mean for traffic? |
| `vertex test CONFIG STATEMENTS` | Do these statements hold for all traffic? |
| `vertex trace CONFIG "SESSION"` | What happens to this session? |
| `vertex rules CONFIG [FILTER]` | Which rules fit, such as `is:shadowed` or `src:10.1.0.0/16 action:allow`? |
| `vertex exposure CONFIG` | What can be reached from outside? |
| `vertex cleanup CONFIG` | Which rules and objects can go without changing any traffic? |
| `vertex lab` | Starts the simulated Panorama with its firewalls |
| `vertex serve` | Opens the application in a browser on this computer |
| `vertex licences` | Prints the licences of everything in it |

`--help` after a command lists its options. These are the same everywhere:

- `CONFIG` is a file, or `https://` and the address of a firewall or Panorama. Its API key comes from the
  variable `VERTEX_API_KEY`, never from the command line, where others could read it. If no known authority
  issued the certificate of the device, pass its SHA-256 fingerprint with `--fingerprint`.
- `--target NAME` chooses a device group, a virtual system or a firewall, written as reports name it. Without it
  every place is looked at, and answers in JSON are a list of `place` and `result`. `trace` finds the firewall by
  itself.
- `--outside ZONES` says which zones lead outside, where the configuration does not tell.
- `--out FILE` writes a report. The ending decides how: `.html`, `.pdf`, `.docx`, `.xlsx`, `.md`, `.csv`,
  `.json`, or `.sarif` for code scanning. Excel, CSV and JSON hold every value in full, the others shorten long lists.
- `VERTEX_LOG=debug` tells more, on the error output.
- Answers about a device of the lab say so in every format, in JSON as `"simulated": true`.

It ends with **0** if all is well, **1** if it found what it was asked to look for, **2** if it could not do its
work, and **130** if it was stopped. So a step fails when a statement no longer holds, and it also fails when the
file was missing.

## In a pipeline

A repository with exported configurations can hold every change against what must stay true:

```yaml
- name: What does this change open?
  run: >
    vertex diff before.xml after.xml
    --guards guardrails.txt
    --fail-on opened
    --out change.html
```

`--fail-on` can be

- `opened`: something that was blocked is allowed now
- `traffic`: any session is treated differently, or something has changed that can do that but is not compared
  session by session, such as NAT or routes
- `any`: anything is written differently

A guardrail that breaks always counts. What was not compared session by session is named on the error output.
[What a comparison covers](how-it-decides.md#what-a-comparison-covers)

```yaml
- name: Good practice
  run: vertex audit panorama.xml --target Branches --fail-on high --out audit.sarif
```

The configuration of a Panorama is checked with everything its templates set on the firewalls. What only a firewall
knows is named as not known and does not count as a finding.

No configuration says how often a rule matched. With the address of a device, `--count` asks its firewalls and finds
rules that allow something nobody uses:

```console
$ vertex audit https://panorama.example.com --count
```

## Guardrails

A guardrail is a statement about traffic that has to stay true, whatever changes. VERTEX does not try it with
a few sessions. It works out for all of them whether any goes against it, and names the rule and the traffic
if one does.

```text
# What has to stay true, whatever changes.
[Headquarters, Branches]
Guests stay out: block zone guest -> 10.0.0.0/8 except GRP-DNS   # Policy 4.2
Guests may browse: allow zone guest -> zone outside any:443 ssl

[]
No clear text: block any -> any telnet ftp
```

There is one statement on each line:

```text
[Name:] block|allow  FROM -> TO  [applications]  [service NAMES]  [+same-zone] [+forged]  [# reason]
```

| Part | Meaning |
|---|---|
| `block` | None of this traffic may be allowed |
| `allow` | All of this traffic has to be allowed |
| `FROM` | `user NAMES`, `zone NAMES` and addresses, in this order. Each may be left out. `any` stands for everything. |
| `TO` | `zone NAMES` and addresses. Ports follow a colon: `10.1.2.3:443,8443`, `any:53/udp`, `[2001:db8::1]:443` |
| `except NAMES` | After the addresses of a side: these are not meant |
| applications | Names, with groups and filters |
| `service NAMES` | Services as they are called in the configuration, instead of ports |
| `+same-zone` | Counts everything that the default rule allows within a zone, see below |
| `+forged` | Counts sources that do not live in the zone they come from |
| `# reason` | Why it matters. It appears in reports. |

Several names are separated by commas without blanks. Names with blanks stand in double quotes. Addresses can
be networks, ranges and objects of the configuration.

`[Headquarters, Branches]` on a line of its own says where the statements below it are meant, including
everything beneath those device groups. `[]` means everywhere again.

### What the verdicts mean

| Verdict | |
|---|---|
| **Holds** | No session goes against it. A remark says if that depends on something: a rule that would allow it to a zone where none of these addresses is today, or a list that the firewall keeps. |
| **Broken** | Some traffic goes against it. The rules are listed with exactly that traffic. |
| **Unclear** | It cannot be said: an object does not exist, or it depends on something only the firewall knows, such as who is in a group. This counts as a failure as well. |
| **Not here** | It speaks of zones that do not exist in this place, or of traffic that does not come through it. If a statement applies nowhere at all, `vertex test` says so on the error output. |

Where a statement names addresses but no zone, VERTEX looks for them where routes and interfaces lead to
them. A rule that lets guests out to the internet does not break "guests never reach 10.0.0.0/8", because no
such address is out there. If somebody later points a route for 10.99.0.0/16 to the provider, it does.

Hosts in the same zone reach each other, unless a rule forbids it. That breaks a `block` statement

- if it names the same zone on both sides,
- if everything it speaks of lies in one zone here, such as two networks of the same office,
- or if it ends with `+same-zone`.

Otherwise the statement holds, with the remark that hosts within that zone reach each other. If both sides are
behind the same router or tunnel, as two networks of another site are, their traffic does not come through this
firewall, and the statement is "not here".

The program with the window has the same guardrails under **Change**, and can write them as such a text and
read them again.

## Questions it understands

A session is written as `SOURCE -> DESTINATION[:PORT] [application]`:

```console
$ vertex trace firewall.xml "10.1.1.5 -> 8.8.8.8:443 ssl"
$ vertex trace panorama.xml "10.10.20.15 -> 10.20.10.24:443 ssl" --user "lab\grp-sales" --path --expect allowed
```

`--user` names a user or a group, for rules that ask for one. `--path` follows the session from firewall to
firewall. `--expect allowed` or `--expect blocked` makes it a test.

Rules are found with fields. `-` before one turns it around.

```console
$ vertex rules panorama.xml "is:shadowed" --target Datacenter-1
$ vertex rules firewall.xml "dst:10.20.40.10 port:445 action:allow -profile:any"
```

| Fields | |
|---|---|
| `name` `description` `tag` | What it says about itself |
| `from` `to` `zone` | Zones |
| `src` `dst` `addr` | Addresses. `:` finds rules that could match, `=` those that say exactly this, `<=` those within it, `>=` those that cover it |
| `user` `app` `service` `port` `url` | Users, applications, services, URL categories |
| `action` `profile` `log` | What it does |
| `is` | `needed`, `shadowed`, `redundant`, `inactive` |
| `hits` `idle` | How often it matched, and for how many days it has not. Only a connected device knows |
| `disabled` `pos` `schedule` | Its state |
