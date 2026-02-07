# PAN-OS CLI Command Reference
## Complete Command Syntax Guide

---

# TABLE OF CONTENTS

1. [CLI Modes & Navigation](#cli-modes--navigation)
2. [Operational Mode Commands](#operational-mode-commands)
3. [Configuration Mode Commands](#configuration-mode-commands)
4. [Show Commands (Operational)](#show-commands-operational)
5. [Request Commands](#request-commands)
6. [Test Commands](#test-commands)
7. [Debug Commands](#debug-commands)
8. [Network Utility Commands](#network-utility-commands)
9. [Set Commands (Configuration)](#set-commands-configuration)
10. [Commit & Validation](#commit--validation)

---

# 1. CLI MODES & NAVIGATION

## Entering Configuration Mode
```
configure
```

## Exiting Configuration Mode
```
exit
quit
```

## Navigation & Help
```
?                                    # Show available commands/options at current level
<command> ?                           # Show options for a specific command
<partial-command><Tab>               # Auto-complete command
up                                   # Move up one level in config hierarchy
top                                  # Move to top of config hierarchy
edit <path>                          # Navigate into a config node
find command keyword <keyword>       # Search for commands containing keyword
```

---

# 2. OPERATIONAL MODE COMMANDS

## System Management

```
request restart system
request shutdown system
request restart dataplane
request restart management-plane

request system software info
request system software check
request system software download version <version>
request system software download file <filename>
request system software install version <version>
request system software uninstall version <version>

request system content upgrade info
request system content upgrade check
request system content upgrade download latest
request system content upgrade install version <version>

request anti-virus upgrade info
request anti-virus upgrade check
request anti-virus upgrade download latest
request anti-virus upgrade install version <version>

request wildfire upgrade info
request wildfire upgrade check
request wildfire upgrade download latest
request wildfire upgrade install version <version>

request global-protect-client software info
request global-protect-client software check
request global-protect-client software download version <version>
request global-protect-client software install version <version>

request system private-data-reset
request system raid add <disk>
request system disk-usage cleanup threshold <percentage>
```

## High Availability (HA)

```
request high-availability sync-to-remote running-config
request high-availability sync-to-remote candidate-config
request high-availability state suspend
request high-availability state functional
request high-availability state peer

show high-availability all
show high-availability state
show high-availability link-monitoring
show high-availability path-monitoring
show high-availability transitions
show high-availability virtual-address
show high-availability interface ha1
show high-availability interface ha1-backup
show high-availability interface ha2
show high-availability interface ha2-backup
show high-availability interface ha3
```

## Licensing

```
request license info
request license fetch
request license deactivate VM-Capacity mode <auto|manual>
request license api-key set key <api-key>
```

## Certificate Management

```
request certificate generate signed-by <CA-name> certificate-name <name> name <cn> algorithm <RSA|ECDSA> digest <sha256|sha384|sha512>
request certificate import certificate-name <name> format <pem|pkcs12> certificate-file <path> private-key <path> passphrase <pass>
request certificate export certificate-name <name> format <pem|pkcs12> include-key <yes|no>
request certificate fetch scep url <url> ca-ident-name <name> certificate-name <name> csr-subject <subject>

show sslmgr-store certificate
show sslmgr-store certificate name <name>
show sslmgr-store crl
```

## File Operations

```
scp import configuration from <user@host:path> remote-port <port>
scp import certificate from <user@host:path> remote-port <port>
scp import named-snapshot from <user@host:path> remote-port <port>
scp import software from <user@host:path> remote-port <port>
scp import content from <user@host:path> remote-port <port>
scp import anti-virus from <user@host:path> remote-port <port>
scp import wildfire from <user@host:path> remote-port <port>
scp import global-protect-client from <user@host:path> remote-port <port>
scp import logdb from <user@host:path> remote-port <port>
scp import device-state from <user@host:path> remote-port <port>

scp export configuration to <user@host:path> remote-port <port>
scp export certificate to <user@host:path> remote-port <port>
scp export named-snapshot to <user@host:path> remote-port <port>
scp export tech-support to <user@host:path> remote-port <port>
scp export stats-dump to <user@host:path> remote-port <port>
scp export logdb to <user@host:path> remote-port <port>
scp export device-state to <user@host:path> remote-port <port>
scp export core-file to <user@host:path> remote-port <port>
scp export filter-pcap to <user@host:path> remote-port <port>
scp export dlp-data to <user@host:path> remote-port <port>
scp export threat-pcap to <user@host:path> remote-port <port>

tftp import configuration from <host> file <filename> remote-port <port>
tftp export configuration to <host> file <filename> remote-port <port>
```

---

# 3. SHOW COMMANDS (OPERATIONAL)

## System Information

```
show system info
show system disk-space
show system logdb-quota
show system software status
show system resources
show system environmentals
show system state
show system state filter <filter-string>
show system setting
show system setting ctd
show system setting logging
show system setting management
show system setting nat
show system setting session
show system setting ssl-decrypt
show system setting target-vsys
show system files
show system raid detail
show system masterkey-properties
show clock
show admins
show admins all
```

## Jobs & Tasks

```
show jobs id <id>
show jobs all
show jobs pending
show jobs processed
```

## Interface & Network

```
show interface all
show interface <interface-name>
show interface management
show interface logical
show interface hardware

show arp all
show arp <interface-name>

show mac all
show mac <interface-name>

show neighbor all
show neighbor <interface-name>

show routing route
show routing route type <static|connect|bgp|ospf|rip|ospfv3|ripng>
show routing route destination <ip/mask>
show routing route interface <interface>
show routing route virtual-router <vr-name>
show routing summary
show routing fib
show routing fib virtual-router <vr-name>
show routing protocol bgp summary
show routing protocol bgp loc-rib
show routing protocol bgp peer
show routing protocol bgp peer-group
show routing protocol bgp policy redistribute
show routing protocol bgp rib-out
show routing protocol ospf summary
show routing protocol ospf neighbor
show routing protocol ospf interface
show routing protocol ospf dumplsdb
show routing protocol ospf graceful-restart
show routing protocol ospfv3 summary
show routing protocol ospfv3 neighbor
show routing protocol ospfv3 interface
show routing protocol rip summary
show routing protocol rip interface
show routing protocol redistribution
show routing multicast route
show routing multicast igmp interface
show routing multicast igmp membership
show routing multicast pim neighbor
show routing multicast pim interface
show routing multicast mroute

show routing resource
show routing stats

show vlan all
show vlan id <vlan-id>

show dhcp server lease all
show dhcp server lease interface <interface>
show dhcp client state all
show dhcp client state interface <interface>
show dhcp relay agent all
show dhcp relay agent interface <interface>

show dns-proxy cache all
show dns-proxy fqdn all
show dns-proxy fqdn domain <domain>

show netflow collector statistics

show lldp interface all
show lldp interface <interface>
show lldp neighbors all

show lacp aggregate-ethernet all
show lacp aggregate-ethernet <ae-name>
```

## Zones

```
show zone-protection zone <zone-name>
show zone all
```

## Firewall Sessions

```
show session all
show session all filter source <ip> destination <ip> application <app> from <zone> to <zone> sport <port> dport <port> state <active|discard|init|closed> type <flow|predict> nat <yes|no> ssl-decrypt <yes|no> source-user <user> source-zone <zone> destination-zone <zone> protocol <6|17|1> min-kb <kb> ingress <interface> egress <interface>
show session id <session-id>
show session info
show session meter
show session all count
show session all filter count <yes>

clear session all
clear session all filter source <ip> destination <ip> application <app> from <zone> to <zone> dport <port> state <active|discard>
clear session id <session-id>
```

## Security Policy (Running)

```
show running security-policy
show running nat-policy
show running pbf-policy
show running qos-policy
show running dos-policy
show running sdwan-policy
show running decryption-policy
show running tunnel-inspect-policy
show running application-override-policy
show running authentication-policy
show running network-packet-broker-policy
```

## Rule Hit Count

```
show rule-hit-count vsys vsys1 rule-base security rules all
show rule-hit-count vsys vsys1 rule-base security rules rule-name <name>
show rule-hit-count vsys vsys1 rule-base nat rules all
show rule-hit-count vsys vsys1 rule-base pbf rules all
show rule-hit-count vsys vsys1 rule-base decryption rules all
show rule-hit-count vsys vsys1 rule-base qos rules all
show rule-hit-count vsys vsys1 rule-base dos rules all
show rule-hit-count vsys vsys1 rule-base application-override rules all
show rule-hit-count vsys vsys1 rule-base authentication rules all
show rule-hit-count vsys vsys1 rule-base sdwan rules all
show rule-hit-count vsys vsys1 rule-base tunnel-inspect rules all
```

## Threats & Content

```
show threat id <threat-id>

show predefined application <app-name>
show predefined application-filter <filter-name>
show predefined service
show predefined url-categories

show running application
show running application-group
show running application-filter

show running content-id-status
show running content-id-settings
show running ctd-status

show running url-filter
```

## GlobalProtect

```
show global-protect-gateway current-user
show global-protect-gateway current-user gateway <gateway-name>
show global-protect-gateway statistics
show global-protect-gateway flow
show global-protect-gateway previous-user
show global-protect-portal current-user
show global-protect-portal statistics
show global-protect-satellite current-peer
show global-protect-satellite statistics
show global-protect-client state
```

## User-ID

```
show user ip-user-mapping all
show user ip-user-mapping all type <UNKNOWN|GP|AD|CP|EDIR|SSO|SYSLOG|XMLAPI|USERID>
show user ip-user-mapping ip <ip-address>
show user group-mapping state all
show user group-mapping statistics
show user group name <group-name>
show user group list
show user user-id-agent state all
show user user-id-agent statistics
show user ts-agent state all
show user server-monitor state all
show user server-monitor statistics
```

## Logging

```
show log traffic
show log traffic direction equal <forward|backward> bytes greater-than <bytes>
show log traffic start-time equal <YYYY/MM/DD@HH:MM:SS> end-time equal <YYYY/MM/DD@HH:MM:SS>
show log traffic query equal <filter-string>
show log traffic csv-output equal yes

show log threat
show log threat start-time equal <YYYY/MM/DD@HH:MM:SS> end-time equal <YYYY/MM/DD@HH:MM:SS>
show log threat query equal <filter-string>
show log threat csv-output equal yes

show log url
show log url start-time equal <YYYY/MM/DD@HH:MM:SS> end-time equal <YYYY/MM/DD@HH:MM:SS>
show log url query equal <filter-string>

show log wildfire
show log wildfire start-time equal <YYYY/MM/DD@HH:MM:SS> end-time equal <YYYY/MM/DD@HH:MM:SS>

show log data
show log data start-time equal <YYYY/MM/DD@HH:MM:SS> end-time equal <YYYY/MM/DD@HH:MM:SS>

show log config
show log config start-time equal <YYYY/MM/DD@HH:MM:SS> end-time equal <YYYY/MM/DD@HH:MM:SS>

show log system
show log system start-time equal <YYYY/MM/DD@HH:MM:SS> end-time equal <YYYY/MM/DD@HH:MM:SS>
show log system query equal <filter-string>

show log alarm
show log hipmatch
show log userid
show log iptag
show log decryption
show log authentication
show log globalprotect
show log tunnel
show log sctp

show log-collector detail
show log-collector preference-list
show log-collector statistics
```

## Panorama (Managed Device View)

```
show panorama-status
show panorama devices connected
show panorama devices all
```

## VPN / IPSec / IKE

```
show vpn ipsec-sa
show vpn ipsec-sa tunnel <tunnel-name>
show vpn ike-sa
show vpn ike-sa gateway <gw-name>
show vpn flow
show vpn flow name <tunnel-name>
show vpn tunnel
show vpn tunnel id <id>
show vpn gateway
```

## SSL Decryption

```
show system setting ssl-decrypt certificate-cache
show system setting ssl-decrypt crl-status
show system setting ssl-decrypt counters global
show system setting ssl-decrypt counters vsys <vsys>
show system setting ssl-decrypt exclude-cache
```

## Counters & Statistics

```
show counter global
show counter global filter delta yes
show counter global filter packet-filter yes
show counter global filter severity <drop|error|warn|info>
show counter global filter category <flow|tcp|url|nat|session|resource|ssl|ipsec|pktproc|ha|dfa|crypto|proxy|mgmt|ctd|dos|appid|userid|sdwan>
show counter global filter aspect <ha|resource|session|pktproc|sys>

show counter interface <interface-name>

show counter global name <counter-name>

clear counter all
```

## Packet Buffer & Resource

```
show running resource-monitor second
show running resource-monitor second last <60>
show running resource-monitor minute
show running resource-monitor minute last <60>
show running resource-monitor hour
show running resource-monitor hour last <24>
show running resource-monitor day
show running resource-monitor day last <30>
show running resource-monitor week
show running resource-monitor ingress-backlogs

show session info                    # shows session table utilization

show system resources                # CPU, memory, load averages
show system statistics application
show system statistics session
```

## VSYS

```
set system setting target-vsys <vsys-name>
set system setting target-vsys none
show system setting target-vsys
```

## SD-WAN

```
show sdwan connection all
show sdwan connection name <name>
show sdwan dg-info
show sdwan interface
show sdwan path-quality
show sdwan saas-quality
show sdwan traffic-distribution
```

## Wildfire

```
show wildfire status
show wildfire statistics
show wildfire last <n> reports
show wildfire latest reports
```

---

# 4. REQUEST COMMANDS

## Tech Support & Diagnostics

```
request tech-support dump
request stats dump

request pcap-filter set index <index> ingress-interface <interface> source <ip> destination <ip> protocol <protocol> src-port <port> dst-port <port> non-ip <yes|no>
request pcap-filter set index <index> match <filter-string>
request pcap-filter delete index <index>
request pcap-filter list

request set-packet-diag-filter match <match-string>
request clear-packet-diag-filter
request enable-packet-diag
request disable-packet-diag
```

## Configuration Management

```
request config-lock add comment <comment>
request config-lock remove
request config-lock show
request commit-lock add comment <comment>
request commit-lock remove admin <admin-name>
request commit-lock show
```

## Log Management

```
request clear-log traffic
request clear-log threat
request clear-log url
request clear-log config
request clear-log system
request clear-log alarm
request clear-log wildfire
request clear-log data
```

## WildFire

```
request wildfire upload url <url>
request wildfire upload file <filepath>
request wildfire registration
```

## Management Plane

```
request management-plane restart
request restart management-server
```

## Password

```
request password-complexity set enabled <yes|no> minimum-length <length> minimum-uppercase-letters <num> minimum-lowercase-letters <num> minimum-numeric-letters <num> minimum-special-characters <num> password-history-count <count> new-password-differs-by-characters <num>
```

## Content Updates

```
request content upgrade check
request content upgrade download latest
request content upgrade install version <version>
request anti-virus upgrade check
request anti-virus upgrade download latest
request anti-virus upgrade install version <version>
request url-filtering upgrade check
request url-filtering upgrade download latest
request url-filtering upgrade install version <version>
```

## GlobalProtect Client

```
request global-protect-client logout user <user> computer <computer> gateway <gw>
request global-protect-client disconnect-gateway user <user> computer <computer> gateway <gw>
```

## Batch Commands

```
request batch revert ha-sync-peer <peer-serial>
request batch software <check|download|install> devices <serial-list> version <version>
request batch content <check|download|install> devices <serial-list> version <version>
```

## Chassis (PA-7000 series)

```
request chassis power-cycle slot <slot>
request chassis fpc restart slot <slot>
request chassis fpc status
```

## Device State

```
request device-state export
request device-state import
```

---

# 5. TEST COMMANDS

## Security Policy Match

```
test security-policy-match source <ip> destination <ip> protocol <num> application <app> from <zone> to <zone> destination-port <port> source-user <user> category <url-category>
```

## NAT Policy Match

```
test nat-policy-match source <ip> destination <ip> protocol <num> from <zone> to <zone> destination-port <port> source-port <port> interface <interface>
```

## Authentication Policy Match

```
test authentication-policy-match source <ip> destination <ip> protocol <num> from <zone> to <zone> destination-port <port> source-user <user> category <url-category>
```

## PBF Policy Match

```
test pbf-policy-match source <ip> destination <ip> protocol <num> from <zone> to <zone> destination-port <port> source-port <port> application <app> ingress-interface <interface>
```

## Decryption Policy Match

```
test decryption-policy-match source <ip> destination <ip> from <zone> to <zone> destination-port <port> source-user <user> category <url-category>
```

## QoS Policy Match

```
test qos-policy-match source <ip> destination <ip> from <zone> to <zone> destination-port <port> source-port <port> protocol <num> application <app>
```

## DOS Policy Match

```
test dos-policy-match source <ip> destination <ip> from <zone> to <zone> destination-port <port> source-port <port> protocol <num>
```

## SD-WAN Policy Match

```
test sdwan-policy-match source <ip> destination <ip> protocol <num> from <zone> to <zone> destination-port <port> source-port <port> application <app>
```

## Routing

```
test routing fib-lookup virtual-router <vr-name> ip <ip-address>
```

## URL Filtering

```
test url-info-cloud <url>
test url-info-host <url>
```

## WildFire

```
test wildfire registration
```

## Dynamic Updates

```
test dynamic-update check
```

## LDAP / RADIUS / Kerberos / TACACS / SAML

```
test authentication authentication-profile <profile-name> username <user> password
test authentication authentication-profile <profile-name> username <user> password <password>
```

## User-ID

```
test user-id-agent <agent-name>
```

## CP (Captive Portal)

```
test cp-policy-match source <ip> from <zone>
```

---

# 6. DEBUG COMMANDS

## Dataplane Diagnostics

```
debug dataplane packet-diag set filter match <filter>
debug dataplane packet-diag set filter on
debug dataplane packet-diag aggregate-counters on
debug dataplane packet-diag set log feature flow basic
debug dataplane packet-diag set log feature flow all
debug dataplane packet-diag set log feature tcp all
debug dataplane packet-diag set log feature arp all
debug dataplane packet-diag set log feature nat all
debug dataplane packet-diag set log feature pbf all
debug dataplane packet-diag set log feature offload all
debug dataplane packet-diag set log feature qos all
debug dataplane packet-diag set log feature dos all
debug dataplane packet-diag set log feature ipsec all
debug dataplane packet-diag set log feature ssl all
debug dataplane packet-diag set log feature ctd all
debug dataplane packet-diag set log feature sdwan all
debug dataplane packet-diag set log feature proxy all
debug dataplane packet-diag set log feature appid all
debug dataplane packet-diag show setting
debug dataplane packet-diag set capture stage <firewall|receive|transmit|drop> file <filename>
debug dataplane packet-diag set capture stage receive file rx.pcap
debug dataplane packet-diag set capture stage transmit file tx.pcap
debug dataplane packet-diag set capture stage firewall file fw.pcap
debug dataplane packet-diag set capture stage drop file dp.pcap
debug dataplane packet-diag set capture on
debug dataplane packet-diag set capture off
debug dataplane packet-diag clear all
debug dataplane packet-diag clear filter all
debug dataplane packet-diag clear log
debug dataplane packet-diag clear capture all
debug dataplane packet-diag show counter
debug dataplane packet-diag dump

debug dataplane pool statistics
debug dataplane internal vif link
debug dataplane show neighbor all
```

## Management Plane

```
debug management-plane restart <process-name>
debug management-server show <process-name>
debug management-plane process-status
```

## Software

```
debug software restart process <process-name>
debug software process-status
debug software status
```

## Logging

```
debug logging on
debug logging off
debug syslog-ng stats
```

## IKE / IPSec

```
debug ike stat
debug ike pcap on
debug ike pcap off
debug ike global on <debug-level>
debug ike global off

debug ipsec stat
debug ipsec pcap on
debug ipsec pcap off
debug ipsec global on <debug-level>
debug ipsec global off
```

## SSL

```
debug dataplane ssl-decrypt show session-cache
debug dataplane ssl-decrypt show certificate-cache
debug dataplane ssl-decrypt counters global
```

## Routing

```
debug routing protocol bgp log-level <emergency|alert|critical|error|warning|notice|informational|debug>
debug routing protocol ospf log-level <emergency|alert|critical|error|warning|notice|informational|debug>
debug routing protocol rip log-level <emergency|alert|critical|error|warning|notice|informational|debug>
debug routing stats all
debug routing stats bgp
debug routing stats ospf
```

## System

```
debug system maintenance-mode
debug system crash-info
debug system core-files
debug system processes
debug system disk-usage
```

## HA Debugging

```
debug high-availability path-monitoring statistics
debug high-availability link-monitoring statistics
```

---

# 7. NETWORK UTILITY COMMANDS

```
ping host <ip-or-hostname>
ping source <source-ip> host <ip-or-hostname>
ping count <count> host <ip-or-hostname>
ping size <size> host <ip-or-hostname>
ping do-not-fragment host <ip-or-hostname>
ping ttl <ttl> host <ip-or-hostname>
ping tos <tos> host <ip-or-hostname>
ping interface <interface> host <ip-or-hostname>
ping pattern <hex-pattern> host <ip-or-hostname>

traceroute host <ip-or-hostname>
traceroute source <source-ip> host <ip-or-hostname>
traceroute host <ip-or-hostname> wait <seconds>

ssh host <ip-or-hostname>
ssh host <ip-or-hostname> port <port>
ssh host <ip-or-hostname> source <source-ip>

telnet host <ip-or-hostname> port <port>

mtr host <ip-or-hostname>
mtr host <ip-or-hostname> source <source-ip>
```

---

# 8. SET COMMANDS (CONFIGURATION MODE)

## Device Settings

```
set deviceconfig system hostname <name>
set deviceconfig system domain <domain>
set deviceconfig system ip-address <ip>
set deviceconfig system netmask <mask>
set deviceconfig system default-gateway <ip>
set deviceconfig system dns-setting servers primary <ip>
set deviceconfig system dns-setting servers secondary <ip>
set deviceconfig system ntp-servers primary-ntp-server ntp-server-address <ip>
set deviceconfig system ntp-servers secondary-ntp-server ntp-server-address <ip>
set deviceconfig system timezone <timezone>
set deviceconfig system login-banner <text>
set deviceconfig system panorama-server <ip>
set deviceconfig system panorama-server-2 <ip>
set deviceconfig system motd-and-banner banner-header <text>
set deviceconfig system motd-and-banner banner-header-color <color>
set deviceconfig system motd-and-banner banner-header-text-color <color>
set deviceconfig system motd-and-banner banner-header-footer-match <yes|no>
set deviceconfig system update-server <server>
set deviceconfig system service disable-telnet <yes|no>
set deviceconfig system service disable-http <yes|no>
set deviceconfig system service disable-https <yes|no>
set deviceconfig system service disable-ssh <yes|no>
set deviceconfig system service disable-snmp <yes|no>
set deviceconfig system service disable-userid-service <yes|no>
set deviceconfig system service disable-userid-syslog-listener-ssl <yes|no>
set deviceconfig system service disable-userid-syslog-listener-udp <yes|no>
set deviceconfig system permitted-ip <ip/mask>
set deviceconfig system snmp-setting access-setting version <v2c|v3>
set deviceconfig system snmp-setting access-setting version v2c snmp-community-string <string>
set deviceconfig system snmp-setting snmp-system contact <contact>
set deviceconfig system snmp-setting snmp-system location <location>
set deviceconfig system snmp-setting trap-sink <name> address <ip> community <string>
set deviceconfig system snmp-setting v3-server <name> user <user> auth-pwd <pwd> priv-pwd <pwd>
set deviceconfig system syslog-certificate <cert-name>
```

## Management Interface

```
set deviceconfig system type dhcp-client
set deviceconfig system type static
set deviceconfig system speed-duplex <auto-negotiate|10Mbps-full-duplex|10Mbps-half-duplex|100Mbps-full-duplex|100Mbps-half-duplex|1Gbps-full-duplex|1Gbps-half-duplex>

set deviceconfig setting management idle-timeout <minutes>
set deviceconfig setting management api-key-lifetime <hours>
set deviceconfig setting management auto-acquire-commit-lock <yes|no>
```

## Admin Accounts

```
set mgt-config users <username> phash <hash>
set mgt-config users <username> permissions role-based superuser <yes>
set mgt-config users <username> permissions role-based superreader <yes>
set mgt-config users <username> permissions role-based deviceadmin <yes>
set mgt-config users <username> permissions role-based devicereader <yes>
set mgt-config users <username> permissions role-based vsysadmin vsys <vsys-list>
set mgt-config users <username> permissions role-based vsysreader vsys <vsys-list>
set mgt-config users <username> permissions role-based custom profile <profile-name>
set mgt-config users <username> public-key <key>
set mgt-config users <username> authentication-profile <profile-name>
set mgt-config users <username> client-certificate-only <yes|no>
set mgt-config password-complexity enabled <yes|no>
set mgt-config password-complexity minimum-length <num>
set mgt-config password-complexity minimum-uppercase-letters <num>
set mgt-config password-complexity minimum-lowercase-letters <num>
set mgt-config password-complexity minimum-numeric-letters <num>
set mgt-config password-complexity minimum-special-characters <num>
set mgt-config password-complexity block-username-inclusion <yes|no>
set mgt-config password-complexity new-password-differs-by-characters <num>
set mgt-config password-complexity password-history-count <num>
set mgt-config password-complexity password-change-on-first-login <yes|no>
set mgt-config password-complexity password-change-period-block <num-days>
```

## Interfaces

```
# Ethernet Interface
set network interface ethernet <ethernet1/X> layer3 ip <ip/mask>
set network interface ethernet <ethernet1/X> layer3 ipv6 address <ipv6/prefix>
set network interface ethernet <ethernet1/X> layer3 mtu <mtu>
set network interface ethernet <ethernet1/X> layer3 interface-management-profile <profile>
set network interface ethernet <ethernet1/X> layer3 dhcp-client
set network interface ethernet <ethernet1/X> layer3 lldp enable <yes|no>
set network interface ethernet <ethernet1/X> layer3 ndp-proxy enabled <yes|no>
set network interface ethernet <ethernet1/X> layer3 adjust-tcp-mss enable <yes|no>
set network interface ethernet <ethernet1/X> layer3 adjust-tcp-mss ipv4-mss-adjustment <size>
set network interface ethernet <ethernet1/X> layer3 adjust-tcp-mss ipv6-mss-adjustment <size>
set network interface ethernet <ethernet1/X> link-speed <auto|10|100|1000|10000|25000|40000|100000>
set network interface ethernet <ethernet1/X> link-duplex <auto|full|half>
set network interface ethernet <ethernet1/X> link-state <auto|up|down>
set network interface ethernet <ethernet1/X> comment <text>

# Layer2 Interface
set network interface ethernet <ethernet1/X> layer2
set network interface ethernet <ethernet1/X> layer2 lldp enable <yes|no>

# Virtual Wire Interface
set network interface ethernet <ethernet1/X> virtual-wire

# Tap Interface
set network interface ethernet <ethernet1/X> tap

# Subinterface
set network interface ethernet <ethernet1/X> layer3 units <ethernet1/X.Y> ip <ip/mask>
set network interface ethernet <ethernet1/X> layer3 units <ethernet1/X.Y> tag <vlan-id>
set network interface ethernet <ethernet1/X> layer3 units <ethernet1/X.Y> mtu <mtu>
set network interface ethernet <ethernet1/X> layer3 units <ethernet1/X.Y> interface-management-profile <profile>

# Aggregate Ethernet
set network interface aggregate-ethernet <ae1> layer3 ip <ip/mask>
set network interface aggregate-ethernet <ae1> lacp enable <yes|no>
set network interface aggregate-ethernet <ae1> lacp mode <active|passive>
set network interface aggregate-ethernet <ae1> lacp fast-failover <yes|no>
set network interface aggregate-ethernet <ae1> lacp max-ports <num>
set network interface ethernet <ethernet1/X> aggregate-group <ae-name>

# Loopback Interface
set network interface loopback units <loopback.X> ip <ip/mask>
set network interface loopback units <loopback.X> interface-management-profile <profile>
set network interface loopback units <loopback.X> comment <text>

# Tunnel Interface
set network interface tunnel units <tunnel.X> ip <ip/mask>
set network interface tunnel units <tunnel.X> mtu <mtu>
set network interface tunnel units <tunnel.X> interface-management-profile <profile>
set network interface tunnel units <tunnel.X> comment <text>

# VLAN Interface
set network interface vlan units <vlan.X> ip <ip/mask>
set network interface vlan units <vlan.X> interface-management-profile <profile>
```

## Interface Management Profile

```
set network profiles interface-management-profile <name>
set network profiles interface-management-profile <name> ping <yes|no>
set network profiles interface-management-profile <name> telnet <yes|no>
set network profiles interface-management-profile <name> ssh <yes|no>
set network profiles interface-management-profile <name> http <yes|no>
set network profiles interface-management-profile <name> https <yes|no>
set network profiles interface-management-profile <name> snmp <yes|no>
set network profiles interface-management-profile <name> response-pages <yes|no>
set network profiles interface-management-profile <name> userid-service <yes|no>
set network profiles interface-management-profile <name> userid-syslog-listener-ssl <yes|no>
set network profiles interface-management-profile <name> userid-syslog-listener-udp <yes|no>
set network profiles interface-management-profile <name> http-ocsp <yes|no>
set network profiles interface-management-profile <name> permitted-ip <ip/mask>
```

## Virtual Router

```
set network virtual-router <vr-name> interface <interface-list>

# Static Routes
set network virtual-router <vr-name> routing-table ip static-route <route-name> destination <ip/mask> nexthop ip-address <ip>
set network virtual-router <vr-name> routing-table ip static-route <route-name> destination <ip/mask> nexthop next-vr <vr-name>
set network virtual-router <vr-name> routing-table ip static-route <route-name> destination <ip/mask> nexthop discard
set network virtual-router <vr-name> routing-table ip static-route <route-name> destination <ip/mask> interface <interface>
set network virtual-router <vr-name> routing-table ip static-route <route-name> metric <metric>
set network virtual-router <vr-name> routing-table ip static-route <route-name> admin-dist <distance>
set network virtual-router <vr-name> routing-table ip static-route <route-name> path-monitor enable <yes|no>
set network virtual-router <vr-name> routing-table ip static-route <route-name> path-monitor failure-condition <any|all>
set network virtual-router <vr-name> routing-table ip static-route <route-name> path-monitor hold-time <seconds>
set network virtual-router <vr-name> routing-table ip static-route <route-name> path-monitor monitor-destinations <name> source <ip> destination <ip> enable <yes|no> interval <seconds> count <num>

# IPv6 Static Routes
set network virtual-router <vr-name> routing-table ipv6 static-route <route-name> destination <ipv6/prefix> nexthop ipv6-address <ipv6>
set network virtual-router <vr-name> routing-table ipv6 static-route <route-name> interface <interface>
set network virtual-router <vr-name> routing-table ipv6 static-route <route-name> metric <metric>

# BGP
set network virtual-router <vr-name> protocol bgp enable <yes|no>
set network virtual-router <vr-name> protocol bgp router-id <ip>
set network virtual-router <vr-name> protocol bgp local-as <asn>
set network virtual-router <vr-name> protocol bgp install-route <yes|no>
set network virtual-router <vr-name> protocol bgp reject-default-route <yes|no>
set network virtual-router <vr-name> protocol bgp allow-redistribute-default-route <yes|no>
set network virtual-router <vr-name> protocol bgp ecmp-multi-as <yes|no>
set network virtual-router <vr-name> protocol bgp dampening-profile <name> cutoff <value> reuse <value> max-hold-time <seconds> decay-half-life-reachable <seconds> decay-half-life-unreachable <seconds> enable <yes|no>
set network virtual-router <vr-name> protocol bgp peer-group <pg-name> type ibgp
set network virtual-router <vr-name> protocol bgp peer-group <pg-name> type ebgp
set network virtual-router <vr-name> protocol bgp peer-group <pg-name> type ebgp import-nexthop <original|use-self>
set network virtual-router <vr-name> protocol bgp peer-group <pg-name> type ebgp export-nexthop <resolve|use-self>
set network virtual-router <vr-name> protocol bgp peer-group <pg-name> type ebgp remove-private-as <yes|no>
set network virtual-router <vr-name> protocol bgp peer-group <pg-name> peer <peer-name> peer-address ip <ip>
set network virtual-router <vr-name> protocol bgp peer-group <pg-name> peer <peer-name> peer-as <asn>
set network virtual-router <vr-name> protocol bgp peer-group <pg-name> peer <peer-name> local-address ip <ip/mask>
set network virtual-router <vr-name> protocol bgp peer-group <pg-name> peer <peer-name> local-address interface <interface>
set network virtual-router <vr-name> protocol bgp peer-group <pg-name> peer <peer-name> connection-options keep-alive-interval <seconds>
set network virtual-router <vr-name> protocol bgp peer-group <pg-name> peer <peer-name> connection-options hold-time <seconds>
set network virtual-router <vr-name> protocol bgp peer-group <pg-name> peer <peer-name> connection-options multihop <hops>
set network virtual-router <vr-name> protocol bgp peer-group <pg-name> peer <peer-name> connection-options authentication <md5-key>
set network virtual-router <vr-name> protocol bgp peer-group <pg-name> peer <peer-name> enable <yes|no>
set network virtual-router <vr-name> protocol bgp peer-group <pg-name> peer <peer-name> max-prefixes <num>
set network virtual-router <vr-name> protocol bgp peer-group <pg-name> peer <peer-name> reflector-client <non-client|client|meshed-client>
set network virtual-router <vr-name> protocol bgp peer-group <pg-name> peer <peer-name> bfd profile <bfd-profile>
set network virtual-router <vr-name> protocol bgp peer-group <pg-name> peer <peer-name> subsequent-address-family-identifier unicast <yes|no>
set network virtual-router <vr-name> protocol bgp peer-group <pg-name> peer <peer-name> subsequent-address-family-identifier multicast <yes|no>
set network virtual-router <vr-name> protocol bgp policy import rules <rule-name> match address-prefix <ip/mask> exact <yes|no>
set network virtual-router <vr-name> protocol bgp policy import rules <rule-name> match as-path regex <regex>
set network virtual-router <vr-name> protocol bgp policy import rules <rule-name> match community regex <regex>
set network virtual-router <vr-name> protocol bgp policy import rules <rule-name> match route-table <unicast|multicast|both>
set network virtual-router <vr-name> protocol bgp policy import rules <rule-name> action allow
set network virtual-router <vr-name> protocol bgp policy import rules <rule-name> action deny
set network virtual-router <vr-name> protocol bgp policy import rules <rule-name> action allow update local-preference <value>
set network virtual-router <vr-name> protocol bgp policy import rules <rule-name> action allow update med <value>
set network virtual-router <vr-name> protocol bgp policy import rules <rule-name> action allow update weight <value>
set network virtual-router <vr-name> protocol bgp policy import rules <rule-name> action allow update as-path-limit <value>
set network virtual-router <vr-name> protocol bgp policy import rules <rule-name> action allow update community <append|overwrite|remove-all|remove-regex> value <value>
set network virtual-router <vr-name> protocol bgp policy export rules <rule-name> match address-prefix <ip/mask> exact <yes|no>
set network virtual-router <vr-name> protocol bgp policy export rules <rule-name> action allow
set network virtual-router <vr-name> protocol bgp policy export rules <rule-name> action deny
set network virtual-router <vr-name> protocol bgp policy export rules <rule-name> action allow update med <value>
set network virtual-router <vr-name> protocol bgp policy export rules <rule-name> action allow update as-path-prepend <asn>
set network virtual-router <vr-name> protocol bgp redistribution-profile <name> filter type <connect|static|ospf|rip|bgp>
set network virtual-router <vr-name> protocol bgp redistribution-profile <name> filter destination <ip/mask>
set network virtual-router <vr-name> protocol bgp redistribution-profile <name> filter interface <interface>
set network virtual-router <vr-name> protocol bgp redistribution-profile <name> priority <num>
set network virtual-router <vr-name> protocol bgp aggregate-address <ip/mask> enable <yes|no>
set network virtual-router <vr-name> protocol bgp aggregate-address <ip/mask> summary <yes|no>
set network virtual-router <vr-name> protocol bgp aggregate-address <ip/mask> as-set <yes|no>

# OSPF
set network virtual-router <vr-name> protocol ospf enable <yes|no>
set network virtual-router <vr-name> protocol ospf router-id <ip>
set network virtual-router <vr-name> protocol ospf reject-default-route <yes|no>
set network virtual-router <vr-name> protocol ospf allow-redistribute-default-route <yes|no>
set network virtual-router <vr-name> protocol ospf area <area-id> type normal
set network virtual-router <vr-name> protocol ospf area <area-id> type stub accept-summary <yes|no>
set network virtual-router <vr-name> protocol ospf area <area-id> type stub default-route metric <metric>
set network virtual-router <vr-name> protocol ospf area <area-id> type nssa accept-summary <yes|no>
set network virtual-router <vr-name> protocol ospf area <area-id> type nssa default-route metric <metric>
set network virtual-router <vr-name> protocol ospf area <area-id> type nssa default-route metric-type <ext-1|ext-2>
set network virtual-router <vr-name> protocol ospf area <area-id> interface <interface> enable <yes|no>
set network virtual-router <vr-name> protocol ospf area <area-id> interface <interface> passive <yes|no>
set network virtual-router <vr-name> protocol ospf area <area-id> interface <interface> metric <metric>
set network virtual-router <vr-name> protocol ospf area <area-id> interface <interface> priority <priority>
set network virtual-router <vr-name> protocol ospf area <area-id> interface <interface> hello-interval <seconds>
set network virtual-router <vr-name> protocol ospf area <area-id> interface <interface> dead-counts <count>
set network virtual-router <vr-name> protocol ospf area <area-id> interface <interface> retransmit-interval <seconds>
set network virtual-router <vr-name> protocol ospf area <area-id> interface <interface> transit-delay <seconds>
set network virtual-router <vr-name> protocol ospf area <area-id> interface <interface> link-type <broadcast|p2p|p2mp>
set network virtual-router <vr-name> protocol ospf area <area-id> interface <interface> authentication <md5|simple-password|none>
set network virtual-router <vr-name> protocol ospf area <area-id> interface <interface> bfd profile <bfd-profile>
set network virtual-router <vr-name> protocol ospf area <area-id> virtual-link <name> neighbor-id <router-id> transit-area-id <area-id>
set network virtual-router <vr-name> protocol ospf area <area-id> range <ip/mask> advertise <yes|no>
set network virtual-router <vr-name> protocol ospf redistribution-profile <name> filter type <connect|static|bgp|rip>
set network virtual-router <vr-name> protocol ospf export-rules <name> new-path-type <ext-1|ext-2>
set network virtual-router <vr-name> protocol ospf export-rules <name> new-tag <tag>
set network virtual-router <vr-name> protocol ospf export-rules <name> metric <metric>
set network virtual-router <vr-name> protocol ospf graceful-restart enable <yes|no>
set network virtual-router <vr-name> protocol ospf graceful-restart grace-period <seconds>
set network virtual-router <vr-name> protocol ospf graceful-restart helper-enable <yes|no>
set network virtual-router <vr-name> protocol ospf graceful-restart strict-lsa-checking <yes|no>

# OSPFv3
set network virtual-router <vr-name> protocol ospfv3 enable <yes|no>
set network virtual-router <vr-name> protocol ospfv3 router-id <ip>
set network virtual-router <vr-name> protocol ospfv3 area <area-id> interface <interface> enable <yes|no>
set network virtual-router <vr-name> protocol ospfv3 area <area-id> interface <interface> instance-id <id>
set network virtual-router <vr-name> protocol ospfv3 area <area-id> interface <interface> passive <yes|no>

# RIP
set network virtual-router <vr-name> protocol rip enable <yes|no>
set network virtual-router <vr-name> protocol rip reject-default-route <yes|no>
set network virtual-router <vr-name> protocol rip allow-redistribute-default-route <yes|no>
set network virtual-router <vr-name> protocol rip interface <interface> enable <yes|no>
set network virtual-router <vr-name> protocol rip interface <interface> mode <normal|passive|send-only>
set network virtual-router <vr-name> protocol rip interface <interface> metric <metric>
set network virtual-router <vr-name> protocol rip interface <interface> authentication <md5|simple-password|none>

# BFD (Bidirectional Forwarding Detection)
set network virtual-router <vr-name> protocol bfd profile <profile-name> mode <active|passive>
set network virtual-router <vr-name> protocol bfd profile <profile-name> min-tx-interval <ms>
set network virtual-router <vr-name> protocol bfd profile <profile-name> min-rx-interval <ms>
set network virtual-router <vr-name> protocol bfd profile <profile-name> detection-multiplier <num>
set network virtual-router <vr-name> protocol bfd profile <profile-name> multihop <yes|no>

# Redistribution
set network virtual-router <vr-name> protocol redist-profile <profile-name> filter type <connect|static|ospf|bgp|rip>
set network virtual-router <vr-name> protocol redist-profile <profile-name> filter destination <ip/mask>
set network virtual-router <vr-name> protocol redist-profile <profile-name> filter interface <interface>
set network virtual-router <vr-name> protocol redist-profile <profile-name> priority <num>
set network virtual-router <vr-name> protocol redist-profile <profile-name> action redist

# Administrative Distances
set network virtual-router <vr-name> admin-dists static <distance>
set network virtual-router <vr-name> admin-dists ospf-int <distance>
set network virtual-router <vr-name> admin-dists ospf-ext <distance>
set network virtual-router <vr-name> admin-dists ibgp <distance>
set network virtual-router <vr-name> admin-dists ebgp <distance>
set network virtual-router <vr-name> admin-dists rip <distance>

# ECMP
set network virtual-router <vr-name> ecmp enable <yes|no>
set network virtual-router <vr-name> ecmp algorithm ip-modulo
set network virtual-router <vr-name> ecmp algorithm ip-hash src-only <yes|no>
set network virtual-router <vr-name> ecmp algorithm ip-hash use-port <yes|no>
set network virtual-router <vr-name> ecmp algorithm balanced-round-robin
set network virtual-router <vr-name> ecmp algorithm weighted <interface> weight <num>
set network virtual-router <vr-name> ecmp max-paths <num>
set network virtual-router <vr-name> ecmp symmetric-return <yes|no>
set network virtual-router <vr-name> ecmp strict-source-path <yes|no>
```

## Zones

```
set zone <zone-name> network layer3 <interface-list>
set zone <zone-name> network layer2 <interface-list>
set zone <zone-name> network virtual-wire <interface-list>
set zone <zone-name> network tap <interface-list>
set zone <zone-name> network tunnel
set zone <zone-name> enable-user-identification <yes|no>
set zone <zone-name> enable-device-identification <yes|no>
set zone <zone-name> network zone-protection-profile <profile-name>
set zone <zone-name> network log-setting <log-profile>
```

## Security Policy

```
set rulebase security rules <rule-name> from <zone-list>
set rulebase security rules <rule-name> to <zone-list>
set rulebase security rules <rule-name> source <address-list|any>
set rulebase security rules <rule-name> destination <address-list|any>
set rulebase security rules <rule-name> source-user <user-list|any>
set rulebase security rules <rule-name> application <app-list|any>
set rulebase security rules <rule-name> service <service-list|any|application-default>
set rulebase security rules <rule-name> category <url-category-list|any>
set rulebase security rules <rule-name> action <allow|deny|drop|reset-client|reset-server|reset-both>
set rulebase security rules <rule-name> log-start <yes|no>
set rulebase security rules <rule-name> log-end <yes|no>
set rulebase security rules <rule-name> log-setting <log-profile>
set rulebase security rules <rule-name> profile-setting profiles virus <profile-name>
set rulebase security rules <rule-name> profile-setting profiles spyware <profile-name>
set rulebase security rules <rule-name> profile-setting profiles vulnerability <profile-name>
set rulebase security rules <rule-name> profile-setting profiles url-filtering <profile-name>
set rulebase security rules <rule-name> profile-setting profiles file-blocking <profile-name>
set rulebase security rules <rule-name> profile-setting profiles wildfire-analysis <profile-name>
set rulebase security rules <rule-name> profile-setting profiles data-filtering <profile-name>
set rulebase security rules <rule-name> profile-setting group <group-profile-name>
set rulebase security rules <rule-name> schedule <schedule-name>
set rulebase security rules <rule-name> disabled <yes|no>
set rulebase security rules <rule-name> negate-source <yes|no>
set rulebase security rules <rule-name> negate-destination <yes|no>
set rulebase security rules <rule-name> description <text>
set rulebase security rules <rule-name> tag <tag-list>
set rulebase security rules <rule-name> source-hip <hip-profile-list>
set rulebase security rules <rule-name> destination-hip <hip-profile-list>
set rulebase security rules <rule-name> qos marking ip-dscp <value>
set rulebase security rules <rule-name> qos marking ip-precedence <value>
set rulebase security rules <rule-name> qos marking follow-c2s-flow
set rulebase security rules <rule-name> option disable-server-response-inspection <yes|no>
set rulebase security rules <rule-name> source-device <device-list>
set rulebase security rules <rule-name> destination-device <device-list>

move rulebase security rules <rule-name> top
move rulebase security rules <rule-name> bottom
move rulebase security rules <rule-name> before <other-rule>
move rulebase security rules <rule-name> after <other-rule>

rename rulebase security rules <old-name> to <new-name>
copy rulebase security rules <source-name> to <new-name>
```

## NAT Policy

```
set rulebase nat rules <rule-name> from <zone-list>
set rulebase nat rules <rule-name> to <zone-list>
set rulebase nat rules <rule-name> source <address-list|any>
set rulebase nat rules <rule-name> destination <address-list|any>
set rulebase nat rules <rule-name> service <service|any>
set rulebase nat rules <rule-name> to-interface <interface|any>
set rulebase nat rules <rule-name> source-translation dynamic-ip-and-port interface-address interface <interface>
set rulebase nat rules <rule-name> source-translation dynamic-ip-and-port interface-address ip <ip>
set rulebase nat rules <rule-name> source-translation dynamic-ip-and-port translated-address <address-list>
set rulebase nat rules <rule-name> source-translation dynamic-ip translated-address <address-list>
set rulebase nat rules <rule-name> source-translation dynamic-ip fallback translated-address <address-list>
set rulebase nat rules <rule-name> source-translation dynamic-ip fallback interface-address interface <interface>
set rulebase nat rules <rule-name> source-translation static-ip translated-address <ip>
set rulebase nat rules <rule-name> source-translation static-ip bi-directional <yes|no>
set rulebase nat rules <rule-name> destination-translation translated-address <ip>
set rulebase nat rules <rule-name> destination-translation translated-port <port>
set rulebase nat rules <rule-name> active-active-device-binding <primary|both|0|1>
set rulebase nat rules <rule-name> nat-type <ipv4|nat64|nptv6>
set rulebase nat rules <rule-name> disabled <yes|no>
set rulebase nat rules <rule-name> description <text>
set rulebase nat rules <rule-name> tag <tag-list>

move rulebase nat rules <rule-name> top
move rulebase nat rules <rule-name> bottom
move rulebase nat rules <rule-name> before <other-rule>
move rulebase nat rules <rule-name> after <other-rule>
```

## Policy Based Forwarding (PBF)

```
set rulebase pbf rules <rule-name> from zone <zone-list>
set rulebase pbf rules <rule-name> from interface <interface-list>
set rulebase pbf rules <rule-name> source <address-list|any>
set rulebase pbf rules <rule-name> source-user <user-list|any>
set rulebase pbf rules <rule-name> destination <address-list|any>
set rulebase pbf rules <rule-name> application <app-list|any>
set rulebase pbf rules <rule-name> service <service-list|any>
set rulebase pbf rules <rule-name> action forward nexthop ip-address <ip>
set rulebase pbf rules <rule-name> action forward egress-interface <interface>
set rulebase pbf rules <rule-name> action forward monitor ip-address <ip>
set rulebase pbf rules <rule-name> action forward monitor disable-if-unreachable <yes|no>
set rulebase pbf rules <rule-name> action no-pbf
set rulebase pbf rules <rule-name> action discard
set rulebase pbf rules <rule-name> enforce-symmetric-return enabled <yes|no>
set rulebase pbf rules <rule-name> enforce-symmetric-return nexthop-address-list <ip-list>
set rulebase pbf rules <rule-name> disabled <yes|no>
set rulebase pbf rules <rule-name> schedule <schedule-name>
set rulebase pbf rules <rule-name> description <text>
set rulebase pbf rules <rule-name> tag <tag-list>
```

## Application Override

```
set rulebase application-override rules <rule-name> from <zone-list>
set rulebase application-override rules <rule-name> to <zone-list>
set rulebase application-override rules <rule-name> source <address-list|any>
set rulebase application-override rules <rule-name> destination <address-list|any>
set rulebase application-override rules <rule-name> port <port-number>
set rulebase application-override rules <rule-name> protocol <tcp|udp>
set rulebase application-override rules <rule-name> application <app-name>
set rulebase application-override rules <rule-name> disabled <yes|no>
set rulebase application-override rules <rule-name> negate-source <yes|no>
set rulebase application-override rules <rule-name> negate-destination <yes|no>
set rulebase application-override rules <rule-name> description <text>
set rulebase application-override rules <rule-name> tag <tag-list>
```

## Decryption Policy

```
set rulebase decryption rules <rule-name> from <zone-list>
set rulebase decryption rules <rule-name> to <zone-list>
set rulebase decryption rules <rule-name> source <address-list|any>
set rulebase decryption rules <rule-name> destination <address-list|any>
set rulebase decryption rules <rule-name> source-user <user-list|any>
set rulebase decryption rules <rule-name> category <url-category-list|any>
set rulebase decryption rules <rule-name> service <service-list|any>
set rulebase decryption rules <rule-name> action <decrypt|no-decrypt>
set rulebase decryption rules <rule-name> type ssl-forward-proxy
set rulebase decryption rules <rule-name> type ssh-proxy
set rulebase decryption rules <rule-name> type ssl-inbound-inspection certificate <cert-name>
set rulebase decryption rules <rule-name> profile <decryption-profile>
set rulebase decryption rules <rule-name> log-setting <log-profile>
set rulebase decryption rules <rule-name> log-success <yes|no>
set rulebase decryption rules <rule-name> log-fail <yes|no>
set rulebase decryption rules <rule-name> disabled <yes|no>
set rulebase decryption rules <rule-name> negate-source <yes|no>
set rulebase decryption rules <rule-name> negate-destination <yes|no>
set rulebase decryption rules <rule-name> description <text>
set rulebase decryption rules <rule-name> tag <tag-list>
set rulebase decryption rules <rule-name> source-hip <hip-profile-list>
set rulebase decryption rules <rule-name> destination-hip <hip-profile-list>
```

## Authentication Policy

```
set rulebase authentication rules <rule-name> from <zone-list>
set rulebase authentication rules <rule-name> to <zone-list>
set rulebase authentication rules <rule-name> source <address-list|any>
set rulebase authentication rules <rule-name> destination <address-list|any>
set rulebase authentication rules <rule-name> source-user <user-list|any>
set rulebase authentication rules <rule-name> source-hip <hip-profile-list>
set rulebase authentication rules <rule-name> destination-hip <hip-profile-list>
set rulebase authentication rules <rule-name> service <service-list|any>
set rulebase authentication rules <rule-name> category <url-category-list|any>
set rulebase authentication rules <rule-name> authentication-enforcement <enforcement-object>
set rulebase authentication rules <rule-name> log-setting <log-profile>
set rulebase authentication rules <rule-name> log-authentication-timeout <yes|no>
set rulebase authentication rules <rule-name> disabled <yes|no>
set rulebase authentication rules <rule-name> description <text>
set rulebase authentication rules <rule-name> tag <tag-list>
```

## DoS Protection Policy

```
set rulebase dos rules <rule-name> from zone <zone-list>
set rulebase dos rules <rule-name> from interface <interface-list>
set rulebase dos rules <rule-name> to zone <zone-list>
set rulebase dos rules <rule-name> to interface <interface-list>
set rulebase dos rules <rule-name> source <address-list|any>
set rulebase dos rules <rule-name> destination <address-list|any>
set rulebase dos rules <rule-name> service <service-list|any>
set rulebase dos rules <rule-name> action deny
set rulebase dos rules <rule-name> action allow
set rulebase dos rules <rule-name> action protect
set rulebase dos rules <rule-name> protection aggregate profile <dos-profile>
set rulebase dos rules <rule-name> protection classified profile <dos-profile>
set rulebase dos rules <rule-name> protection classified address source-ip-only
set rulebase dos rules <rule-name> protection classified address destination-ip-only
set rulebase dos rules <rule-name> protection classified address src-dest-ip-both
set rulebase dos rules <rule-name> schedule <schedule-name>
set rulebase dos rules <rule-name> disabled <yes|no>
set rulebase dos rules <rule-name> log-setting <log-profile>
set rulebase dos rules <rule-name> description <text>
set rulebase dos rules <rule-name> tag <tag-list>
```

## QoS Policy

```
set rulebase qos rules <rule-name> from <zone-list>
set rulebase qos rules <rule-name> to <zone-list>
set rulebase qos rules <rule-name> source <address-list|any>
set rulebase qos rules <rule-name> destination <address-list|any>
set rulebase qos rules <rule-name> source-user <user-list|any>
set rulebase qos rules <rule-name> application <app-list|any>
set rulebase qos rules <rule-name> service <service-list|any>
set rulebase qos rules <rule-name> category <url-category-list|any>
set rulebase qos rules <rule-name> action class <1-8>
set rulebase qos rules <rule-name> schedule <schedule-name>
set rulebase qos rules <rule-name> dscp-tos codepoint <af11|af12|...|ef|cs0..cs7>
set rulebase qos rules <rule-name> disabled <yes|no>
set rulebase qos rules <rule-name> description <text>
```

## SD-WAN Policy

```
set rulebase sdwan rules <rule-name> from <zone-list>
set rulebase sdwan rules <rule-name> to <zone-list>
set rulebase sdwan rules <rule-name> source <address-list|any>
set rulebase sdwan rules <rule-name> destination <address-list|any>
set rulebase sdwan rules <rule-name> source-user <user-list|any>
set rulebase sdwan rules <rule-name> application <app-list|any>
set rulebase sdwan rules <rule-name> service <service-list|any>
set rulebase sdwan rules <rule-name> path-quality-profile <profile-name>
set rulebase sdwan rules <rule-name> saas-quality-profile <profile-name>
set rulebase sdwan rules <rule-name> error-correction-profile <profile-name>
set rulebase sdwan rules <rule-name> traffic-distribution-profile <profile-name>
set rulebase sdwan rules <rule-name> disabled <yes|no>
set rulebase sdwan rules <rule-name> description <text>
```

## Tunnel Inspection Policy

```
set rulebase tunnel-inspect rules <rule-name> from <zone-list>
set rulebase tunnel-inspect rules <rule-name> to <zone-list>
set rulebase tunnel-inspect rules <rule-name> source <address-list|any>
set rulebase tunnel-inspect rules <rule-name> destination <address-list|any>
set rulebase tunnel-inspect rules <rule-name> tunnel-type <GRE|GTP|non-encrypted-VXLAN>
set rulebase tunnel-inspect rules <rule-name> action <inspect|no-inspect|drop>
set rulebase tunnel-inspect rules <rule-name> inspect-options <inspect-profile>
set rulebase tunnel-inspect rules <rule-name> disabled <yes|no>
set rulebase tunnel-inspect rules <rule-name> description <text>
```

## Address Objects

```
set address <name> ip-netmask <ip/mask>
set address <name> ip-range <start-ip>-<end-ip>
set address <name> fqdn <domain>
set address <name> ip-wildcard <ip/wildcard-mask>
set address <name> description <text>
set address <name> tag <tag-list>

set address-group <name> static <address-list>
set address-group <name> dynamic filter <tag-filter>
set address-group <name> description <text>
set address-group <name> tag <tag-list>
```

## Service Objects

```
set service <name> protocol tcp port <port-or-range>
set service <name> protocol tcp source-port <port-or-range>
set service <name> protocol udp port <port-or-range>
set service <name> protocol udp source-port <port-or-range>
set service <name> protocol sctp port <port-or-range>
set service <name> protocol sctp source-port <port-or-range>
set service <name> description <text>
set service <name> tag <tag-list>

set service-group <name> members <service-list>
set service-group <name> tag <tag-list>
```

## Custom Applications

```
set application <name> category <category>
set application <name> subcategory <subcategory>
set application <name> technology <technology>
set application <name> risk <1-5>
set application <name> default port <protocol/port>
set application <name> default ident-by-ip-protocol <protocol-number>
set application <name> default ident-by-icmp-type <type> code <code>
set application <name> signature <sig-name> and-condition <cond-name> or-condition <or-name> operator pattern-match context <context> pattern <pattern> qualifier <qualifier-name> value <value>
set application <name> signature <sig-name> scope <protocol-data-unit|session>
set application <name> signature <sig-name> order-free <yes|no>
set application <name> parent-app <parent-app-name>
set application <name> timeout <seconds>
set application <name> tcp-timeout <seconds>
set application <name> udp-timeout <seconds>
set application <name> description <text>
set application <name> tag <tag-list>

set application-group <name> members <app-list>

set application-filter <name> category <category-list>
set application-filter <name> subcategory <subcategory-list>
set application-filter <name> technology <technology-list>
set application-filter <name> risk <risk-list>
set application-filter <name> evasive <yes|no>
set application-filter <name> excessive-bandwidth-use <yes|no>
set application-filter <name> prone-to-misuse <yes|no>
set application-filter <name> is-saas <yes|no>
set application-filter <name> pervasive <yes|no>
set application-filter <name> used-by-malware <yes|no>
set application-filter <name> transfers-files <yes|no>
set application-filter <name> has-known-vulnerabilities <yes|no>
set application-filter <name> tunnels-other-apps <yes|no>
set application-filter <name> new-appid <yes|no>
```

## Security Profiles

```
# Antivirus Profile
set profiles virus <name> packet-capture <yes|no>
set profiles virus <name> decoder <decoder-name> action <default|allow|alert|drop|reset-client|reset-server|reset-both>
set profiles virus <name> decoder <decoder-name> wildfire-action <default|allow|alert|drop|reset-client|reset-server|reset-both>
set profiles virus <name> mlav-category <category> mlav-policy <disable|enable>

# Anti-Spyware Profile
set profiles spyware <name> botnet-domains lists <list-name> action <allow|alert|block|sinkhole>
set profiles spyware <name> botnet-domains lists <list-name> packet-capture <single-packet|extended-capture|disable>
set profiles spyware <name> botnet-domains sinkhole ipv4-address <ip>
set profiles spyware <name> botnet-domains sinkhole ipv6-address <ipv6>
set profiles spyware <name> botnet-domains threat-exception <threat-id>
set profiles spyware <name> rules <rule-name> severity <critical|high|medium|low|informational>
set profiles spyware <name> rules <rule-name> action <default|allow|alert|drop|reset-client|reset-server|reset-both|block-ip>
set profiles spyware <name> rules <rule-name> packet-capture <single-packet|extended-capture|disable>
set profiles spyware <name> rules <rule-name> category <category>
set profiles spyware <name> threat-exception <threat-id> action <default|allow|alert|drop|reset-client|reset-server|reset-both|block-ip>
set profiles spyware <name> cloud-inline-analysis <yes|no>
set profiles spyware <name> mica-engine-spyware-enabled <list-name> inline-policy-action <alert|allow|drop|reset-both>

# Vulnerability Protection Profile
set profiles vulnerability <name> rules <rule-name> severity <critical|high|medium|low|informational>
set profiles vulnerability <name> rules <rule-name> action <default|allow|alert|drop|reset-client|reset-server|reset-both|block-ip>
set profiles vulnerability <name> rules <rule-name> packet-capture <single-packet|extended-capture|disable>
set profiles vulnerability <name> rules <rule-name> vendor-id <vendor-id-list>
set profiles vulnerability <name> rules <rule-name> cve <cve-list>
set profiles vulnerability <name> rules <rule-name> category <category>
set profiles vulnerability <name> rules <rule-name> host <any|client|server>
set profiles vulnerability <name> threat-exception <threat-id> action <default|allow|alert|drop|reset-client|reset-server|reset-both|block-ip>
set profiles vulnerability <name> threat-exception <threat-id> exempt-ip <ip>
set profiles vulnerability <name> threat-exception <threat-id> time-attribute interval <seconds> threshold <num> track-by <source|destination|source-and-destination>

# URL Filtering Profile
set profiles url-filtering <name> credential-enforcement mode <disabled|ip-user|domain-credentials|group-mapping>
set profiles url-filtering <name> credential-enforcement log-severity <alert|critical|high|medium|low|informational|none>
set profiles url-filtering <name> credential-enforcement alert <url-category-list>
set profiles url-filtering <name> credential-enforcement allow <url-category-list>
set profiles url-filtering <name> credential-enforcement block <url-category-list>
set profiles url-filtering <name> credential-enforcement continue <url-category-list>
set profiles url-filtering <name> alert <url-category-list>
set profiles url-filtering <name> allow <url-category-list>
set profiles url-filtering <name> block <url-category-list>
set profiles url-filtering <name> continue <url-category-list>
set profiles url-filtering <name> override <url-category-list>
set profiles url-filtering <name> safe-search-enforcement <yes|no>
set profiles url-filtering <name> log-http-hdr-xff <yes|no>
set profiles url-filtering <name> log-http-hdr-user-agent <yes|no>
set profiles url-filtering <name> log-http-hdr-referer <yes|no>
set profiles url-filtering <name> log-container-page-only <yes|no>
set profiles url-filtering <name> mlav-category-exception <category>
set profiles url-filtering <name> http-header-insertion <name> type <entry> headers <header-name> header <header> value <value> log <yes|no>

# File Blocking Profile
set profiles file-blocking <name> rules <rule-name> application <app-list|any>
set profiles file-blocking <name> rules <rule-name> file-type <file-type-list|any>
set profiles file-blocking <name> rules <rule-name> direction <upload|download|both>
set profiles file-blocking <name> rules <rule-name> action <alert|block|continue>

# WildFire Analysis Profile
set profiles wildfire-analysis <name> rules <rule-name> application <app-list|any>
set profiles wildfire-analysis <name> rules <rule-name> file-type <file-type-list|any>
set profiles wildfire-analysis <name> rules <rule-name> direction <upload|download|both>
set profiles wildfire-analysis <name> rules <rule-name> analysis <public-cloud|private-cloud>

# Data Filtering Profile
set profiles data-filtering <name> rules <rule-name> data-object <object-name>
set profiles data-filtering <name> rules <rule-name> application <app-list|any>
set profiles data-filtering <name> rules <rule-name> file-type <file-type-list|any>
set profiles data-filtering <name> rules <rule-name> direction <upload|download|both>
set profiles data-filtering <name> rules <rule-name> alert-threshold <num>
set profiles data-filtering <name> rules <rule-name> block-threshold <num>
set profiles data-filtering <name> rules <rule-name> log-severity <alert|critical|high|medium|low|informational>

# Security Profile Group
set profile-group <name> virus <antivirus-profile>
set profile-group <name> spyware <antispyware-profile>
set profile-group <name> vulnerability <vulnerability-profile>
set profile-group <name> url-filtering <url-filtering-profile>
set profile-group <name> file-blocking <file-blocking-profile>
set profile-group <name> wildfire-analysis <wildfire-profile>
set profile-group <name> data-filtering <data-filtering-profile>
```

## Decryption Profiles

```
set profiles decryption <name> ssl-forward-proxy block-expired-certificate <yes|no>
set profiles decryption <name> ssl-forward-proxy block-untrusted-issuer <yes|no>
set profiles decryption <name> ssl-forward-proxy block-unknown-cert <yes|no>
set profiles decryption <name> ssl-forward-proxy block-timeout-cert <yes|no>
set profiles decryption <name> ssl-forward-proxy block-client-cert <yes|no>
set profiles decryption <name> ssl-forward-proxy block-unsupported-version <yes|no>
set profiles decryption <name> ssl-forward-proxy block-unsupported-cipher <yes|no>
set profiles decryption <name> ssl-forward-proxy restrict-cert-exts <yes|no>
set profiles decryption <name> ssl-forward-proxy auto-include-altname <yes|no>
set profiles decryption <name> ssl-forward-proxy strip-alpn <yes|no>
set profiles decryption <name> ssl-inbound-proxy block-unsupported-version <yes|no>
set profiles decryption <name> ssl-inbound-proxy block-unsupported-cipher <yes|no>
set profiles decryption <name> ssl-no-proxy block-expired-certificate <yes|no>
set profiles decryption <name> ssl-no-proxy block-untrusted-issuer <yes|no>
set profiles decryption <name> ssl-protocol-settings min-version <tls1-0|tls1-1|tls1-2|tls1-3>
set profiles decryption <name> ssl-protocol-settings max-version <tls1-0|tls1-1|tls1-2|tls1-3|max>
set profiles decryption <name> ssl-protocol-settings key-exchange-algorithm <RSA|DHE|ECDHE>
set profiles decryption <name> ssl-protocol-settings enc-algorithm <3DES|RC4|AES-128-CBC|AES-256-CBC|AES-128-GCM|AES-256-GCM|CHACHA20-POLY1305>
set profiles decryption <name> ssl-protocol-settings auth-algorithm <RSA|ECDSA|DSA>
```

## Zone Protection Profiles

```
set network profiles zone-protection-profile <name> flood tcp-syn enable <yes|no>
set network profiles zone-protection-profile <name> flood tcp-syn alert-rate <packets/sec>
set network profiles zone-protection-profile <name> flood tcp-syn activate-rate <packets/sec>
set network profiles zone-protection-profile <name> flood tcp-syn maximal-rate <packets/sec>
set network profiles zone-protection-profile <name> flood tcp-syn syn-cookies enable <yes|no>
set network profiles zone-protection-profile <name> flood tcp-syn syn-cookies alert-rate <packets/sec>
set network profiles zone-protection-profile <name> flood tcp-syn syn-cookies activate-rate <packets/sec>
set network profiles zone-protection-profile <name> flood tcp-syn syn-cookies maximal-rate <packets/sec>
set network profiles zone-protection-profile <name> flood icmp enable <yes|no>
set network profiles zone-protection-profile <name> flood icmp alert-rate <packets/sec>
set network profiles zone-protection-profile <name> flood icmp activate-rate <packets/sec>
set network profiles zone-protection-profile <name> flood icmp maximal-rate <packets/sec>
set network profiles zone-protection-profile <name> flood icmpv6 enable <yes|no>
set network profiles zone-protection-profile <name> flood udp enable <yes|no>
set network profiles zone-protection-profile <name> flood udp alert-rate <packets/sec>
set network profiles zone-protection-profile <name> flood udp activate-rate <packets/sec>
set network profiles zone-protection-profile <name> flood udp maximal-rate <packets/sec>
set network profiles zone-protection-profile <name> flood other-ip enable <yes|no>
set network profiles zone-protection-profile <name> scan <scan-type> action <allow|alert|block|block-ip> interval <seconds> threshold <events/interval>
set network profiles zone-protection-profile <name> discard-ip-spoof <yes|no>
set network profiles zone-protection-profile <name> discard-ip-frag <yes|no>
set network profiles zone-protection-profile <name> strict-ip-check <yes|no>
set network profiles zone-protection-profile <name> discard-overlapping-tcp-segment-mismatch <yes|no>
set network profiles zone-protection-profile <name> discard-unknown-option <yes|no>
set network profiles zone-protection-profile <name> discard-malformed-option <yes|no>
set network profiles zone-protection-profile <name> remove-tcp-timestamp <yes|no>
set network profiles zone-protection-profile <name> tcp-reject-non-syn <yes|no>
set network profiles zone-protection-profile <name> asymmetric-path <drop|bypass>
```

## DoS Protection Profiles

```
set profiles dos-protection <name> flood tcp-syn enable <yes|no>
set profiles dos-protection <name> flood tcp-syn alert-rate <rate>
set profiles dos-protection <name> flood tcp-syn activate-rate <rate>
set profiles dos-protection <name> flood tcp-syn maximal-rate <rate>
set profiles dos-protection <name> flood udp enable <yes|no>
set profiles dos-protection <name> flood icmp enable <yes|no>
set profiles dos-protection <name> flood icmpv6 enable <yes|no>
set profiles dos-protection <name> flood other enable <yes|no>
set profiles dos-protection <name> resource sessions enabled <yes|no>
set profiles dos-protection <name> resource sessions max-concurrent-limit <num>
```

## IKE / IPSec VPN

```
# IKE Crypto Profile
set network ike crypto-profiles ike-crypto-profiles <name> dh-group <group1|group2|group5|group14|group19|group20>
set network ike crypto-profiles ike-crypto-profiles <name> encryption <aes-128-cbc|aes-192-cbc|aes-256-cbc|aes-128-gcm|aes-256-gcm|3des>
set network ike crypto-profiles ike-crypto-profiles <name> hash <md5|sha1|sha256|sha384|sha512>
set network ike crypto-profiles ike-crypto-profiles <name> lifetime hours <hours>
set network ike crypto-profiles ike-crypto-profiles <name> authentication-multiple <num>

# IPSec Crypto Profile
set network ike crypto-profiles ipsec-crypto-profiles <name> esp encryption <aes-128-cbc|aes-192-cbc|aes-256-cbc|aes-128-gcm|aes-256-gcm|3des|des|null>
set network ike crypto-profiles ipsec-crypto-profiles <name> esp authentication <md5|sha1|sha256|sha384|sha512|none>
set network ike crypto-profiles ipsec-crypto-profiles <name> ah authentication <md5|sha1|sha256|sha384|sha512>
set network ike crypto-profiles ipsec-crypto-profiles <name> dh-group <group1|group2|group5|group14|group19|group20|no-pfs>
set network ike crypto-profiles ipsec-crypto-profiles <name> lifetime hours <hours>
set network ike crypto-profiles ipsec-crypto-profiles <name> lifesize kb <kilobytes>
set network ike crypto-profiles ipsec-crypto-profiles <name> lifesize mb <megabytes>
set network ike crypto-profiles ipsec-crypto-profiles <name> lifesize gb <gigabytes>
set network ike crypto-profiles ipsec-crypto-profiles <name> lifesize tb <terabytes>

# IKE Gateway
set network ike gateway <gw-name> authentication pre-shared-key key <key>
set network ike gateway <gw-name> authentication certificate local-certificate <cert-name>
set network ike gateway <gw-name> authentication certificate certificate-profile <profile>
set network ike gateway <gw-name> protocol ikev1 dpd enable <yes|no>
set network ike gateway <gw-name> protocol ikev1 dpd interval <seconds>
set network ike gateway <gw-name> protocol ikev1 dpd retry <count>
set network ike gateway <gw-name> protocol ikev1 ike-crypto-profile <profile>
set network ike gateway <gw-name> protocol ikev1 exchange-mode <main|aggressive|auto>
set network ike gateway <gw-name> protocol ikev2 dpd enable <yes|no>
set network ike gateway <gw-name> protocol ikev2 ike-crypto-profile <profile>
set network ike gateway <gw-name> protocol ikev2 require-cookie <yes|no>
set network ike gateway <gw-name> protocol version <ikev1|ikev2|ikev2-preferred>
set network ike gateway <gw-name> local-address interface <interface>
set network ike gateway <gw-name> local-address ip <ip>
set network ike gateway <gw-name> peer-address ip <ip>
set network ike gateway <gw-name> peer-address dynamic
set network ike gateway <gw-name> peer-address fqdn <fqdn>
set network ike gateway <gw-name> local-id type <ipaddr|fqdn|ufqdn|keyid> id <value>
set network ike gateway <gw-name> peer-id type <ipaddr|fqdn|ufqdn|keyid> id <value>
set network ike gateway <gw-name> protocol-common nat-traversal enable <yes|no>
set network ike gateway <gw-name> protocol-common fragmentation enable <yes|no>
set network ike gateway <gw-name> disabled <yes|no>

# IPSec Tunnel
set network tunnel ipsec <tunnel-name> auto-key ike-gateway <gw-name>
set network tunnel ipsec <tunnel-name> auto-key ipsec-crypto-profile <profile>
set network tunnel ipsec <tunnel-name> auto-key proxy-id <proxy-id-name> local <ip/mask> remote <ip/mask> protocol any
set network tunnel ipsec <tunnel-name> auto-key proxy-id <proxy-id-name> local <ip/mask> remote <ip/mask> protocol number <num>
set network tunnel ipsec <tunnel-name> auto-key proxy-id <proxy-id-name> local <ip/mask> remote <ip/mask> protocol tcp local-port <port> remote-port <port>
set network tunnel ipsec <tunnel-name> auto-key proxy-id <proxy-id-name> local <ip/mask> remote <ip/mask> protocol udp local-port <port> remote-port <port>
set network tunnel ipsec <tunnel-name> tunnel-interface <tunnel.X>
set network tunnel ipsec <tunnel-name> anti-replay <yes|no>
set network tunnel ipsec <tunnel-name> copy-tos <yes|no>
set network tunnel ipsec <tunnel-name> tunnel-monitor enable <yes|no>
set network tunnel ipsec <tunnel-name> tunnel-monitor destination-ip <ip>
set network tunnel ipsec <tunnel-name> tunnel-monitor proxy-id <proxy-id>
set network tunnel ipsec <tunnel-name> disabled <yes|no>

# GlobalProtect IPSec
set network tunnel global-protect-gateway <gw-name> ipsec enable <yes|no>
set network tunnel global-protect-satellite <sat-name> ipsec enable <yes|no>
```

## DHCP

```
# DHCP Server
set network dhcp interface <interface> server option lease timeout <seconds>
set network dhcp interface <interface> server option gateway <ip>
set network dhcp interface <interface> server option subnet-mask <mask>
set network dhcp interface <interface> server option dns primary <ip>
set network dhcp interface <interface> server option dns secondary <ip>
set network dhcp interface <interface> server option ntp primary <ip>
set network dhcp interface <interface> server option domain <domain>
set network dhcp interface <interface> server option wins primary <ip>
set network dhcp interface <interface> server ip-pool <start-ip>-<end-ip>
set network dhcp interface <interface> server reserved <mac-address> ip <ip> description <text>
set network dhcp interface <interface> server mode <enabled|disabled|auto>
set network dhcp interface <interface> server probe-ip <yes|no>

# DHCP Relay
set network dhcp interface <interface> relay ip server <ip-list>
set network dhcp interface <interface> relay ipv6 server <server-list>
```

## DNS Proxy

```
set network dns-proxy <name> interface <interface-list>
set network dns-proxy <name> enabled <yes|no>
set network dns-proxy <name> default primary <ip>
set network dns-proxy <name> default secondary <ip>
set network dns-proxy <name> cache enabled <yes|no>
set network dns-proxy <name> cache max-ttl entries <seconds>
set network dns-proxy <name> static-entries <name> domain <domain> address <ip-list>
set network dns-proxy <name> domain-servers <name> domain-name <domain-list> primary <ip> secondary <ip>
```

## Log Forwarding / Syslog / SNMP

```
# Log Forwarding Profile
set shared log-settings profiles <profile-name> match-list <entry-name> log-type <traffic|threat|url|data|wildfire|tunnel|auth|decryption|sctp|gtp>
set shared log-settings profiles <profile-name> match-list <entry-name> filter <filter-string>
set shared log-settings profiles <profile-name> match-list <entry-name> send-syslog <syslog-server-profile>
set shared log-settings profiles <profile-name> match-list <entry-name> send-email <email-server-profile>
set shared log-settings profiles <profile-name> match-list <entry-name> send-snmptrap <snmp-server-profile>
set shared log-settings profiles <profile-name> match-list <entry-name> send-http <http-server-profile>
set shared log-settings profiles <profile-name> match-list <entry-name> actions <action-name> type tagging target <source-address|destination-address> action <add-tag|remove-tag> tags <tag-list>
set shared log-settings profiles <profile-name> match-list <entry-name> actions <action-name> type integration action <Azure-Security-Center-Integration>
set shared log-settings profiles <profile-name> enhanced-application-logging <yes|no>

# Syslog Server Profile
set shared log-settings syslog <profile-name> server <server-name> server <ip> port <port> transport <UDP|TCP|SSL> format <BSD|IETF> facility <log_user|...>

# Email Server Profile
set shared log-settings email <profile-name> server <server-name> display-name <name> from <email> to <email> gateway <smtp-server>

# SNMP Trap Server Profile
set shared log-settings snmptrap <profile-name> version <v2c|v3> server <server-name> manager <ip> community <string>

# HTTP Server Profile
set shared log-settings http <profile-name> server <server-name> address <ip-or-hostname> port <port> protocol <HTTP|HTTPS> http-method <GET|PUT|POST|DELETE>
set shared log-settings http <profile-name> server <server-name> tls-version <1.0|1.1|1.2>
set shared log-settings http <profile-name> server <server-name> certificate-profile <profile>
set shared log-settings http <profile-name> tag-registration <yes|no>
set shared log-settings http <profile-name> config-name <name> uri-format <uri>
set shared log-settings http <profile-name> config-name <name> payload <payload>

# System Log Settings
set deviceconfig setting logging logging-service-forwarding enable <yes|no>
```

## User-ID Configuration

```
# User-ID Agent
set user-id-agent <name> host <ip>
set user-id-agent <name> port <port>
set user-id-agent <name> ldap-proxy <yes|no>
set user-id-agent <name> ntlm <yes|no>
set user-id-agent <name> disabled <yes|no>
set user-id-agent <name> secret <secret>

# Server Monitoring
set user-id-collector setting server-monitor <name> host <ip>
set user-id-collector setting server-monitor <name> type <microsoft-active-directory|microsoft-exchange|syslog-sender|novell-edirectory>
set user-id-collector setting server-monitor <name> active-directory domain <domain>
set user-id-collector setting server-monitor <name> active-directory host <ip>
set user-id-collector setting server-monitor <name> enabled <yes|no>

# Group Mapping
set user-id-collector group-mapping <name> server-profile <ldap-profile>
set user-id-collector group-mapping <name> group-include-list <group-dn-list>
set user-id-collector group-mapping <name> enabled <yes|no>
set user-id-collector group-mapping <name> update-interval <seconds>

# Redistribution
set user-id-collector setting redistribution <name> host <ip>
set user-id-collector setting redistribution <name> port <port>
set user-id-collector setting redistribution <name> collectorname <name>
set user-id-collector setting redistribution <name> secret <secret>

# Captive Portal
set user-id-collector setting captive-portal mode <transparent|redirect|redirect-with-ntml>
set user-id-collector setting captive-portal idle-timer <minutes>
set user-id-collector setting captive-portal timer <minutes>
set user-id-collector setting captive-portal ssl-tls-service-profile <profile>
set user-id-collector setting captive-portal authentication-profile <profile>
```

## LDAP / RADIUS / Kerberos / TACACS / SAML Profiles

```
# LDAP Profile
set shared server-profile ldap <name> server <server-name> address <ip> port <port>
set shared server-profile ldap <name> ldap-type <active-directory|e-directory|sun|other>
set shared server-profile ldap <name> base <base-dn>
set shared server-profile ldap <name> bind-dn <bind-dn>
set shared server-profile ldap <name> bind-password <password>
set shared server-profile ldap <name> ssl <yes|no>
set shared server-profile ldap <name> bind-timelimit <seconds>
set shared server-profile ldap <name> timelimit <seconds>
set shared server-profile ldap <name> retry-interval <seconds>

# RADIUS Profile
set shared server-profile radius <name> server <server-name> ip-address <ip> port <port> secret <secret>
set shared server-profile radius <name> timeout <seconds>
set shared server-profile radius <name> retries <num>
set shared server-profile radius <name> protocol chap
set shared server-profile radius <name> protocol pap
set shared server-profile radius <name> protocol peap-mschapv2
set shared server-profile radius <name> protocol peap-with-gtc
set shared server-profile radius <name> protocol eap-ttls-with-pap

# Kerberos Profile
set shared server-profile kerberos <name> server <server-name> host <ip> port <port>
set shared server-profile kerberos <name> realm <realm>

# TACACS+ Profile
set shared server-profile tacplus <name> server <server-name> address <ip> port <port> secret <secret>
set shared server-profile tacplus <name> timeout <seconds>
set shared server-profile tacplus <name> use-single-connection <yes|no>
set shared server-profile tacplus <name> protocol chap
set shared server-profile tacplus <name> protocol pap

# SAML IdP Profile
set shared server-profile saml-idp <name> entity-id <id>
set shared server-profile saml-idp <name> certificate <cert-name>
set shared server-profile saml-idp <name> sso-url <url>
set shared server-profile saml-idp <name> sso-bindings <post|redirect>
set shared server-profile saml-idp <name> slo-url <url>
set shared server-profile saml-idp <name> slo-bindings <post|redirect>
set shared server-profile saml-idp <name> validate-idp-certificate <yes|no>
set shared server-profile saml-idp <name> want-auth-requests-signed <yes|no>
set shared server-profile saml-idp <name> max-clock-skew <seconds>

# Authentication Profile
set shared authentication-profile <name> type <ldap|radius|kerberos|tacplus|saml-idp|local-database|cloud>
set shared authentication-profile <name> server-profile <server-profile-name>
set shared authentication-profile <name> allow-list <user-or-group-list>
set shared authentication-profile <name> lockout failed-attempts <num>
set shared authentication-profile <name> lockout lockout-time <minutes>
set shared authentication-profile <name> multi-factor-auth mfa-enable <yes|no>
set shared authentication-profile <name> multi-factor-auth factors <factor-list>
set shared authentication-profile <name> username-modifier <value>
set shared authentication-profile <name> user-domain <domain>

# Authentication Sequence
set shared authentication-sequence <name> authentication-profiles <profile-list>
set shared authentication-sequence <name> use-domain-find-profile <yes|no>
```

## GlobalProtect Configuration

```
# GlobalProtect Portal
set network global-protect global-protect-portal <portal-name> portal-config <config-name> client-config <config-name>
set network global-protect global-protect-portal <portal-name> portal-config <config-name> client-config <config-name> gateways external <gw-entry> ip <ip-or-fqdn>
set network global-protect global-protect-portal <portal-name> portal-config <config-name> client-config <config-name> gateways external <gw-entry> priority <num>
set network global-protect global-protect-portal <portal-name> portal-config <config-name> client-config <config-name> authentication-override accept-cookie <yes|no>
set network global-protect global-protect-portal <portal-name> portal-config <config-name> client-config <config-name> authentication-override cookie-lifetime hours <hours>
set network global-protect global-protect-portal <portal-name> ssl-tls-service-profile <profile>
set network global-protect global-protect-portal <portal-name> authentication-profile <profile>

# GlobalProtect Gateway
set network global-protect global-protect-gateway <gw-name> remote-user-tunnel tunnel-mode <yes|no>
set network global-protect global-protect-gateway <gw-name> remote-user-tunnel tunnel-mode ip-pool <ip-pool-list>
set network global-protect global-protect-gateway <gw-name> remote-user-tunnel tunnel-mode access-route <ip/mask>
set network global-protect global-protect-gateway <gw-name> remote-user-tunnel tunnel-mode dns-server primary <ip>
set network global-protect global-protect-gateway <gw-name> remote-user-tunnel tunnel-mode dns-server secondary <ip>
set network global-protect global-protect-gateway <gw-name> remote-user-tunnel tunnel-mode dns-suffix <suffix>
set network global-protect global-protect-gateway <gw-name> remote-user-tunnel tunnel-mode split-tunneling include-applications <app-list>
set network global-protect global-protect-gateway <gw-name> remote-user-tunnel tunnel-mode split-tunneling exclude-applications <app-list>
set network global-protect global-protect-gateway <gw-name> remote-user-tunnel tunnel-mode split-tunneling include-domains <domain-list>
set network global-protect global-protect-gateway <gw-name> remote-user-tunnel tunnel-mode split-tunneling exclude-domains <domain-list>
set network global-protect global-protect-gateway <gw-name> remote-user-tunnel tunnel-mode no-direct-access-to-local-network <yes|no>
set network global-protect global-protect-gateway <gw-name> ssl-tls-service-profile <profile>
set network global-protect global-protect-gateway <gw-name> authentication-profile <profile>
set network global-protect global-protect-gateway <gw-name> client-auth <name> os <Any|Windows|Mac|Linux|iOS|Android|ChromeOS>
set network global-protect global-protect-gateway <gw-name> client-auth <name> authentication-profile <profile>
set network global-protect global-protect-gateway <gw-name> max-user <num>
set network global-protect global-protect-gateway <gw-name> tunnel-interface <tunnel.X>

# HIP Objects & Profiles
set profiles hip-objects <name> host-info criteria os-type contains <Windows|Mac|Linux>
set profiles hip-objects <name> host-info criteria domain contains <domain>
set profiles hip-objects <name> anti-malware criteria is-installed <yes|no>
set profiles hip-objects <name> anti-malware criteria real-time-protection <yes>
set profiles hip-objects <name> anti-malware criteria virdef-version within days <num>
set profiles hip-objects <name> disk-backup criteria is-installed <yes|no>
set profiles hip-objects <name> disk-encryption criteria is-installed <yes|no>
set profiles hip-objects <name> disk-encryption criteria encrypted-locations <location-list>
set profiles hip-objects <name> firewall criteria is-installed <yes|no>
set profiles hip-objects <name> firewall criteria is-enabled <yes|no>
set profiles hip-objects <name> patch-management criteria is-installed <yes|no>
set profiles hip-objects <name> patch-management criteria is-enabled <yes|no>
set profiles hip-objects <name> patch-management criteria missing-patches severity <num>
set profiles hip-objects <name> custom-checks process-list <process-name> running <yes|no>
set profiles hip-objects <name> custom-checks registry-key <key-path>

set profiles hip-profiles <name> match <match-expression>
```

## Virtual Wire

```
set network virtual-wire <name> interface1 <interface>
set network virtual-wire <name> interface2 <interface>
set network virtual-wire <name> tag-allowed <vlan-range>
set network virtual-wire <name> multicast-firewalling enable <yes|no>
set network virtual-wire <name> link-state-pass-through <yes|no>
```

## VLAN

```
set network vlan <name> interface <interface-list>
set network vlan <name> virtual-interface interface vlan.<num>
```

## Tags

```
set tag <name> color <color>
set tag <name> comments <text>
```

## Schedules

```
set schedule <name> type recurring daily <time-range-list>
set schedule <name> type recurring weekly <day> <time-range-list>
set schedule <name> type non-recurring <start-datetime> <end-datetime>
```

## External Dynamic Lists (EDL)

```
set external-list <name> type ip url <url>
set external-list <name> type ip recurring five-minute
set external-list <name> type ip recurring hourly
set external-list <name> type ip recurring daily at <HH:MM>
set external-list <name> type ip recurring weekly day-of-week <day> at <HH:MM>
set external-list <name> type ip recurring monthly day-of-month <day> at <HH:MM>
set external-list <name> type ip certificate-profile <profile>
set external-list <name> type ip description <text>
set external-list <name> type ip exception-list <ip-list>
set external-list <name> type domain url <url>
set external-list <name> type domain recurring <interval>
set external-list <name> type url url <url>
set external-list <name> type url recurring <interval>
set external-list <name> type predefined-ip url <url>
set external-list <name> type predefined-url url <url>
```

## QoS Configuration

```
set network qos profile <name> class <1-8> priority <real-time|high|medium|low>
set network qos profile <name> class <1-8> cir <kbps>
set network qos profile <name> class <1-8> cbr <kbps>
set network qos profile <name> aggregate-bandwidth egress-max <mbps>
set network qos profile <name> aggregate-bandwidth egress-guaranteed <mbps>
set network qos interface <interface> regular-traffic groups <name> members <subinterface-list> qos-profile <profile>
set network qos interface <interface> tunnel-traffic groups <name> members <tunnel-list> qos-profile <profile>
set network qos interface <interface> clear-text-traffic qos-profile <profile>
set network qos interface <interface> enabled <yes|no>
```

## SSL/TLS Service Profiles

```
set shared ssl-tls-service-profile <name> certificate <cert-name>
set shared ssl-tls-service-profile <name> min-version <tls1-0|tls1-1|tls1-2>
set shared ssl-tls-service-profile <name> max-version <tls1-0|tls1-1|tls1-2|tls1-3|max>
set shared ssl-tls-service-profile <name> protocol-settings enc-algo-3des <yes|no>
set shared ssl-tls-service-profile <name> protocol-settings enc-algo-aes-128-cbc <yes|no>
set shared ssl-tls-service-profile <name> protocol-settings enc-algo-aes-256-cbc <yes|no>
set shared ssl-tls-service-profile <name> protocol-settings enc-algo-aes-128-gcm <yes|no>
set shared ssl-tls-service-profile <name> protocol-settings enc-algo-aes-256-gcm <yes|no>
set shared ssl-tls-service-profile <name> protocol-settings enc-algo-rc4 <yes|no>
set shared ssl-tls-service-profile <name> protocol-settings auth-algo-sha1 <yes|no>
set shared ssl-tls-service-profile <name> protocol-settings auth-algo-sha256 <yes|no>
set shared ssl-tls-service-profile <name> protocol-settings auth-algo-sha384 <yes|no>
set shared ssl-tls-service-profile <name> protocol-settings keyxchg-algo-dhe <yes|no>
set shared ssl-tls-service-profile <name> protocol-settings keyxchg-algo-ecdhe <yes|no>
set shared ssl-tls-service-profile <name> protocol-settings keyxchg-algo-rsa <yes|no>

# Certificate Profile
set shared certificate-profile <name> CA <ca-cert-name>
set shared certificate-profile <name> use-crl <yes|no>
set shared certificate-profile <name> use-ocsp <yes|no>
set shared certificate-profile <name> crl-receive-timeout <seconds>
set shared certificate-profile <name> ocsp-receive-timeout <seconds>
set shared certificate-profile <name> cert-status-timeout <seconds>
set shared certificate-profile <name> block-unknown-cert <yes|no>
set shared certificate-profile <name> block-certificate-timeout <yes|no>
set shared certificate-profile <name> block-unauthenticated-cert <yes|no>
set shared certificate-profile <name> block-expired-cert <yes|no>
set shared certificate-profile <name> username-field <subject|subject-alt>
set shared certificate-profile <name> domain <domain>
```

## High Availability Configuration

```
# HA General
set deviceconfig high-availability enabled <yes|no>
set deviceconfig high-availability group group-id <id>
set deviceconfig high-availability group description <text>
set deviceconfig high-availability group mode active-passive
set deviceconfig high-availability group mode active-active
set deviceconfig high-availability group peer-ip <ip>
set deviceconfig high-availability group peer-ip-backup <ip>
set deviceconfig high-availability group election-option device-priority <0-255>
set deviceconfig high-availability group election-option preemptive <yes|no>
set deviceconfig high-availability group election-option heartbeat-backup <yes|no>
set deviceconfig high-availability group election-option timers recommended
set deviceconfig high-availability group election-option timers aggressive
set deviceconfig high-availability group election-option timers advanced promotion-hold-time <ms>
set deviceconfig high-availability group election-option timers advanced hello-interval <ms>
set deviceconfig high-availability group election-option timers advanced heartbeat-interval <ms>
set deviceconfig high-availability group election-option timers advanced preemption-hold-time <ms>
set deviceconfig high-availability group election-option timers advanced monitor-fail-hold-up-time <ms>
set deviceconfig high-availability group election-option timers advanced additional-master-hold-up-time <ms>

# HA Interfaces
set deviceconfig high-availability interface ha1 port <mgmt|ethernet1/X>
set deviceconfig high-availability interface ha1 ip-address <ip>
set deviceconfig high-availability interface ha1 netmask <mask>
set deviceconfig high-availability interface ha1 gateway <ip>
set deviceconfig high-availability interface ha1 encryption enabled <yes|no>
set deviceconfig high-availability interface ha1 monitor-hold-time <ms>
set deviceconfig high-availability interface ha1-backup port <mgmt|ethernet1/X>
set deviceconfig high-availability interface ha1-backup ip-address <ip>
set deviceconfig high-availability interface ha1-backup netmask <mask>
set deviceconfig high-availability interface ha1-backup gateway <ip>
set deviceconfig high-availability interface ha2 port <ethernet1/X>
set deviceconfig high-availability interface ha2 ip-address <ip>
set deviceconfig high-availability interface ha2 netmask <mask>
set deviceconfig high-availability interface ha2 gateway <ip>
set deviceconfig high-availability interface ha2 transport <ethernet|ip|udp>
set deviceconfig high-availability interface ha2-backup port <ethernet1/X>
set deviceconfig high-availability interface ha2-backup ip-address <ip>
set deviceconfig high-availability interface ha2-backup netmask <mask>
set deviceconfig high-availability interface ha3 port <ethernet1/X>

# HA Link Monitoring
set deviceconfig high-availability group monitoring link-monitoring enabled <yes|no>
set deviceconfig high-availability group monitoring link-monitoring failure-condition <any|all>
set deviceconfig high-availability group monitoring link-monitoring link-group <group-name> enabled <yes|no>
set deviceconfig high-availability group monitoring link-monitoring link-group <group-name> failure-condition <any|all>
set deviceconfig high-availability group monitoring link-monitoring link-group <group-name> interface <interface-list>

# HA Path Monitoring
set deviceconfig high-availability group monitoring path-monitoring enabled <yes|no>
set deviceconfig high-availability group monitoring path-monitoring failure-condition <any|all>
set deviceconfig high-availability group monitoring path-monitoring path-group <group-name> enabled <yes|no>
set deviceconfig high-availability group monitoring path-monitoring path-group <group-name> failure-condition <any|all>
set deviceconfig high-availability group monitoring path-monitoring path-group <group-name> ping-interval <seconds>
set deviceconfig high-availability group monitoring path-monitoring path-group <group-name> ping-count <count>
set deviceconfig high-availability group monitoring path-monitoring path-group <group-name> destination-ip-group <name> <ip>

# Active/Active Configuration
set deviceconfig high-availability group active-active-device-id <0|1>
set deviceconfig high-availability group active-active tentative-hold-time <seconds>
set deviceconfig high-availability group active-active network-configuration sync virtual-router <yes|no>
set deviceconfig high-availability group active-active network-configuration sync qos <yes|no>
```

## Panorama Configuration (On Device)

```
set deviceconfig system panorama-server <ip-or-fqdn>
set deviceconfig system panorama-server-2 <ip-or-fqdn>
```

## VSYS Configuration

```
set vsys <vsys-name> display-name <name>
set vsys <vsys-name> import network interface <interface-list>
set vsys <vsys-name> import network virtual-router <vr-list>
set vsys <vsys-name> import network vlan <vlan-list>
set vsys <vsys-name> import network virtual-wire <vwire-list>
set vsys <vsys-name> import resource max-sessions <num>
set vsys <vsys-name> import resource max-security-rules <num>
set vsys <vsys-name> import resource max-nat-rules <num>
set vsys <vsys-name> import resource max-ssl-decryption-rules <num>
set vsys <vsys-name> import resource max-qos-rules <num>
set vsys <vsys-name> import resource max-application-override-rules <num>
set vsys <vsys-name> import resource max-pbf-rules <num>
set vsys <vsys-name> import resource max-cp-rules <num>
set vsys <vsys-name> import resource max-dos-rules <num>
set vsys <vsys-name> import resource max-site-to-site-vpn-tunnels <num>
set vsys <vsys-name> import resource max-concurrent-ssl-vpn-tunnels <num>
set vsys <vsys-name> zone <zone-name> network layer3 <interface-list>
```

## Dynamic Updates Schedule

```
set deviceconfig system update-schedule threats recurring daily at <HH:MM>
set deviceconfig system update-schedule threats recurring daily action <download-only|download-and-install>
set deviceconfig system update-schedule threats recurring hourly at <minutes-past>
set deviceconfig system update-schedule threats recurring hourly action <download-only|download-and-install>
set deviceconfig system update-schedule threats threshold <hours>
set deviceconfig system update-schedule anti-virus recurring daily at <HH:MM>
set deviceconfig system update-schedule anti-virus recurring daily action <download-only|download-and-install>
set deviceconfig system update-schedule anti-virus recurring hourly at <minutes-past>
set deviceconfig system update-schedule wildfire recurring every-min action <download-and-install>
set deviceconfig system update-schedule wildfire recurring every-15-mins action <download-and-install>
set deviceconfig system update-schedule wildfire recurring every-30-mins action <download-and-install>
set deviceconfig system update-schedule wildfire recurring every-hour action <download-and-install>
set deviceconfig system update-schedule global-protect-clientless-vpn recurring daily at <HH:MM>
set deviceconfig system update-schedule global-protect-datafile recurring daily at <HH:MM>
```

---

# 9. COMMIT & VALIDATION

```
commit
commit description <description>
commit force
commit partial admin <admin-name>
commit partial policy-and-objects excluded
commit partial device-and-network excluded
commit partial shared-object excluded
commit partial no-template
commit partial no-template-stack
commit partial no-log-collector
commit partial no-log-collector-group
commit partial no-wildfire-appliance
commit partial no-wildfire-appliance-cluster

validate
validate full

commit-all
commit-all shared-policy device-group <dg-name>
commit-all template template-name <template-name>
commit-all template-stack template-stack-name <stack-name>
commit-all log-collector-config log-collector-group <group-name>
commit-all wildfire-appliance-config wildfire-appliance-cluster <cluster-name>

revert config
```

---

# 10. CONFIGURATION MANAGEMENT

## Save / Load / Export / Import

```
save config to <filename>
save config to running-config.xml

load config from <filename>
load config last-saved
load config partial from <filename> from-xpath <xpath> to-xpath <xpath> mode <merge|replace>

export configuration
export configuration from running-config.xml to <filename>
export device-state
export tech-support

import configuration from <filename>
import certificate name <cert-name> format <pem|pkcs12> certificate-file <path>
import named-snapshot from <filename>

delete config saved <filename>
```

## Named Snapshots

```
save config to <snapshot-name>
load config from <snapshot-name>
delete config saved <snapshot-name>

request config-snapshot create <name>
request config-snapshot delete <name>
request config-snapshot revert <name>
```

## XML API (from CLI context)

```
set cli config-output-format set
set cli config-output-format xml
set cli config-output-format json
set cli pager on
set cli pager off
set cli terminal width <columns>
set cli terminal height <rows>
set cli scripting-mode on
set cli scripting-mode off
set cli confirmation-prompt on
set cli confirmation-prompt off
```

## Configuration Display

```
show config running
show config running xpath <xpath>
show config candidate
show config candidate xpath <xpath>
show config saved <filename>
show config diff running candidate
show config audit info
show config push-scope
```

---

# 11. PANORAMA-SPECIFIC COMMANDS

## Device Group Management

```
set device-group <dg-name> devices <serial>
set device-group <dg-name> parent-dg <parent-name>
set device-group <dg-name> reference-templates <template-list>
set device-group <dg-name> pre-rulebase security rules <rule-name> ...
set device-group <dg-name> post-rulebase security rules <rule-name> ...
set device-group <dg-name> pre-rulebase nat rules <rule-name> ...
set device-group <dg-name> post-rulebase nat rules <rule-name> ...
set device-group <dg-name> pre-rulebase decryption rules <rule-name> ...
set device-group <dg-name> post-rulebase decryption rules <rule-name> ...
set device-group <dg-name> address <name> ip-netmask <ip/mask>
set device-group <dg-name> address-group <name> static <address-list>
set device-group <dg-name> service <name> protocol tcp port <port>
set device-group <dg-name> service-group <name> members <service-list>
set device-group <dg-name> profiles ...
set device-group <dg-name> profile-group ...
set device-group <dg-name> external-list ...
set device-group <dg-name> application ...
set device-group <dg-name> application-group ...
set device-group <dg-name> tag ...
set device-group <dg-name> log-settings ...
```

## Template / Template Stack

```
set template <name> config ...
set template <name> variable <var-name> type <ip-netmask|ip-range|fqdn|interface|group-id|device-priority|device-id|as-number> default <value>
set template <name> settings default-vsys <vsys>

set template-stack <name> templates <template-list>
set template-stack <name> devices <serial-list>
set template-stack <name> variable <var-name> type <type> value <value>
```

## Panorama Operations

```
show devices connected
show devices all
show devicegroups
show templates

request push all device-group <dg-name>
request push all template <template-name>
request push all template-stack <stack-name>

request batch software download devices <serial-list> version <version>
request batch software install devices <serial-list> version <version>
request batch content download devices <serial-list> version <latest>
request batch content install devices <serial-list> version <latest>
```

## Log Collector

```
set log-collector <name> interface management ip-address <ip>
set log-collector-group <name> log-collector <collector-list>
set log-collector-group <name> log-lifetime traffic <days>
set log-collector-group <name> log-lifetime threat <days>
set log-collector-group <name> log-lifetime config <days>
set log-collector-group <name> log-lifetime system <days>
set log-collector-group <name> max-log-rate <logs/sec>
```

---

# 12. LESS / TAIL / GREP UTILITIES

```
less mp-log <logfile>
less dp-log <logfile>

tail follow yes mp-log <logfile>
tail follow yes dp-log <logfile>
tail lines <num> mp-log <logfile>
tail lines <num> dp-log <logfile>

grep pattern <regex> mp-log <logfile>
grep pattern <regex> dp-log <logfile>
grep count <yes> pattern <regex> mp-log <logfile>
grep exact-match <yes> pattern <regex> mp-log <logfile>

# Common log files
# mp-log: authd.log, configd.log, devsrvr.log, mgmtsrvr.log, pan_task.log, sslvpn-access.log, useridd.log
# dp-log: pan_packet_diag.log, pan_task.log
```

---

# 13. OPERATIONAL SET COMMANDS

```
set cli config-output-format <set|xml|json>
set cli pager <on|off>
set cli terminal width <columns>
set cli terminal height <rows>
set cli scripting-mode <on|off>
set cli confirmation-prompt <on|off>
set system setting target-vsys <vsys>
set system setting target-vsys none
```

---

# NOTES

- Replace all `<angle-bracket>` values with your actual values
- Pipe `|` within angle brackets indicates choices (e.g., `<yes|no>`)
- Commands vary by PAN-OS version; some may not be available on all versions
- Use `?` at any command level to discover available subcommands
- Configuration mode commands require `commit` to take effect
- This reference covers PAN-OS 10.x/11.x CLI syntax
# PAN-OS CLI Command Reference — ADDENDUM
## Commands Missing from Base Reference

---

# 14. DNS SECURITY PROFILE

```
set profiles spyware <n> botnet-domains dns-security-categories <category> action <default|allow|alert|block|sinkhole>
set profiles spyware <n> botnet-domains dns-security-categories <category> log-level <default|none|low|medium|high|critical>
set profiles spyware <n> botnet-domains dns-security-categories <category> packet-capture <disable|single-packet|extended-capture>
set profiles spyware <n> botnet-domains whitelist <n> description <text>
```

---

# 15. CUSTOM URL CATEGORIES

```
set profiles custom-url-category <n> list <url-list>
set profiles custom-url-category <n> description <text>
set profiles custom-url-category <n> type <URL List|Category Match>
```

---

# 16. DATA OBJECTS (for Data Filtering)

```
set objects data-objects <n> pattern-type predefined pattern <SSN|CCN|custom>
set objects data-objects <n> pattern-type regex <regex-list>
set objects data-objects <n> pattern-type file-properties <property-list>
set objects data-objects <n> description <text>
```

---

# 17. RESPONSE PAGES (Custom Block Pages)

```
set deviceconfig response-page application-block-page <base64-html>
set deviceconfig response-page captive-portal-text <base64-html>
set deviceconfig response-page file-block-continue-page <base64-html>
set deviceconfig response-page file-block-page <base64-html>
set deviceconfig response-page mfa-login-page <base64-html>
set deviceconfig response-page ssl-cert-status-page <base64-html>
set deviceconfig response-page ssl-optout-text <base64-html>
set deviceconfig response-page url-block-page <base64-html>
set deviceconfig response-page url-coach-text <base64-html>
set deviceconfig response-page virus-block-page <base64-html>
set deviceconfig response-page saml-auth-internal-error-page <base64-html>
set deviceconfig response-page credential-block-page <base64-html>
set deviceconfig response-page data-filter-block-page <base64-html>
set deviceconfig response-page global-protect-portal-custom-login-page <base64-html>
set deviceconfig response-page global-protect-portal-custom-home-page <base64-html>
set deviceconfig response-page global-protect-portal-custom-help-page <base64-html>
set deviceconfig response-page global-protect-portal-custom-welcome-page <base64-html>
```

---

# 18. NETFLOW CONFIGURATION

```
set deviceconfig setting ctd netflow-active-timeout <seconds>
set deviceconfig setting ctd netflow-inactive-timeout <seconds>

set network profiles netflow-profile <n> template-refresh-rate minutes <minutes>
set network profiles netflow-profile <n> template-refresh-rate packets <packets>
set network profiles netflow-profile <n> active-timeout <minutes>
set network profiles netflow-profile <n> server <server-name> host <ip>
set network profiles netflow-profile <n> server <server-name> port <port>

# Assign to interface
set network interface ethernet <ethernet1/X> netflow-profile <profile-name>
```

---

# 19. LLDP CONFIGURATION

```
set network lldp enable <yes|no>
set network lldp transmission-interval <seconds>
set network lldp hold-time <multiplier>
set network lldp notification-interval <seconds>
set network lldp lldp-profile <n> option-tlvs port-description <yes|no>
set network lldp lldp-profile <n> option-tlvs system-name <yes|no>
set network lldp lldp-profile <n> option-tlvs system-description <yes|no>
set network lldp lldp-profile <n> option-tlvs system-capabilities <yes|no>
set network lldp lldp-profile <n> option-tlvs management-address <yes|no>
set network lldp lldp-profile <n> snmp-sysoid <yes|no>
set network interface ethernet <ethernet1/X> lldp enable <yes|no>
set network interface ethernet <ethernet1/X> lldp profile <lldp-profile>
```

---

# 20. MULTICAST ROUTING CONFIGURATION

```
# PIM
set network virtual-router <vr-name> multicast pim enable <yes|no>
set network virtual-router <vr-name> multicast pim interface <interface> enable <yes|no>
set network virtual-router <vr-name> multicast pim interface <interface> hello-interval <seconds>
set network virtual-router <vr-name> multicast pim interface <interface> join-prune-interval <seconds>
set network virtual-router <vr-name> multicast pim interface <interface> assert-interval <seconds>
set network virtual-router <vr-name> multicast pim interface <interface> dr-priority <priority>
set network virtual-router <vr-name> multicast pim interface <interface> bsr-border <yes|no>
set network virtual-router <vr-name> multicast pim rp static-address <rp-ip> group <group/mask> override <yes|no>
set network virtual-router <vr-name> multicast pim rp local-rp ip-address <ip> interface <interface> group <group/mask> priority <priority>
set network virtual-router <vr-name> multicast pim rp bsr-rp ip-address <ip> interface <interface> group <group/mask> priority <priority>
set network virtual-router <vr-name> multicast pim rp bsr-candidate ip-address <ip> interface <interface> priority <priority> hash-mask-length <length>
set network virtual-router <vr-name> multicast pim spt-threshold <kbps|infinity>

# IGMP
set network virtual-router <vr-name> multicast igmp enable <yes|no>
set network virtual-router <vr-name> multicast igmp interface <interface> enable <yes|no>
set network virtual-router <vr-name> multicast igmp interface <interface> version <1|2|3>
set network virtual-router <vr-name> multicast igmp interface <interface> query-interval <seconds>
set network virtual-router <vr-name> multicast igmp interface <interface> max-query-response-time <seconds>
set network virtual-router <vr-name> multicast igmp interface <interface> last-member-query-interval <seconds>
set network virtual-router <vr-name> multicast igmp interface <interface> robustness <count>
set network virtual-router <vr-name> multicast igmp interface <interface> max-groups <num>
set network virtual-router <vr-name> multicast igmp interface <interface> max-sources <num>

# Multicast Route Policy
set network virtual-router <vr-name> multicast route-policy <n> source-prefix <ip/mask>
set network virtual-router <vr-name> multicast route-policy <n> group-prefix <group/mask>
set network virtual-router <vr-name> multicast route-policy <n> rp-address <ip>
set network virtual-router <vr-name> multicast route-policy <n> action <permit|deny>

# SSM (Source Specific Multicast)
set network virtual-router <vr-name> multicast ssm-address-space group <group/mask>
```

---

# 21. GTP PROTECTION PROFILE

```
set profiles gtp <n> gtp-general-settings logging <yes|no>
set profiles gtp <n> gtp-general-settings stateless-inspection <yes|no>
set profiles gtp <n> gtp-general-settings gtp-in-gtp deny <yes|no>
set profiles gtp <n> gtp-general-settings remove-gtp-header <yes|no>
set profiles gtp <n> gtp-tunneling max-tunnels-per-ip <num>
set profiles gtp <n> gtp-tunneling tunnel-timeout <seconds>
set profiles gtp <n> gtp-tunneling tunnel-limit-action <alert|drop>
set profiles gtp <n> gtp-rate-limiting messages-per-second <num>
set profiles gtp <n> gtp-rate-limiting action <alert|drop>
set profiles gtp <n> gtp-filtering apn-restriction filtering <allow|deny>
set profiles gtp <n> gtp-filtering imsi-prefix-filtering filtering <allow|deny>
set profiles gtp <n> gtp-filtering rat-type-restriction filtering <allow|deny>
set profiles gtp <n> gtp-filtering message-type <msg-type> action <allow|alert|deny>
set profiles gtp <n> gtp-filtering ie-removal <ie-name>
```

---

# 22. SCTP PROTECTION PROFILE

```
set profiles sctp <n> multi-homing enable <yes|no>
set profiles sctp <n> chunk-filter <chunk-type> action <allow|alert|drop>
set profiles sctp <n> payload-protocol-id-filtering <ppid> action <allow|alert|drop>
set profiles sctp <n> stateful-inspection enable <yes|no>
set profiles sctp <n> init-flood enable <yes|no>
set profiles sctp <n> init-flood alarm-rate <rate>
set profiles sctp <n> init-flood activate-rate <rate>
set profiles sctp <n> init-flood maximum-rate <rate>
```

---

# 23. NETWORK PACKET BROKER (NPB) POLICY

```
set rulebase network-packet-broker rules <rule-name> from <zone-list>
set rulebase network-packet-broker rules <rule-name> to <zone-list>
set rulebase network-packet-broker rules <rule-name> source <address-list|any>
set rulebase network-packet-broker rules <rule-name> destination <address-list|any>
set rulebase network-packet-broker rules <rule-name> application <app-list|any>
set rulebase network-packet-broker rules <rule-name> service <service-list|any>
set rulebase network-packet-broker rules <rule-name> action <forward|no-forward>
set rulebase network-packet-broker rules <rule-name> output-interface <interface>
set rulebase network-packet-broker rules <rule-name> output-vlan <vlan-id>
set rulebase network-packet-broker rules <rule-name> disabled <yes|no>
set rulebase network-packet-broker rules <rule-name> description <text>
```

---

# 24. SD-WAN DETAILED CONFIGURATION

```
# SD-WAN Interface Profile
set network sdwan-interface-profile <n> link-type <ADSL|cable|fiber|LTE|3G|4G|5G|satellite|MPLS|other>
set network sdwan-interface-profile <n> vpn-data-tunnel <yes|no>
set network sdwan-interface-profile <n> max-download <kbps>
set network sdwan-interface-profile <n> max-upload <kbps>

# Path Quality Profile
set network sdwan path-quality <n> saas-application <app-list>
set network sdwan path-quality <n> latency <ms>
set network sdwan path-quality <n> jitter <ms>
set network sdwan path-quality <n> packet-loss <percentage>

# SaaS Quality Profile
set network sdwan saas-quality <n> monitor mode <adaptive|static>
set network sdwan saas-quality <n> monitor interval <seconds>
set network sdwan saas-quality <n> monitor probe-frequency <num>

# Error Correction Profile
set network sdwan error-correction <n> mode <forward-error-correction|packet-duplication>
set network sdwan error-correction <n> activate-threshold <percentage>
set network sdwan error-correction <n> deactivate-threshold <percentage>

# Traffic Distribution Profile
set network sdwan traffic-distribution <n> traffic-allocation weighted-session-distribution
set network sdwan traffic-distribution <n> traffic-allocation best-available-path
set network sdwan traffic-distribution <n> traffic-allocation top-down-priority
set network sdwan traffic-distribution <n> link-tags <tag-list>
set network sdwan traffic-distribution <n> failover-to-any <yes|no>

# SD-WAN VPN Cluster
set network sdwan vpn-cluster <n> type <mesh|hub-spoke>
set network sdwan vpn-cluster <n> description <text>
```

---

# 25. AUTHENTICATION ENFORCEMENT OBJECTS

```
set authentication-enforcement <n> authentication-profile <profile-name>
set authentication-enforcement <n> mode <web-form|browser-challenge|no-captive-portal>
set authentication-enforcement <n> message <message-text>
```

---

# 26. MFA (Multi-Factor Authentication) SERVER PROFILES

```
set shared server-profile mfa <n> mfa-vendor-type <okta-adaptive-mfa|duo-security-v2|rsa-securid-access|ping-id>
set shared server-profile mfa <n> mfa-config api-host <url>
set shared server-profile mfa <n> mfa-config api-key <key>
set shared server-profile mfa <n> mfa-config secret-key <key>
set shared server-profile mfa <n> mfa-config timeout <seconds>
```

---

# 27. LOCAL USER DATABASE

```
set shared local-user-database user <username> phash <hash>
set shared local-user-database user <username> disabled <yes|no>
set shared local-user-database user-group <group-name> user <user-list>
```

---

# 28. CUSTOM ADMIN ROLES

```
set shared admin-role <n> role device xmlapi config enabled <yes|no>
set shared admin-role <n> role device xmlapi op enabled <yes|no>
set shared admin-role <n> role device xmlapi report enabled <yes|no>
set shared admin-role <n> role device xmlapi log enabled <yes|no>
set shared admin-role <n> role device xmlapi commit enabled <yes|no>
set shared admin-role <n> role device xmlapi import enabled <yes|no>
set shared admin-role <n> role device xmlapi export enabled <yes|no>
set shared admin-role <n> role device xmlapi user-id enabled <yes|no>
set shared admin-role <n> role device webui monitor traffic enabled <yes|no>
set shared admin-role <n> role device webui monitor threat enabled <yes|no>
set shared admin-role <n> role device webui monitor url enabled <yes|no>
set shared admin-role <n> role device webui policies security enabled <yes|no>
set shared admin-role <n> role device webui policies nat enabled <yes|no>
set shared admin-role <n> role device webui network interfaces enabled <yes|no>
set shared admin-role <n> role device webui network zones enabled <yes|no>
set shared admin-role <n> role device webui network virtual-routers enabled <yes|no>
set shared admin-role <n> role device webui objects addresses enabled <yes|no>
set shared admin-role <n> role device webui device setup enabled <yes|no>
set shared admin-role <n> role device webui device administrators enabled <yes|no>
set shared admin-role <n> role device webui device certificates enabled <yes|no>
set shared admin-role <n> role device webui device high-availability enabled <yes|no>
set shared admin-role <n> role device webui device log-settings enabled <yes|no>
set shared admin-role <n> role device webui device server-profiles enabled <yes|no>
set shared admin-role <n> role device cli superuser <yes|no>
set shared admin-role <n> role device cli superreader <yes|no>
set shared admin-role <n> role device restapi enabled <yes|no>
set shared admin-role <n> description <text>
```

---

# 29. MASTER KEY / HSM CONFIGURATION

```
set deviceconfig setting management master-key
request master-key set
request master-key revert
show system masterkey-properties

# HSM Integration
set deviceconfig setting hsm-settings provider <provider>
set deviceconfig setting hsm-settings provider safenet server-address <ip>
set deviceconfig setting hsm-settings provider safenet server-port <port>
set deviceconfig setting hsm-settings provider safenet ha high-availability <yes|no>
set deviceconfig setting hsm-settings provider safenet ha auto-recovery-retry <num>
request hsm info
request hsm status
request hsm setup
```

---

# 30. SSL/TLS CERTIFICATE OPERATIONS (Extended)

```
# CA Certificate
set shared certificate <n> common-name <cn>
set shared certificate <n> algorithm <RSA|ECDSA>

# OCSP Responder
set shared ocsp-responder <n> host <ip-or-hostname>
set shared ocsp-responder <n> nonce-setting <optional|required|disabled>

# CRL (Certificate Revocation List)
show sslmgr-store crl
show sslmgr-store certificate name <n>

# SSL Decryption Exclusions
set shared ssl-decrypt ssl-exclude-cert <n> hostname <hostname>
set shared ssl-decrypt ssl-exclude-cert <n> description <text>
set shared ssl-decrypt ssl-exclude-cert <n> exclude <yes|no>

# Trusted Root CA Management
set shared ssl-decrypt trusted-root-ca <n>
set shared ssl-decrypt forward-trust-certificate-rsa <cert-name>
set shared ssl-decrypt forward-trust-certificate-ecdsa <cert-name>
set shared ssl-decrypt forward-untrust-certificate-rsa <cert-name>
set shared ssl-decrypt forward-untrust-certificate-ecdsa <cert-name>
set shared ssl-decrypt root-ca-exclude-list <cert-list>
```

---

# 31. DECRYPTION MIRROR / BROKER

```
set network interface ethernet <ethernet1/X> layer3 decrypt-mirror <yes|no>

# Decryption broker configuration
set shared profiles decryption <n> ssl-forward-proxy block-if-no-resource <yes|no>
set shared profiles decryption <n> ssl-forward-proxy block-if-hsm-unavailable <yes|no>
```

---

# 32. VM-SERIES SPECIFIC COMMANDS

```
# VM Auth Key
request vm-auth-key generate lifetime <hours>
request vm-auth-key show
request vm-auth-key revoke key <key>

# VM License Operations
request license vm-capacity set mode <auto|manual>
request license vm-capacity show
request license deactivate VM-Capacity mode <auto|manual>

# VM Information Model
show system info | match vm-
show vm-monitor
request vm-monitor vm-information source <source>

# Bootstrap
request bootstrap vm-auth-key generate lifetime <hours>

# Plugin Operations
request plugins install <plugin-name>
request plugins show
debug plugin vm_series
```

---

# 33. SESSION SETTINGS (Global)

```
set deviceconfig setting session timeout-tcp <seconds>
set deviceconfig setting session timeout-udp <seconds>
set deviceconfig setting session timeout-icmp <seconds>
set deviceconfig setting session timeout-default <seconds>
set deviceconfig setting session timeout-tcp-half-closed <seconds>
set deviceconfig setting session timeout-tcp-time-wait <seconds>
set deviceconfig setting session timeout-tcp-unverified-rst <seconds>
set deviceconfig setting session timeout-captive-portal <seconds>
set deviceconfig setting session timeout-discard-tcp <seconds>
set deviceconfig setting session timeout-discard-udp <seconds>
set deviceconfig setting session timeout-discard-default <seconds>
set deviceconfig setting session timeout-scan <seconds>
set deviceconfig setting session rematch <yes|no>
set deviceconfig setting session icmp-unreachable-rate <packets/sec>
set deviceconfig setting session accelerated-aging enable <yes|no>
set deviceconfig setting session accelerated-aging threshold <percentage>
set deviceconfig setting session accelerated-aging scaling-factor <factor>
set deviceconfig setting session offload <yes|no>
set deviceconfig setting session ipv6-firewalling <yes|no>
set deviceconfig setting session tcp-reject-non-syn <yes|no>
set deviceconfig setting session asymmetric-path <drop|bypass>
```

---

# 34. CONTENT INSPECTION (CTD) SETTINGS

```
set deviceconfig setting ctd tcp-bypass-exceed-queue <yes|no>
set deviceconfig setting ctd udp-bypass-exceed-queue <yes|no>
set deviceconfig setting ctd resource-limit-action <drop|bypass>
set deviceconfig setting ctd x-forwarded-for <yes|no>
set deviceconfig setting ctd http-header-x-forwarded-for strip <yes|no>
set deviceconfig setting ctd strip-x-fwd-for <yes|no>
set deviceconfig setting ctd allow-http-range <yes|no>
```

---

# 35. TELEMETRY / DEVICE TELEMETRY

```
set deviceconfig setting telemetry threat-prevention-data <yes|no>
set deviceconfig setting telemetry threat-prevention-packet-captures <yes|no>
set deviceconfig setting telemetry threat-prevention-reports <yes|no>
set deviceconfig setting telemetry product-usage-stats <yes|no>
set deviceconfig setting telemetry passive-dns-monitoring <yes|no>
set deviceconfig setting telemetry application-reports <yes|no>
set deviceconfig setting telemetry region <region>

show system setting telemetry
```

---

# 36. CORTEX DATA LAKE / STRATA LOGGING SERVICE

```
set deviceconfig setting logging logging-service-forwarding enable <yes|no>
set deviceconfig setting logging logging-service-forwarding logging-service-regions <region>
set deviceconfig setting logging logging-service-forwarding customer-id <id>
set deviceconfig setting logging logging-service-forwarding certificate-profile <profile>
set deviceconfig setting logging logging-service-forwarding enhanced-application-logging <yes|no>

show logging-status
```

---

# 37. EXPLICIT PROXY CONFIGURATION

```
set network proxy <n> interface <interface>
set network proxy <n> port <port>
set network proxy <n> transparent <yes|no>
set network proxy <n> enable <yes|no>
```

---

# 38. SSH KEY MANAGEMENT

```
# SSH Service Profile
set shared ssh-service-profile <n> ciphers <cipher-list>
set shared ssh-service-profile <n> mac <mac-list>
set shared ssh-service-profile <n> kex <kex-list>

# SSH Public Key Authentication for Admins
set mgt-config users <username> public-key <key-data>

# Authorized Keys
request ssh-key import key-file <file> key-name <n>
request ssh-key show
request ssh-key delete key-name <n>
```

---

# 39. PA-5450 / PA-7000 CHASSIS COMMANDS

```
# Chassis Status
show chassis status
show chassis inventory
show chassis environment
show chassis power
show chassis fan
show chassis routing-engine

# Slot / Line Card Management
request chassis fpc restart slot <slot>
request chassis fpc status
request chassis fpc power-cycle slot <slot>
request chassis power-cycle slot <slot>
request chassis insert slot <slot>
show chassis status slot <slot>

# Network Processing Card (NPC)
request system npc restart slot <slot>
show npc status

# Data Processing Card (DPC)
show dpc status
request dpc restart slot <slot>

# Log Processing Card (LPC)
show lpc status
request lpc restart slot <slot>

# Switch Management Card (SMC)
show smc status
```

---

# 40. DYNAMIC ADDRESS GROUPS / DAG

```
# Dynamic Address Group (config)
set address-group <n> dynamic filter <tag-expression>

# Tag-based operations (operational)
request tag register ip <ip> tag <tag-list>
request tag unregister ip <ip> tag <tag-list>
show object registered-ip all
show object registered-ip tag <tag>
show object registered-ip ip <ip>
show object dynamic-address-group all
show object dynamic-address-group name <n>
clear dynamic-address-group all
```

---

# 41. IoT SECURITY / DEVICE-ID

```
show device-id device all
show device-id device ip <ip>
show device-id device mac <mac>
show device-id device profile <profile>
show device-id statistics
show device-id policy recommendation

set zone <zone-name> enable-device-identification <yes|no>
```

---

# 42. THREAT VAULT / THREAT EXCEPTION EXTENDED

```
show threat id <threat-id>
show threat type <vulnerability|phone-home|spyware|virus>

# Threat Exception in Profiles (additional options)
set profiles vulnerability <n> threat-exception <threat-id> exempt-ip address <ip>
set profiles vulnerability <n> threat-exception <threat-id> time-attribute interval <seconds> threshold <count> track-by <source|destination|source-and-destination>
set profiles spyware <n> threat-exception <threat-id> exempt-ip address <ip>
```

---

# 43. PCAP (Extended Capture Options)

```
# Threat PCAP Retrieval
request threat-pcap dump threat-id <id> pcap-id <pcap-id> device-name <name> search-time <YYYY/MM/DD HH:MM:SS>

# Filter PCAP Download
request filter-pcap dump pcap-id <id>

# Extended Packet Capture
request pcap-filter set index <idx> ingress-interface <intf> source <ip> destination <ip> protocol <num> src-port <port> dst-port <port> ip-version <4|6> non-ip <yes|no>
request pcap-filter set index <idx> match "( host <ip> ) and ( port <port> )"
request pcap-filter delete all
request pcap-filter list
request pcap-filter stats

# Application PCAP
request application-pcap download name <filename>

# PCAP Scheduling
debug dataplane packet-diag set capture byte-count <bytes>
debug dataplane packet-diag set capture snaplen <bytes>
```

---

# 44. LOG QUERY SYNTAX (Advanced Filters)

```
# Traffic Log Filters
show log traffic query equal "( addr.src in <ip> ) and ( addr.dst in <ip> )"
show log traffic query equal "( zone.src eq <zone> ) and ( zone.dst eq <zone> )"
show log traffic query equal "( app eq <application> )"
show log traffic query equal "( rule eq '<rule-name>' )"
show log traffic query equal "( bytes gt <bytes> )"
show log traffic query equal "( session_end_reason eq <threat|policy-deny|aged-out|tcp-rst-from-client|tcp-rst-from-server|tcp-fin|resources-unavailable|n/a> )"
show log traffic query equal "( action eq <allow|deny|drop|reset-client|reset-server|reset-both> )"
show log traffic query equal "( proto eq <6|17|1> )"
show log traffic query equal "( natdport eq <port> )"
show log traffic query equal "( natsrc eq <ip> )"
show log traffic direction equal backward

# Threat Log Filters
show log threat query equal "( severity geq critical )"
show log threat query equal "( threatid eq <id> )"
show log threat query equal "( subtype eq <virus|spyware|vulnerability|url|flood|scan|data|file|wildfire|wildfire-virus> )"

# Combined Filters
show log traffic query equal "( addr.src in <ip> ) and ( addr.dst in <ip> ) and ( port.dst eq <port> )"
show log traffic start-time equal "2025/01/01@00:00:00" end-time equal "2025/01/31@23:59:59"

# Log Export
show log traffic csv-output equal yes query equal "( rule eq '<rule-name>' )"

# Aggregate Queries  
show log traffic nlogs <count>
show log traffic skip <count>
show log traffic direction equal forward nlogs <count> skip <offset>
```

---

# 45. OPERATIONAL MODE `show` EXTENDED

```
# Config Audit
show config audit info
show config audit diff <audit-id-1> <audit-id-2>
show config push-scope
show config lock

# MAC Address Table
show mac all
show mac interface <interface>

# ARP Extended
show arp all
show arp ethernet1/1

# NDP (IPv6 Neighbor Discovery)
show neighbor all
show neighbor interface <interface>

# System State (extended filters)
show system state filter-pretty sys.s1.p1.*
show system state filter env.1.*
show system state filter cfg.general.*
show system state filter cfg.ha.*
show system state filter sys.auth.*
show system state filter dns-proxy.*
show system state filter sw.version
show system state filter cfg.ssl-decrypt.*
show system state filter sys.ha.*

# Application Statistics
show system statistics application
show system statistics session

# Resource Monitor Extended
show running resource-monitor second last 60
show running resource-monitor minute last 60
show running resource-monitor hour last 24
show running resource-monitor day last 30
show running resource-monitor week
show running resource-monitor ingress-backlogs

# Connection Table
show session all count
show session info
show session meter

# NAT Pool Information
show running nat-rule-ippool rule <rule-name>
show running ippool

# SSL VPN Info
show global-protect-gateway current-user gateway <gw-name> user <user>
show global-protect-gateway statistics gateway <gw-name>
show global-protect-gateway flow tunnel-info gateway <gw-name>

# Device Certificate
show device-certificate status

# Plugins
show plugins packages
request plugins packages refresh
request plugins install <package-name> version <version>
show plugins <plugin-name> summary
show plugins <plugin-name> global-config
```

---

# 46. MANAGEMENT PROFILE EXTENDED

```
# HTTP/HTTPS Config
set deviceconfig system speed-duplex <auto-negotiate|10Mbps-full-duplex|100Mbps-full-duplex|1Gbps-full-duplex>
set deviceconfig system type <dhcp-client|static>

# API Key Lifetime
set deviceconfig setting management api-key-lifetime <hours>

# Idle Timeout
set deviceconfig setting management idle-timeout <minutes>

# Login Banner
set deviceconfig system login-banner <text>

# MOTD
set deviceconfig system motd-and-banner banner-header <text>
set deviceconfig system motd-and-banner banner-header-color <color>
set deviceconfig system motd-and-banner banner-header-text-color <color>
set deviceconfig system motd-and-banner banner-header-footer-match <yes|no>
set deviceconfig system motd-and-banner login-banner <text>
set deviceconfig system motd-and-banner message <text>
```

---

# 47. NAT64 / NPTv6 SPECIFIC

```
# NAT64
set rulebase nat rules <rule-name> nat-type nat64
set rulebase nat rules <rule-name> source-translation dynamic-ip-and-port translated-address <ipv4-address>
set rulebase nat rules <rule-name> destination-translation translated-address <ipv4-address>

# NPTv6
set rulebase nat rules <rule-name> nat-type nptv6
set rulebase nat rules <rule-name> source-translation static-ip translated-address <ipv6-prefix>
set rulebase nat rules <rule-name> source-translation static-ip bi-directional <yes|no>
```

---

# 48. OPERATIONS ON PANORAMA MANAGED COLLECTORS

```
# Dedicated Log Collector CLI
set log-collector <n> deviceconfig system ip-address <ip>
set log-collector <n> deviceconfig system netmask <mask>
set log-collector <n> deviceconfig system default-gateway <ip>
set log-collector <n> deviceconfig system panorama-server <ip>

# Log Collector Group
set log-collector-group <n> log-collector <collector-list>
set log-collector-group <n> log-lifetime traffic <days>
set log-collector-group <n> log-lifetime threat <days>
set log-collector-group <n> log-lifetime url <days>
set log-collector-group <n> log-lifetime data <days>
set log-collector-group <n> log-lifetime config <days>
set log-collector-group <n> log-lifetime system <days>
set log-collector-group <n> log-lifetime wildfire <days>
set log-collector-group <n> log-lifetime hipmatch <days>
set log-collector-group <n> log-lifetime correlation <days>
set log-collector-group <n> log-lifetime auth <days>
set log-collector-group <n> log-lifetime decryption <days>
set log-collector-group <n> log-lifetime tunnel <days>
set log-collector-group <n> log-lifetime sctp <days>
set log-collector-group <n> log-lifetime iptag <days>
set log-collector-group <n> log-lifetime userid <days>
set log-collector-group <n> max-log-rate <logs-per-sec>
set log-collector-group <n> general-setting disk-pair-count <num>

# Log Collector Redistribution
show log-collector detail
show log-collector preference-list
show log-collector statistics
show log-collector serial-number
```

---

# 49. AUTO-FOCUS / MINESWELD / THREAT INTELLIGENCE

```
# AutoFocus Integration
set deviceconfig setting wildfire-private-cloud-settings auto-submit <yes|no>
set deviceconfig setting wildfire-private-cloud-settings cloud-server <ip-or-fqdn>

# MineMeld / EDL refresh
request system external-list refresh name <n> type <ip|domain|url>

# Threat Intelligence tags
request tag register ip <ip> tag <tag-list> persistent <0|1> timeout <minutes>
show object registered-ip all
show object registered-ip tag <tag-name>
```

---

# 50. DECRYPTION PORT MIRROR

```
set deviceconfig setting ssl-decrypt allow-forward-decrypted-content <yes|no>
set shared decryption-port-mirror <n> interface <interface>
set shared decryption-port-mirror <n> forwarding-type <decrypted-only|encrypted-and-decrypted>
```

---

# 51. ZONE PROTECTION (PACKET-BASED ATTACK DETAILS)

```
# IP Drop Options
set network profiles zone-protection-profile <n> discard-ip-spoof <yes|no>
set network profiles zone-protection-profile <n> discard-ip-frag <yes|no>
set network profiles zone-protection-profile <n> strict-ip-check <yes|no>

# TCP Drop Options
set network profiles zone-protection-profile <n> discard-overlapping-tcp-segment-mismatch <yes|no>
set network profiles zone-protection-profile <n> tcp-reject-non-syn <yes|no>
set network profiles zone-protection-profile <n> discard-tcp-syn-with-data <yes|no>
set network profiles zone-protection-profile <n> discard-tcp-synack-with-data <yes|no>
set network profiles zone-protection-profile <n> asymmetric-path <drop|bypass|global>
set network profiles zone-protection-profile <n> remove-tcp-timestamp <yes|no>
set network profiles zone-protection-profile <n> tcp-split-handshake <drop|allow>
set network profiles zone-protection-profile <n> strip-tcp-fast-open <yes|no>

# IPv6 Drop Options
set network profiles zone-protection-profile <n> discard-icmpv6-token-bucket-size <num>
set network profiles zone-protection-profile <n> discard-icmpv6-rate <rate>

# IP Option Drop
set network profiles zone-protection-profile <n> discard-unknown-option <yes|no>
set network profiles zone-protection-profile <n> discard-malformed-option <yes|no>
set network profiles zone-protection-profile <n> discard-loose-source-routing <yes|no>
set network profiles zone-protection-profile <n> discard-strict-source-routing <yes|no>
set network profiles zone-protection-profile <n> discard-record-route <yes|no>
set network profiles zone-protection-profile <n> discard-timestamp <yes|no>
set network profiles zone-protection-profile <n> discard-security <yes|no>
set network profiles zone-protection-profile <n> discard-stream-id <yes|no>

# Reconnaissance Protection
set network profiles zone-protection-profile <n> scan tcp-port action <allow|alert|block|block-ip>
set network profiles zone-protection-profile <n> scan tcp-port interval <seconds>
set network profiles zone-protection-profile <n> scan tcp-port threshold <events>
set network profiles zone-protection-profile <n> scan udp-port action <allow|alert|block|block-ip>
set network profiles zone-protection-profile <n> scan udp-port interval <seconds>
set network profiles zone-protection-profile <n> scan udp-port threshold <events>
set network profiles zone-protection-profile <n> scan host-sweep action <allow|alert|block|block-ip>
set network profiles zone-protection-profile <n> scan host-sweep interval <seconds>
set network profiles zone-protection-profile <n> scan host-sweep threshold <events>

# Non-IP Protocol Protection
set network profiles zone-protection-profile <n> non-ip-protocol <protocol> action <allow|deny>
```

---

# 52. PLUGIN MANAGEMENT

```
show plugins packages
show plugins packages installed
request plugins packages refresh
request plugins install <package-name> version <version>
request plugins uninstall <package-name>
request plugins upgrade <package-name> version <version>

# VM-Series Plugin
show plugins vm_series summary
show plugins vm_series global-config
set plugins vm_series aws-account <n> access-key-id <key> secret-access-key <key>
set plugins vm_series azure-account <n> client-id <id> client-key <key> tenant-id <id> subscription-id <id>
set plugins vm_series gcp-account <n> service-account-credential <credential>

# SD-WAN Plugin
show plugins sd-wan summary
show plugins sd-wan vpn-cluster
show plugins sd-wan link-info
show plugins sd-wan path-monitor
```

---

# 53. API KEY MANAGEMENT

```
# API Key Generation (curl-based but commonly needed)
# From CLI, API keys are managed via:
set deviceconfig setting management api-key-lifetime <hours>
request api-key generate username <user> password <pass>

# From operational mode
show api-key-lifetime
```

---

# 54. CONFIG LOCK / COMMIT LOCK EXTENDED

```
request config-lock add comment <text>
request config-lock remove
request config-lock show

request commit-lock add comment <text>
request commit-lock remove admin <admin-name>
request commit-lock show

# Panorama commit scope locking
request partial-commit-lock add admin <admin-name> scope <device-group|template|log-collector-group> name <n>
```

---

# 55. PANORAMA HA

```
set deviceconfig high-availability enabled <yes|no>
set deviceconfig high-availability peer-ip <ip>
set deviceconfig high-availability peer-ip-backup <ip>
set deviceconfig high-availability election-option priority primary
set deviceconfig high-availability election-option priority secondary
set deviceconfig high-availability election-option preemptive <yes|no>
set deviceconfig high-availability encryption enabled <yes|no>
set deviceconfig high-availability monitor-fail-hold-up-time <ms>
set deviceconfig high-availability promotion-hold-time <ms>
set deviceconfig high-availability hello-interval <ms>
set deviceconfig high-availability heartbeat-interval <ms>

request high-availability sync-to-remote running-config
request high-availability sync-to-remote candidate-config
show high-availability state
```

---

# 56. GENERAL DELETE COMMANDS

```
# Objects
delete address <n>
delete address-group <n>
delete service <n>
delete service-group <n>
delete tag <n>
delete schedule <n>
delete external-list <n>

# Policies
delete rulebase security rules <rule-name>
delete rulebase nat rules <rule-name>
delete rulebase decryption rules <rule-name>
delete rulebase pbf rules <rule-name>
delete rulebase application-override rules <rule-name>
delete rulebase authentication rules <rule-name>
delete rulebase dos rules <rule-name>
delete rulebase qos rules <rule-name>
delete rulebase sdwan rules <rule-name>
delete rulebase tunnel-inspect rules <rule-name>
delete rulebase network-packet-broker rules <rule-name>

# Profiles
delete profiles virus <n>
delete profiles spyware <n>
delete profiles vulnerability <n>
delete profiles url-filtering <n>
delete profiles file-blocking <n>
delete profiles wildfire-analysis <n>
delete profiles data-filtering <n>
delete profiles decryption <n>
delete profiles dos-protection <n>
delete profiles gtp <n>
delete profiles sctp <n>
delete profiles hip-objects <n>
delete profiles hip-profiles <n>
delete profiles custom-url-category <n>
delete profile-group <n>

# Network
delete network interface ethernet <ethernet1/X> layer3
delete network interface loopback units <loopback.X>
delete network interface tunnel units <tunnel.X>
delete network interface vlan units <vlan.X>
delete network interface aggregate-ethernet <ae1>
delete network virtual-router <vr-name>
delete network virtual-wire <n>
delete network vlan <n>
delete network ike gateway <gw-name>
delete network ike crypto-profiles ike-crypto-profiles <n>
delete network ike crypto-profiles ipsec-crypto-profiles <n>
delete network tunnel ipsec <tunnel-name>
delete network dns-proxy <n>
delete network dhcp interface <interface>

# Zones
delete zone <zone-name>

# Device
delete mgt-config users <username>
delete shared admin-role <n>
delete shared server-profile ldap <n>
delete shared server-profile radius <n>
delete shared server-profile kerberos <n>
delete shared server-profile tacplus <n>
delete shared server-profile saml-idp <n>
delete shared authentication-profile <n>
delete shared certificate-profile <n>
delete shared ssl-tls-service-profile <n>
delete shared log-settings profiles <n>
delete shared log-settings syslog <n>
delete shared log-settings email <n>
delete shared log-settings snmptrap <n>
delete shared log-settings http <n>
delete shared local-user-database user <username>
delete shared local-user-database user-group <group-name>

# Panorama
delete device-group <dg-name>
delete template <n>
delete template-stack <n>
delete log-collector <n>
delete log-collector-group <n>
```

---

# 57. RENAME / COPY / CLONE COMMANDS

```
rename address <old-name> to <new-name>
rename address-group <old-name> to <new-name>
rename service <old-name> to <new-name>
rename service-group <old-name> to <new-name>
rename rulebase security rules <old-name> to <new-name>
rename rulebase nat rules <old-name> to <new-name>
rename rulebase decryption rules <old-name> to <new-name>
rename rulebase pbf rules <old-name> to <new-name>
rename rulebase application-override rules <old-name> to <new-name>
rename rulebase authentication rules <old-name> to <new-name>
rename rulebase dos rules <old-name> to <new-name>
rename zone <old-name> to <new-name>
rename tag <old-name> to <new-name>
rename network virtual-router <old-name> to <new-name>

copy rulebase security rules <source-name> to <new-name>
copy rulebase nat rules <source-name> to <new-name>
copy address <source-name> to <new-name>

clone device-group <source-dg> to <new-dg>
```

---

# 58. OVERRIDE / DISABLE COMMANDS

```
# Disable Specific Security Features
set deviceconfig setting application bypass-exceed-queue <yes|no>
set deviceconfig setting application notify-user <yes|no>
set deviceconfig setting tcp asymmetric-path <drop|bypass>
set deviceconfig setting tcp urgent-data <clear|oobinline>

# Object Override (Panorama pushed, locally override)
set address <n> ip-netmask <ip/mask>
# (local override takes precedence over Panorama-pushed config)

# Template Override
set template <n> config ... 
# (templates can be overridden at the template-stack or device level)
```

---

# NOTES ON COMPLETENESS

This addendum adds ~40 additional command categories that were absent from the base reference.  Combined, the two documents now cover:

- All 12 rulebase policy types
- All security profile types including GTP, SCTP, DNS Security
- Full routing protocol suite (BGP, OSPF, OSPFv3, RIP, BFD, PIM, IGMP, SSM, ECMP)
- VPN (IKE/IPSec), GlobalProtect, SD-WAN
- User-ID, Device-ID, IoT
- HA (Active/Passive, Active/Active, Panorama HA)
- Panorama (Device Groups, Templates, Log Collectors, Commit-All)
- VM-Series, PA-7000/PA-5450 chassis
- Certificate management, SSL decryption, decryption broker
- Master key, HSM
- Telemetry, Cortex Data Lake
- All CRUD operations (set/delete/rename/copy/move)
- Log query syntax and filter expressions
- Plugin management
- Dynamic address groups and tag registration
- All debug/packet capture variants
