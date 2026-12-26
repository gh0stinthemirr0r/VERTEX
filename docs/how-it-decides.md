# How it decides

VERTEX does not try a policy with a few sessions. It turns every rule into sets of sessions and works with
those sets. "This rule is never reached" and "nothing changes for any traffic" therefore hold for every
session there can be. This page says what that covers, what is assumed, and what only a firewall can know.

## One model for everything

A running firewall, a Panorama, an exported configuration, a tech-support file and a kept snapshot are read
into the same model, and every question is answered from it. An answer about a file and one about a device
with the same configuration are the same answer.

A session is described by its two zones, two addresses, application, port, user and URL category. A rule is a
short list of boxes in that space. Questions become operations on boxes: subtract what the rules above already
decide, intersect with what somebody asks about, compare what is left.

| Question | How it is answered |
|---|---|
| Is this rule ever reached? | What it could match, minus everything the rules above it decide. If nothing is left, it is *shadowed*. |
| Does this rule make a difference? | If the same would happen to all of its traffic without it, it is *redundant*. |
| Does anything go against this guardrail? | The traffic it speaks of, cut along the rules that decide it. |
| What does this change mean? | The policy before and after, cut into the regions where they disagree. |
| Could an existing rule take this in? | Rules that lack only one thing are tried out with it. One is suggested if everything asked for works then, together with what else it would open. Those that would open far more than was asked for are left out. |
| What can go? | One rule at a time, asking again after each, because two rules can each be redundant because of the other. At the end the policy before and after is compared as a whole. |

If a question breaks into more pieces than can be handled, the answer says that it is not complete. It is
never cut short in silence.

## What only the firewall knows

A configuration does not say which addresses `app.example.com` has, who belongs to a group, or which sites are
in a URL category. VERTEX keeps such a list as an unknown: any address could be in it, or not. A proof holds
for both cases. Where the answer depends on it, the answer names it:

> ‘Partner-Portal’ would allow it for whatever is in portal.example.com (FQDN). Only the firewall knows
> whether any of this is.

This concerns FQDN objects, external lists, regions, user groups, URL categories, host information profiles,
schedules, device tags, and anything in a rule that VERTEX does not understand. Nothing is skipped: a criterion
it does not know becomes a condition with the name it has in the configuration.

A trace is more definite. It names the rule that certainly decides, and lists the rules above it that would
come first if something is in one of their lists. On a live firewall VERTEX reads the members of the lists that
matter, and **Compare with the firewall** puts the same questions to the firewall's own test commands.

## Applications

The application of a session is taken as given. VERTEX does not work out what App-ID would make of the traffic.

- **`application-default`** means the ports an application has by definition. They come from the content of the
  device, once somebody has read it, or from a list inside VERTEX. An application nobody knows is a condition.
- **Decrypted sessions** have a second port. Palo Alto Networks documents that a rule with
  `application-default` accepts the *secure port* of an application for a decrypted session. VERTEX counts that
  port where any rule decrypts, under the condition that the firewall decrypts the session. Their page gives the
  numbers for web-browsing (443). For SMTP (465), FTP (990), LDAP (636), IMAP (993) and POP3 (995) VERTEX uses the
  registered ports for TLS.
- **Application filters** are worked out from the content of the device. Without it, or where only some of
  their characteristics fit, a filter is an unknown list.
- **Application overrides** are applied in a trace, which then says "always counts as". Everywhere else the
  application stays what the question says. A comparison lists overrides that differ.

## Traffic within a zone

If no rule decides, `intrazone-default` allows what stays within a zone and `interzone-default` blocks the rest,
unless somebody has changed them.

A guardrail such as "block 10.1.0.0/16 to 10.2.0.0/16" would be broken by that default alone wherever both
live in the same zone, which is rarely what it is meant to say. So traffic that only this default allows counts
when the statement names a zone on both sides, when everything it speaks of lies in the same zone, or when it
ends with `+same-zone`. Otherwise the statement holds, and says "Hosts within trust reach each other".

A firewall also has no say in what does not come through it. If both networks are behind the same router or the
same tunnel, that router passes the traffic on by itself. Such a statement is "not here" in this place. Networks
right at an interface, behind different routers or behind different tunnels do count, because their hosts may
well meet at the firewall. Where routes are learned and several ways are possible, VERTEX assumes that they do.

The same goes for addresses that are behind none of the zones here: private ones that only the default route to
the internet covers. The verdict is "not here", and names the rules that would allow it if a route led there.

## Where addresses are

A rule can say `any`, but not every address is everywhere. Where interfaces and static routes are known,
VERTEX works out which addresses are behind which zone and leaves out what cannot be: visitors do not reach
10.0.0.0/8 through a rule that lets them out to the internet, because nothing in 10.0.0.0/8 is out there. The
answer says when it rests on this. Routes that a protocol has learned are not in a configuration. Only a trace
or a map with live routes has them.

**Outside** is where a default route or a provider is, and zones whose name says so, such as `untrust`,
`internet` or `outside`. In a Panorama without templates there are only names to go by. You can say it yourself
for each configuration, on the pages *Zones* and *Exposure* or with `--outside` on the command line. That counts
more than anything VERTEX works out. Where the interfaces of such a zone have public addresses, the internet is
behind it, and nobody there has a private one. Behind any other, somebody may: a partner's network, or a line that
gets its address from the provider, because a configuration does not say which address that is.

**Everybody** may use a rule that lets in at least half of all outside addresses, of IPv4 or of IPv6. A rule for
`0.0.0.0/0` is as open as one for `any`, and it stays open when a list of bad addresses, some networks or a few
countries are left out. The audit then says "almost anyone", and *Exposure* shows what is left out.

## Forwarding rules that watch an address

A policy-based forwarding rule can monitor an address. While that answers, new sessions leave the way the rule says.
Once it does not, they go another way: through the forwarding rules after it if the rule is set to be disabled then,
otherwise as the routing table says. A trace is about a new session. It assumes that the address answers, and says
so, together with what happens if not.

## Panorama

- A rule or object in a device group is looked up from the place it is used in, and the nearest definition
  counts. If *Objects defined in ancestors will take higher precedence* is on, the farthest one does.
- The settings of all templates of a stack are put together. Lists of members are joined. Where two templates
  set the same value, the higher one in the stack counts, and what the firewall sets itself comes before all of
  them. Variables are filled in for each firewall.
- Rules that Panorama limits to certain firewalls count only for those. For the device group as a whole they
  are a condition.
- Panorama knows of a firewall's own settings only what a template sets. If no template says who may reach the
  management interface, the audit calls that not known: it is neither a finding nor passed. VERTEX reads the
  complete configuration once you open the firewall itself.
- On a firewall that is connected directly, rules and objects from Panorama are shown and count. The audit judges
  them, says that they come from Panorama, and suggests no change there. Whether one of them is used at all shows
  only on all the firewalls that have it, so that is a question for Panorama, too. If the firewall was opened
  through its Panorama, the details of such a rule lead to the place where it is written.

## What a comparison covers

Security rules are compared session by session, with everything they refer to. A rule that was split in two, or a
group that was renamed, is no change if it means the same. For each region that differs you see what happened to
it before and after, and which rules did that.

Everything else that can change what becomes of a session is found and listed by name, without working out
what it means: NAT, policy-based forwarding, decryption, QoS, authentication, DoS protection, overrides and
tunnel inspection, objects that rules use by name only, such as profiles and lists, networks (zones, interfaces,
routes, tunnels), and firewalls that moved to another device group. If only such things changed, the comparison
says "The security rules treat traffic as before, but more has changed".

`vertex diff --fail-on traffic` counts these as a change. `--fail-on opened` does not, because nobody can say
whether they open anything.

## No answer is not a good answer

That nothing is reported is good news only if somebody was asked and has answered.

- **Watched devices.** "No watched device shows a known problem" is said only when all of them have answered. A
  device that does not answer is named, with the time of its last answer, and so is one that VERTEX cannot ask
  because the vault is still locked. If it answers only some questions, *Not answered* lists the others.
- **Alerts** stay open when VERTEX is closed and started again. One ends when the device itself has shown for two
  minutes that it is over, or when you stop watching the device.
- **Rules without traffic.** Each firewall counts for itself how often its rules match, also in a pair. The audit
  calls a rule unused only if every firewall that has it was counted, also those of other places, and the partner in
  a pair. If one did not answer, it is named. A rule that never matched gets 30 days before the audit speaks of it,
  one that did match gets 90. Rules that block are left out, because they do no harm while they wait.
- **Neighbours.** Soon after an OSPF neighbour has failed, a firewall does not list it any more. VERTEX remembers
  those it has seen while it watched, and misses them.
- **Before and after.** What one of the two states does not tell is listed as not compared. It never counts as
  unchanged.
- **Pushing from Panorama.** Panorama can call a push finished although a firewall never got it. VERTEX reads how it
  went on each of them, and names those without the policy.
- **Firewalls behind Panorama.** When a request that Panorama should pass on is refused, VERTEX looks into Panorama's
  list of devices. That tells a firewall that refuses something from one that is not connected.
- **The advanced routing engine** answers other commands than the older one. VERTEX reads its routes. No public page
  was found that shows how it answers about BGP and OSPF neighbours, so VERTEX says that it cannot read them. It
  does not show an empty list.

## What was never tried on a real device

VERTEX was developed against a simulated Panorama and nine simulated firewalls. They speak the documented XML
API over TLS and SSH, but they were written by the same hand. These points follow [documentation](sources.md) or are
assumptions, and are the first to look at if something is not as it should be:

- how templates of a stack are combined, as described above
- that the configuration of a Panorama lists its firewalls by serial number only; VERTEX takes their names from what
  Panorama says about connected devices, and shows serial numbers where it has only a file
- the name of the setting for the precedence of ancestors, which no public page gives; VERTEX takes any
  element under the device's settings that speaks of the precedence of ancestors or shared objects
- the secure ports that Palo Alto Networks does not list, and how the content of a device writes them
- the answers to `show config list changes`, `test nat-policy-match` and `test pbf-policy-match`
- which address a monitored forwarding rule watches if it names none; VERTEX takes the next hop
- the time at which a rule was made, as a firewall gives it along with the rule's counter; new rules get their 30 days
  from then on
- the answers to a change made as one transaction (`multi-config`, PAN-OS 10.2 and later)
- how Panorama tells what became of a push on each firewall; VERTEX follows the client libraries that Palo Alto
  Networks publishes
- how a new tag without a colour is written, which a request makes when it names one that does not exist
- whether Panorama passes on a question about the log of a firewall it manages; if it refuses, or answers with
  the entries of all its firewalls, VERTEX asks it for those of that one
- what the traffic log says about a session that was blocked with its first packet; VERTEX takes the application
  as not known if it is `not-applicable`, `incomplete` or `insufficient-data`
- whether an application filter with several characteristics means all of them or any; if only some fit, VERTEX
  leaves it open
- how a device lengthens the keys of SNMP version 3 for AES-192 and AES-256 if MD5 or SHA-1 is too short for them;
  two ways are in use, and VERTEX tries both

If you find a difference, an [issue](https://github.com/gh0stinthemirr0r/VERTEX/issues) with the smallest
configuration that shows it helps most. Please leave out real names and addresses.
