# Security

VERTEX holds the keys to firewalls and their complete configuration. This page says what it keeps, what it sends,
and what it does so that a mistake or an attack stays small. To report a weakness, see
[SECURITY.md](../SECURITY.md).

- [What it keeps, and where](#what-it-keeps-and-where)
- [Credentials](#credentials)
- [What leaves the computer](#what-leaves-the-computer)
- [Whom it talks to](#whom-it-talks-to)
- [Read only](#read-only)
- [Changes](#changes)
- [What comes from elsewhere](#what-comes-from-elsewhere)
- [In a browser and in pipelines](#in-a-browser-and-in-pipelines)
- [Backup and restore](#backup-and-restore)
- [Checking what you downloaded](#checking-what-you-downloaded)

## What it keeps, and where

Everything is in one folder, which **Settings › Data and version** shows:

| System | Folder |
|---|---|
| Windows | `%LOCALAPPDATA%\com.vertex.app\v2` |
| macOS | `~/Library/Application Support/com.vertex.app/v2` |
| Linux | `~/.local/share/com.vertex.app/v2` |

| In it | |
|---|---|
| `vertex.db` | Configurations, history, alerts, cases, settings and the activity log |
| `vault.json` | Credentials, encrypted |
| `evidence`, `files` | Files kept with cases, and tech-support files |
| `applications` | Lists of applications read from devices |
| `logs` | What the program says about itself, for 14 days |
| `replaced-…` | What was here before a backup was restored |

Only you and administrators of the computer can look into this folder.

**Only the vault is encrypted.** The database holds complete configurations, and these contain password hashes
and shared keys in the form the firewall writes them. Anybody who can read your files can read it. Use the
encryption of your disk.

Old data goes by itself: configurations after 180 days and measurements after 30, unless you choose otherwise.
The newest configurations of each device stay, and so does every one you pinned. What is deleted is overwritten in
the database.

Removing a connection deletes its key and everything stored about it and the firewalls behind it: configurations,
measurements, alerts, states you kept and findings you accepted. Entries in the activity log and steps in cases stay.
The same happens to all that comes from the lab when it is stopped or VERTEX ends. If VERTEX was killed, the
next start does it.

The **activity log** records every change to a device, every commit, and what was done to connections and the
vault. Its entries are chained with a key from the credential store of your computer, so that VERTEX notices if
one was changed or removed. That does not stop somebody who can use your account.

## Credentials

API keys, passwords and private keys are in the vault. Each is encrypted with AES-256-GCM-SIV and bound to what it
is for, so that entries cannot be exchanged. The key of the vault is itself encrypted, in one or both of these ways:

- by the credential store of the system, that is Windows Credential Manager, the macOS keychain or the
  secret service on Linux: it then opens for whoever is signed in as you
- by a password of at least 10 characters, through Argon2id: it then opens on another computer as well

After five wrong passwords each further attempt has to wait. The vault can lock itself when nobody uses the window.
Devices you watch are still watched then, because VERTEX holds on to their connection, but nothing new can be asked.

With a user and a password, VERTEX makes an API key and forgets the password, unless you let it keep it for the
console. Credentials never reach the window, a report or a log file.

## What leaves the computer

Requests to your own devices, and what you look up in the toolkit. There is no telemetry, no account, no cloud
and no search for updates. Nothing is loaded from the internet, not even fonts.

On Windows, the window is drawn by WebView2, a part of Windows that Microsoft keeps up to date. Windows 11 has it. If
a computer does not, the installer fetches it from Microsoft. Where that is not possible, install WebView2 first, or use
`vertex serve` with any browser.

## Whom it talks to

- **Certificates.** TLS 1.2 or 1.3. A certificate that this computer does not trust is shown with its
  fingerprint before anything secret is sent. From then on only this one is accepted. If the device shows another
  one later, you are asked again.
- **Consoles.** SSH keys are treated the same way. If the key of a known host changes, VERTEX refuses to go on
  until you have looked at it.
- **Drop box.** The place that firewalls copy files to runs only while you need it. It has a new key and a new
  password every time, takes at most 32 connections, and writes only into the folder you chose. A file that
  exists is never overwritten.
- **Syslog.** Whoever can reach the port can send messages, because the protocol knows no sign-in. Messages are
  kept in memory only, up to 512 MB, and are cut at 16 KB.

Both listeners need an opening in the firewall of your computer. VERTEX does not make one.

## Read only

A new connection is read only. VERTEX then refuses every request that could change something, no matter which
page it comes from. A request counts as a change unless it is known to be harmless: `show`, looking up a route
or a policy with `test`, reading configuration, logs and exports. Other `test` commands count as changes, because
some of them sign somebody in or start a tunnel.

This is a safeguard against mistakes, not against a determined person. At a console, the rights of its user
count. If somebody must not change anything, use an administrator that cannot.

## Changes

- Every change is shown as commands and needs your agreement. So does every commit.
- Before the first step, VERTEX reads the configuration again. If it is not the one the change was worked out for,
  it refuses.
- From PAN-OS 10.2 on, all steps are sent as one transaction. Older versions get them one by one. If one fails,
  the running configuration is loaded again. **That also takes back what other administrators have changed and
  not committed.** VERTEX says so in the activity log and lists it before you take back a change yourself.
- There is one change per device at a time. Locking the vault or closing a page does not cut one in two.
- What is about to be done is written down first. If VERTEX or the computer stops in between, the next start says
  so, and the change is marked: it can be taken back, but not committed.
- A commit is followed until its end. If the device does not answer for 15 minutes, VERTEX says that the outcome is
  not known, instead of guessing.

## What comes from elsewhere

A configuration, a capture or an answer of a device may be damaged, or made to do harm.

- All readers are written in Rust, without exceptions to its memory safety in this project's own code. They were
  tried with made-up and cut files.
- Nested groups that contain themselves, a hundred thousand levels or lists that double with every step end in a
  second instead of filling the memory. Answers of a device are read up to 256 MB.
- Names can hold characters that control a terminal or turn the direction of writing. They are replaced
  wherever something is shown or printed.
- Reports in HTML contain no scripts, and all text in them is text. In tables for Excel and in CSV, nothing that
  begins like a formula is one.
- The window shows only what is in the program itself. It cannot load anything from elsewhere.

## In a browser and in pipelines

`vertex serve` answers only on this computer, only under its own name, and only to somebody who has the token
that it prints at the start. A web page from elsewhere reaches nothing. Set `VERTEX_TOKEN` (at least 24 characters)
if you want to choose it yourself.

`vertex` takes an API key only from the variable `VERTEX_API_KEY`, because others on the same computer can see
the command line. It keeps nothing. `vertex lab` and `vertex serve --temporary` use a folder of their own, which goes
when they end. If they were killed, the next start removes it.

`VERTEX_LOG=debug` makes the program say more. It names hosts and addresses, but no credentials.

## Backup and restore

A backup is one file with everything above except the log files. The vault in it stays encrypted. Without a vault
password it only opens on the computer it came from. The rest is not encrypted: treat the file like the
configurations in it.

A restore takes effect at the next start. What was there before is moved to a folder `replaced-…` and stays
until you delete it. A backup that unpacks to more than 4 GB and more than 200 times its size is refused.

## Checking what you downloaded

The packages are not signed yet, so Windows and macOS warn when you start them. Every release has files with the
checksums of its packages, one for each system. Compare:

```powershell
Get-FileHash .\VERTEX_2.0.0_x64-setup.exe
```

```console
$ sha256sum --check SHA256SUMS-linux-x64.txt --ignore-missing
```

Releases also come with a proof of where they were built:

```console
$ gh attestation verify VERTEX_2.0.0_x64-setup.exe --repo gh0stinthemirr0r/VERTEX
```
