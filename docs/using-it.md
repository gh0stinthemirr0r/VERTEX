# Using it

- [The first minutes](#the-first-minutes)
- [Devices](#devices)
- [Rights on the firewall](#rights-on-the-firewall)
- [Files](#files)
- [Finding things](#finding-things)
- [Ways through the program](#ways-through-the-program)
- [Changes that are waiting](#changes-that-are-waiting)
- [Keys](#keys)

## The first minutes

Without a firewall at hand, choose **Practise in the lab**. VERTEX then simulates a Panorama with nine firewalls in
five sites, with traffic, routing neighbours, tunnels, planted mistakes and faults you can switch on under
**Connections › Lab**. The devices speak the real API over TLS and have consoles over SSH. Everything that
comes from them is marked LAB, also in reports, in the names of files and in the activity log. Their configurations,
measurements, alerts and files are deleted when you stop the lab or VERTEX ends. What you kept in a case stays there,
with the mark.

The list at the top left chooses what you look at: a device or file, and below it the device group, virtual system
or firewall. All pages follow it.

## Devices

**Connections › Connect a device** takes the address of a firewall or a Panorama. With a Panorama you get every
firewall it manages as well; VERTEX asks them through Panorama, so it needs no way to each of them. Consoles go
to the firewalls directly.

- **Certificate.** If this computer does not trust the certificate, VERTEX shows its fingerprint before it
  sends anything secret. Once you accept it, only this certificate counts, and you are asked again if it changes.
  Or give the certificate of your own authority.
- **Sign in** with user and password, or with an API key. With a password, VERTEX makes an API key and keeps only
  that, unless you let it keep the password for the console.
- **Access** starts as *Read only*. VERTEX then refuses every request that could change something, whatever you
  click. Change it later in the settings of the connection. At a console the rights of its user count, because
  VERTEX does not judge what you type there.

Credentials are kept in the vault, encrypted, under the protection of your account on this computer or of a
password you choose. See [Security](security.md).

## Rights on the firewall

VERTEX uses the XML API and, for consoles and files, SSH. An administrator of its own is best, so that the
firewall's log shows what came from VERTEX.

| To do this | In the administrator role, under *XML API* | Under *Command Line* |
|---|---|---|
| Read configuration, health, routes, sessions and counters | Configuration, Operational Requests | |
| Read logs, replay traffic, find real sessions | Log | |
| Fetch captures and tech-support files | Export | |
| Put changes into the candidate configuration | Configuration | |
| Commit, and push from Panorama | Commit | |
| Consoles, guided captures, files over SFTP | | what the user is meant to do there |

The built-in role *superuser (read-only)* is enough for everything except changes. If a right is missing, VERTEX
says which request was refused, and goes on with the rest.

The management interface has to accept HTTPS from your computer, and SSH for consoles. For the drop box it is
the other way round: the firewall connects to your computer.

## Files

Drop a file on the window, or choose **Connections › Open a file**:

- a configuration, exported under *Device › Setup › Operations* or with `scp export configuration`
- a tech-support file, which also answers what the commands in it have said
- a packet capture (`.pcap`, `.pcapng`)

A configuration from a file can do everything a device can, except what needs the running device. VERTEX keeps
it until you remove it.

## Finding things

`Ctrl K` finds pages, rules, objects, devices, commands, procedures and cases. It also understands a session, such
as `10.1.1.5 -> 8.8.8.8:443 ssl`, or an address.

The field above the rules takes words and fields. `-` before one turns it around.

| | |
|---|---|
| `src:10.1.1.5 dst:10.20.0.0/16` | rules that could match this |
| `src=10.1.0.0/16` | rules that say exactly this |
| `dst<=10.0.0.0/8` | rules that stay within it |
| `app:ssl action:allow -profile:any` | allowed without inspection |
| `is:shadowed` `is:redundant` | rules without effect |
| `hits:0` `idle>=90` | rules that never matched, or not for 90 days, once the counters were read |

A click on almost any name opens it at the right: rules of every kind, objects, addresses, users, devices, alerts,
and the rule that a log entry names. From there you go on to where it is used, and back with `Alt ←`. An address or a
whole network shows which firewalls have it and behind which zone, what contains it, and which rules speak of it.

## Ways through the program

**"It does not work."** Open **Trace** and enter who wants to reach what. You see the session stage by stage:
interface, forwarding, routing, NAT, the rule that decides, and rules that came close. *The whole way* follows it
from firewall to firewall. Switch on *Use the routing table it has now* for the routes of this moment. *Compare
with the firewall* puts the same questions to the firewall, and *Find real sessions* looks for sessions and log
entries like it. If the policy refuses the session, *Request access* goes on to the rule that would let it through.

**"Somebody needs access."** Under **Change › Request access** say who, where to and with what. VERTEX finds what
happens today, and works out the smallest rule and where it belongs, or which rule could be widened instead. It shows
what the change would open and whether a guardrail speaks against it. *Try it with real sessions* replays the traffic
log of a firewall against it. For a rule that blocks something, that tells who still uses it, and how far back the log
goes. Services and tags that do not exist yet are made along with the rule. Put it on the device, or copy the commands.

**"What does this change mean?"** **Change › Compare** takes any two configurations: two states of a device, a
file, the candidate. It says which sessions are treated differently, by which rules, and what else has changed.
A rule that was only moved or split is no change. Here, too, you can replay the traffic log of a firewall, for example
to see what one site would lose with the rules of another.

**"What may never happen?"** **Change › Guardrails** keeps statements about traffic, such as "visitors never
reach the data centre". They are proven for all traffic, again after every commit, and held against every
change you prepare. One that is broken already still speaks up when a change would add to that. The same
statements work [in a pipeline](pipelines.md#guardrails).

**"What can go?"** **Change › Clean up** finds rules and objects that do nothing, and proves that no session is
treated differently without them. You get the commands to remove them, and those that bring them back.

**"Is this rule wider than it has to be?"** *Narrow it down* in the details of a rule reads the traffic logs of every
firewall that has it. For each field that says `any`, it suggests what was really used, checked against the same
sessions. Tick what should become narrower and take the commands. Public addresses start unticked, because a service
on the internet can move to others at any time.

**"Is this good practice?"** **Audit** has 49 checks, each with the reason, what was found, and what to do. A
finding you accept stays accepted, with your reason, until something about it changes. In a device group, the
firewalls in it are checked along with the policy, as far as [their templates tell](how-it-decides.md#panorama).
Open the firewall itself for the rest.

**"What can be reached from outside?"** **Policy › Exposure** lists it, with the addresses as the outside sees them
and what the firewall itself offers there.

**"Something is slow."** **Observe** measures the devices you watch, and after a week it knows what is usual for each
hour of it. An alert says what is probably wrong and offers the procedure to find out. If a device stops answering, that
is an alert, too, and its last values stay with their time. **Diagnose** has 32 procedures: each step runs a command,
explains the answer, and goes on accordingly.

**"I need the packets."** **Diagnose › Captures** sets up a capture on the firewall with you, warns about what it
costs, fetches the files, and takes everything back at the end. It also reads any capture and says what is wrong
with each conversation.

**"Before and after maintenance."** **Change › Before and after** keeps the state of devices: sessions, routes,
neighbours, tunnels, interfaces. Take it again afterwards, and see what is missing.

**"I need a file from the firewall."** **Terminal › Drop box** receives files that a firewall sends with
`scp export`, and shows the command to type. **Terminal › Files** goes through SFTP.

**"I have to write this down."** What you look at is collected in the **trail** at the bottom of the window.
*Keep as case* turns it into a **case**, where you add notes and files. A case becomes a report in HTML, PDF, Word,
Excel or Markdown.

**"I need this in another program."** Pages with results have an **Export** of their own.

- PDF, Word, web pages and Markdown are for reading. Long lists in them end with how many more there are. A screen
  reader finds the headings, lists and tables of PDF and Word files, and PDF files follow PDF/UA-1, the standard for
  accessible documents. A PDF file has only Latin letters, and says so if a text needs others.
- Excel, CSV and JSON are for going on with it. Every value in them is complete and exact: all members of a group, a
  size in bytes, a time to the second. Several places are one list with a column for the place. Excel has a sheet for
  each table, CSV has only the tables.
- If a file lacks something, for example because a firewall lists only 1,024 sessions at a time, it says so.

## Changes that are waiting

A change goes into the candidate configuration first. Until it is committed, a line at the top of the window says
that it is waiting, whatever page you are on, and offers to commit it or to take it back.

- Before it changes anything, VERTEX shows the commands and asks. Committing asks again, and shows what else is
  waiting on the device, including what others have changed.
- If a step fails, everything is put back. From PAN-OS 10.2 on, all steps go in as one transaction.
- **Pushing** from Panorama counts as done when every firewall has the policy. If one was not connected or refused it,
  VERTEX names it.
- **Taking a change back** loads the running configuration again. That also removes what others have changed and
  not committed. VERTEX lists it before you agree.
- If the connection is lost in the middle, the line says that the change may not be there completely. It can
  then only be taken back, not committed.

## Keys

| | |
|---|---|
| `Ctrl K` | Find anything |
| `F6` `Shift F6` | To the next part of the window and back, also out of a console, where `Tab` belongs to the device |
| `Alt ←` `Alt →` | Back and forward |
| `Ctrl +` `Ctrl −` `Ctrl 0` | Larger, smaller, as it was |
| `Ctrl Shift F` | Find in a console |
| `↑` `↓` `Enter` | Go through a table and open a row. From the first row `↑` leads to the headings, where `Enter` sorts. |
| `Shift ←` `Shift →` | On a heading: make its column narrower or wider |
| `Esc` | Close what is open at the right |
