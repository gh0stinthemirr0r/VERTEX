# What has changed

## 2.0.0

*Not released yet.*

VERTEX is written anew from the ground up and replaces version 1 entirely. It is one program with one way around in
it, and all of it works on the same model of your network: what you see in one place is true in every other.

- [What it brings](#what-it-brings)
- [If you used version 1](#if-you-used-version-1)

### What it brings

**Answers that are exact.** A policy is treated as sets of sessions, and VERTEX calculates with those sets. Which
rule a session meets, which rules do nothing, what differs between two configurations, what can be reached from
outside: all of this holds for all traffic there can be, not for a sample. Where only the firewall can know
an answer, VERTEX says so. [How it decides](docs/how-it-decides.md)

**The same questions to everything.** A live firewall, a Panorama, an exported configuration, a tech-support file and
a state from last month are read into the same model. Every page works with each of them.

**Changes with a way back.** A request becomes the smallest rule that fulfils it. You see what it would open and
which guardrail speaks against it, and the traffic log is replayed against it before anything reaches the
device. From PAN-OS 10.2 on, a change goes in as one transaction. Until it is committed or taken back, a line at the
top of the window says that it is waiting.

**Guardrails.** Statements such as "visitors never reach 10.0.0.0/8" are proven for all traffic, checked again after
every commit, and held against every change you prepare.

**Silence is not good news.** A device that does not answer is named, with the time of its last answer, and nothing it
did not say counts as fine. A push from Panorama counts as done when every firewall has it, whatever Panorama says of
the push as a whole.

**It only reads, until you say otherwise.** Every connection starts without the right to change anything. A
certificate that this computer does not trust is shown before anything secret is sent, and only that one counts from
then on.

**A lab in the program.** A simulated Panorama with nine firewalls speaks the real API over TLS and has consoles over
SSH. It has planted mistakes, and faults you can switch on. Everything from it is marked LAB, in the window as in
reports and in the activity log, and is deleted when VERTEX ends. Nothing else in VERTEX is ever made up: if a
device does not answer, VERTEX says that.

**A command line program.** `vertex` audits, compares, traces, checks guardrails and cleans up without a window, for
scripts and pipelines. `vertex serve` opens the whole application in a browser on the same computer.
[Pipelines and guardrails](docs/pipelines.md)

**And also**

- Ten thousand rules are no obstacle. They are audited, or cleaned up with proof, in one to two seconds, and a
  request for access is worked out in about half a second.
- After a week, measurements know what is usual for each hour of it. An alert says what is probably wrong, and which
  procedure finds out more. Observe also says when a limit is reached if it goes on like this.
- Rules nobody uses are found by what every firewall that has them counted. What is in use at another site, or was
  written last week, is not among them.
- 32 guided procedures explain what a device answers and go on accordingly.
- The command reference is written by hand: 214 commands, each explained.
- Everything leads on. A rule, an object, an address, a device, an alert and an entry of a log open at the side with
  all they say, and each name in them opens as well.
- A rule that says `any` can be narrowed to what really used it, as the logs of every firewall that has it show.
- What you find is kept as a case with its evidence, and becomes a report in HTML, PDF, Word, Excel or Markdown.
- Files for Excel, CSV and JSON hold every value in full, and any file that lacks something says so.
- Everything can be done with the keyboard, in tables and consoles, too, and every control has a name for screen
  readers. They also find their way through PDF and Word reports.
- An activity log records what was changed, and shows if somebody edited it.
- Everything can be backed up into one file, and restored from it.

### If you used version 1

- **Nothing is taken over.** Add your devices again. What version 1 has stored stays where it is, and version 2
  neither reads nor changes it.
- **Remove version 1 before you install version 2.** Both programs have the same name and the same place.
- **It has another purpose.** Version 2 is for firewalls and Panorama of Palo Alto Networks. Tools that have nothing to
  do with them are gone: comparing and copying folders, FTP, measuring throughput, NetFlow and sFlow, the
  address database with racks and VLANs, saved groups for Wake-on-LAN, requests to any web API, the seven-layer
  check, RSAT, USB repair and the file explorer.
- **Some things about firewalls are gone as well:** groups of connections, consoles that open as a group and log by
  themselves, a lock for the whole program (the vault still has one), the list of BGP import and export rules,
  Excel files as the source of a change, files for ServiceNow, and the choice of twenty colour themes.
- **Any certificate is no longer accepted.** VERTEX remembers the one you have checked instead.

## 1.0.0

The first version, of December 2026.
