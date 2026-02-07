/**
 * PAN-OS CLI Command Library
 * Comprehensive reference for Palo Alto Networks firewall commands
 */

export interface PanosCommand {
	id: string;
	command: string;
	description: string;
	category: string;
	subcategory?: string;
	mode: 'operational' | 'configuration' | 'both';
	risk?: 'safe' | 'moderate' | 'high';
	tags?: string[];
}

export interface CommandCategory {
	id: string;
	name: string;
	icon: string;
	description: string;
	subcategories?: string[];
}

export const COMMAND_CATEGORIES: CommandCategory[] = [
	{ id: 'navigation', name: 'CLI Navigation', icon: '🧭', description: 'CLI modes, navigation, and help commands' },
	{ id: 'system', name: 'System', icon: '💻', description: 'System info, status, and management' },
	{ id: 'ha', name: 'High Availability', icon: '🔄', description: 'HA status, sync, and failover' },
	{ id: 'network', name: 'Network & Interfaces', icon: '🌐', description: 'Interfaces, routing, ARP, VLANs' },
	{ id: 'session', name: 'Sessions', icon: '🔗', description: 'Session table and connection info' },
	{ id: 'policy', name: 'Policy & Rules', icon: '📋', description: 'Security, NAT, and other policies' },
	{ id: 'threats', name: 'Threats & Content', icon: '🛡️', description: 'Threat info, applications, content' },
	{ id: 'logs', name: 'Logging', icon: '📜', description: 'Traffic, threat, system logs' },
	{ id: 'vpn', name: 'VPN & IPSec', icon: '🔐', description: 'VPN tunnels, IKE, IPSec SAs' },
	{ id: 'globalprotect', name: 'GlobalProtect', icon: '🌍', description: 'GP gateway, portal, users' },
	{ id: 'userid', name: 'User-ID', icon: '👤', description: 'User mappings, groups, agents' },
	{ id: 'counters', name: 'Counters & Stats', icon: '📊', description: 'Global counters, statistics' },
	{ id: 'request', name: 'Request Commands', icon: '⚡', description: 'System operations, upgrades' },
	{ id: 'test', name: 'Test Commands', icon: '🧪', description: 'Policy match, connectivity tests' },
	{ id: 'debug', name: 'Debug Commands', icon: '🔧', description: 'Packet diagnostics, debugging' },
	{ id: 'netutil', name: 'Network Utilities', icon: '📡', description: 'Ping, traceroute, SSH' },
	{ id: 'config-device', name: 'Config: Device', icon: '⚙️', description: 'Device settings, management' },
	{ id: 'config-network', name: 'Config: Network', icon: '🔌', description: 'Interface, routing, zone config' },
	{ id: 'config-policy', name: 'Config: Policy', icon: '📝', description: 'Security, NAT rule config' },
	{ id: 'config-objects', name: 'Config: Objects', icon: '📦', description: 'Address, service, app objects' },
	{ id: 'config-profiles', name: 'Config: Profiles', icon: '🎯', description: 'Security profiles configuration' },
	{ id: 'config-vpn', name: 'Config: VPN', icon: '🔒', description: 'IKE, IPSec, VPN configuration' },
	{ id: 'config-gp', name: 'Config: GlobalProtect', icon: '🌐', description: 'GP portal, gateway config' },
	{ id: 'config-ha', name: 'Config: HA', icon: '⚡', description: 'High availability configuration' },
	{ id: 'config-logging', name: 'Config: Logging', icon: '📋', description: 'Log forwarding, syslog, SNMP' },
	{ id: 'config-auth', name: 'Config: Authentication', icon: '🔑', description: 'LDAP, RADIUS, SAML profiles' },
	{ id: 'commit', name: 'Commit & Config Mgmt', icon: '💾', description: 'Commit, validate, save/load' },
	{ id: 'panorama', name: 'Panorama', icon: '🖥️', description: 'Panorama-specific commands' },
	{ id: 'files', name: 'File Operations', icon: '📁', description: 'SCP, TFTP, import/export' },
	{ id: 'certificates', name: 'Certificates', icon: '📜', description: 'Certificate management' },
	{ id: 'license', name: 'Licensing', icon: '🎫', description: 'License info and management' },
];

export const PANOS_COMMANDS: PanosCommand[] = [
	// ═══════════════════════════════════════════════════════════════
	// CLI NAVIGATION
	// ═══════════════════════════════════════════════════════════════
	{ id: 'nav-1', command: 'configure', description: 'Enter configuration mode', category: 'navigation', mode: 'operational', risk: 'safe', tags: ['config', 'mode'] },
	{ id: 'nav-2', command: 'exit', description: 'Exit current mode or CLI', category: 'navigation', mode: 'both', risk: 'safe', tags: ['exit', 'quit'] },
	{ id: 'nav-3', command: 'quit', description: 'Exit current mode or CLI', category: 'navigation', mode: 'both', risk: 'safe', tags: ['exit', 'quit'] },
	{ id: 'nav-4', command: '?', description: 'Show available commands at current level', category: 'navigation', mode: 'both', risk: 'safe', tags: ['help'] },
	{ id: 'nav-5', command: '<command> ?', description: 'Show options for a specific command', category: 'navigation', mode: 'both', risk: 'safe', tags: ['help'] },
	{ id: 'nav-6', command: 'up', description: 'Move up one level in config hierarchy', category: 'navigation', mode: 'configuration', risk: 'safe', tags: ['navigate'] },
	{ id: 'nav-7', command: 'top', description: 'Move to top of config hierarchy', category: 'navigation', mode: 'configuration', risk: 'safe', tags: ['navigate'] },
	{ id: 'nav-8', command: 'edit <path>', description: 'Navigate into a config node', category: 'navigation', mode: 'configuration', risk: 'safe', tags: ['navigate', 'edit'] },
	{ id: 'nav-9', command: 'find command keyword <keyword>', description: 'Search for commands containing keyword', category: 'navigation', mode: 'both', risk: 'safe', tags: ['search', 'find'] },
	{ id: 'nav-10', command: 'set cli config-output-format <set|xml|json>', description: 'Set output format for show config', category: 'navigation', mode: 'operational', risk: 'safe', tags: ['output', 'format'] },
	{ id: 'nav-11', command: 'set cli pager <on|off>', description: 'Enable/disable output paging', category: 'navigation', mode: 'operational', risk: 'safe', tags: ['pager'] },
	{ id: 'nav-12', command: 'set cli scripting-mode <on|off>', description: 'Enable/disable scripting mode', category: 'navigation', mode: 'operational', risk: 'safe', tags: ['scripting'] },

	// ═══════════════════════════════════════════════════════════════
	// SYSTEM COMMANDS
	// ═══════════════════════════════════════════════════════════════
	{ id: 'sys-1', command: 'show system info', description: 'Display system information (model, serial, version)', category: 'system', mode: 'operational', risk: 'safe', tags: ['info', 'version', 'serial', 'model'] },
	{ id: 'sys-2', command: 'show system disk-space', description: 'Show disk usage', category: 'system', mode: 'operational', risk: 'safe', tags: ['disk', 'storage'] },
	{ id: 'sys-3', command: 'show system logdb-quota', description: 'Show log database quota usage', category: 'system', mode: 'operational', risk: 'safe', tags: ['logs', 'quota'] },
	{ id: 'sys-4', command: 'show system software status', description: 'Show installed software versions', category: 'system', mode: 'operational', risk: 'safe', tags: ['software', 'version'] },
	{ id: 'sys-5', command: 'show system resources', description: 'Show CPU, memory, load averages', category: 'system', mode: 'operational', risk: 'safe', tags: ['cpu', 'memory', 'resources', 'load'] },
	{ id: 'sys-6', command: 'show system environmentals', description: 'Show hardware environmentals (temp, fans, power)', category: 'system', mode: 'operational', risk: 'safe', tags: ['hardware', 'temperature', 'fans'] },
	{ id: 'sys-7', command: 'show system state', description: 'Show internal system state variables', category: 'system', mode: 'operational', risk: 'safe', tags: ['state', 'debug'] },
	{ id: 'sys-8', command: 'show system state filter <filter>', description: 'Filter system state output', category: 'system', mode: 'operational', risk: 'safe', tags: ['state', 'filter'] },
	{ id: 'sys-9', command: 'show system setting', description: 'Show all system settings', category: 'system', mode: 'operational', risk: 'safe', tags: ['settings'] },
	{ id: 'sys-10', command: 'show system setting session', description: 'Show session settings', category: 'system', mode: 'operational', risk: 'safe', tags: ['session', 'settings'] },
	{ id: 'sys-11', command: 'show system setting ctd', description: 'Show content detection settings', category: 'system', mode: 'operational', risk: 'safe', tags: ['ctd', 'content'] },
	{ id: 'sys-12', command: 'show system setting ssl-decrypt', description: 'Show SSL decryption settings', category: 'system', mode: 'operational', risk: 'safe', tags: ['ssl', 'decrypt'] },
	{ id: 'sys-13', command: 'show system files', description: 'List system files', category: 'system', mode: 'operational', risk: 'safe', tags: ['files'] },
	{ id: 'sys-14', command: 'show system raid detail', description: 'Show RAID status and details', category: 'system', mode: 'operational', risk: 'safe', tags: ['raid', 'disk'] },
	{ id: 'sys-15', command: 'show clock', description: 'Show current date and time', category: 'system', mode: 'operational', risk: 'safe', tags: ['time', 'clock', 'date'] },
	{ id: 'sys-16', command: 'show admins', description: 'Show logged in administrators', category: 'system', mode: 'operational', risk: 'safe', tags: ['admins', 'users'] },
	{ id: 'sys-17', command: 'show admins all', description: 'Show all administrator sessions', category: 'system', mode: 'operational', risk: 'safe', tags: ['admins', 'users'] },
	{ id: 'sys-18', command: 'show jobs all', description: 'Show all jobs', category: 'system', mode: 'operational', risk: 'safe', tags: ['jobs', 'tasks'] },
	{ id: 'sys-19', command: 'show jobs id <id>', description: 'Show specific job details', category: 'system', mode: 'operational', risk: 'safe', tags: ['jobs'] },
	{ id: 'sys-20', command: 'show jobs pending', description: 'Show pending jobs', category: 'system', mode: 'operational', risk: 'safe', tags: ['jobs'] },
	{ id: 'sys-21', command: 'show panorama-status', description: 'Show Panorama connection status', category: 'system', mode: 'operational', risk: 'safe', tags: ['panorama'] },

	// ═══════════════════════════════════════════════════════════════
	// HIGH AVAILABILITY
	// ═══════════════════════════════════════════════════════════════
	{ id: 'ha-1', command: 'show high-availability all', description: 'Show complete HA status', category: 'ha', mode: 'operational', risk: 'safe', tags: ['status', 'cluster'] },
	{ id: 'ha-2', command: 'show high-availability state', description: 'Show HA state (active/passive)', category: 'ha', mode: 'operational', risk: 'safe', tags: ['state'] },
	{ id: 'ha-3', command: 'show high-availability link-monitoring', description: 'Show link monitoring status', category: 'ha', mode: 'operational', risk: 'safe', tags: ['link', 'monitoring'] },
	{ id: 'ha-4', command: 'show high-availability path-monitoring', description: 'Show path monitoring status', category: 'ha', mode: 'operational', risk: 'safe', tags: ['path', 'monitoring'] },
	{ id: 'ha-5', command: 'show high-availability transitions', description: 'Show HA state transitions history', category: 'ha', mode: 'operational', risk: 'safe', tags: ['transitions', 'history', 'failover'] },
	{ id: 'ha-6', command: 'show high-availability virtual-address', description: 'Show HA virtual addresses', category: 'ha', mode: 'operational', risk: 'safe', tags: ['vip', 'virtual'] },
	{ id: 'ha-7', command: 'show high-availability interface ha1', description: 'Show HA1 control link status', category: 'ha', mode: 'operational', risk: 'safe', tags: ['ha1', 'interface'] },
	{ id: 'ha-8', command: 'show high-availability interface ha2', description: 'Show HA2 data link status', category: 'ha', mode: 'operational', risk: 'safe', tags: ['ha2', 'interface'] },
	{ id: 'ha-9', command: 'show high-availability interface ha3', description: 'Show HA3 packet forwarding status', category: 'ha', mode: 'operational', risk: 'safe', tags: ['ha3', 'interface'] },
	{ id: 'ha-10', command: 'request high-availability sync-to-remote running-config', description: 'Sync running config to peer', category: 'ha', mode: 'operational', risk: 'moderate', tags: ['sync', 'config'] },
	{ id: 'ha-11', command: 'request high-availability state suspend', description: 'Suspend local HA unit', category: 'ha', mode: 'operational', risk: 'high', tags: ['suspend', 'failover'] },
	{ id: 'ha-12', command: 'request high-availability state functional', description: 'Make local HA unit functional', category: 'ha', mode: 'operational', risk: 'moderate', tags: ['functional', 'resume'] },

	// ═══════════════════════════════════════════════════════════════
	// NETWORK & INTERFACES
	// ═══════════════════════════════════════════════════════════════
	{ id: 'net-1', command: 'show interface all', description: 'Show all interfaces', category: 'network', mode: 'operational', risk: 'safe', tags: ['interface', 'status'] },
	{ id: 'net-2', command: 'show interface <interface-name>', description: 'Show specific interface details', category: 'network', mode: 'operational', risk: 'safe', tags: ['interface'] },
	{ id: 'net-3', command: 'show interface management', description: 'Show management interface', category: 'network', mode: 'operational', risk: 'safe', tags: ['management', 'mgmt'] },
	{ id: 'net-4', command: 'show interface logical', description: 'Show logical interface info', category: 'network', mode: 'operational', risk: 'safe', tags: ['logical'] },
	{ id: 'net-5', command: 'show interface hardware', description: 'Show hardware interface info', category: 'network', mode: 'operational', risk: 'safe', tags: ['hardware'] },
	{ id: 'net-6', command: 'show arp all', description: 'Show ARP table', category: 'network', mode: 'operational', risk: 'safe', tags: ['arp', 'mac'] },
	{ id: 'net-7', command: 'show arp <interface>', description: 'Show ARP for specific interface', category: 'network', mode: 'operational', risk: 'safe', tags: ['arp'] },
	{ id: 'net-8', command: 'show mac all', description: 'Show MAC address table', category: 'network', mode: 'operational', risk: 'safe', tags: ['mac'] },
	{ id: 'net-9', command: 'show neighbor all', description: 'Show IPv6 neighbor table', category: 'network', mode: 'operational', risk: 'safe', tags: ['neighbor', 'ipv6', 'ndp'] },
	{ id: 'net-10', command: 'show routing route', description: 'Show routing table', category: 'network', mode: 'operational', risk: 'safe', tags: ['routing', 'route', 'fib'] },
	{ id: 'net-11', command: 'show routing route type <static|bgp|ospf|rip>', description: 'Show routes by type', category: 'network', mode: 'operational', risk: 'safe', tags: ['routing'] },
	{ id: 'net-12', command: 'show routing route destination <ip/mask>', description: 'Show route to destination', category: 'network', mode: 'operational', risk: 'safe', tags: ['routing'] },
	{ id: 'net-13', command: 'show routing route virtual-router <vr>', description: 'Show routes for virtual router', category: 'network', mode: 'operational', risk: 'safe', tags: ['routing', 'vr'] },
	{ id: 'net-14', command: 'show routing summary', description: 'Show routing summary', category: 'network', mode: 'operational', risk: 'safe', tags: ['routing'] },
	{ id: 'net-15', command: 'show routing fib', description: 'Show forwarding table', category: 'network', mode: 'operational', risk: 'safe', tags: ['fib', 'forwarding'] },
	{ id: 'net-16', command: 'show routing protocol bgp summary', description: 'Show BGP summary', category: 'network', mode: 'operational', risk: 'safe', tags: ['bgp'] },
	{ id: 'net-17', command: 'show routing protocol bgp peer', description: 'Show BGP peers', category: 'network', mode: 'operational', risk: 'safe', tags: ['bgp', 'peer'] },
	{ id: 'net-18', command: 'show routing protocol bgp loc-rib', description: 'Show BGP local RIB', category: 'network', mode: 'operational', risk: 'safe', tags: ['bgp', 'rib'] },
	{ id: 'net-19', command: 'show routing protocol ospf summary', description: 'Show OSPF summary', category: 'network', mode: 'operational', risk: 'safe', tags: ['ospf'] },
	{ id: 'net-20', command: 'show routing protocol ospf neighbor', description: 'Show OSPF neighbors', category: 'network', mode: 'operational', risk: 'safe', tags: ['ospf', 'neighbor'] },
	{ id: 'net-21', command: 'show routing protocol ospf interface', description: 'Show OSPF interfaces', category: 'network', mode: 'operational', risk: 'safe', tags: ['ospf'] },
	{ id: 'net-22', command: 'show routing protocol ospf dumplsdb', description: 'Show OSPF LSDB', category: 'network', mode: 'operational', risk: 'safe', tags: ['ospf', 'lsdb'] },
	{ id: 'net-23', command: 'show vlan all', description: 'Show all VLANs', category: 'network', mode: 'operational', risk: 'safe', tags: ['vlan'] },
	{ id: 'net-24', command: 'show dhcp server lease all', description: 'Show DHCP leases', category: 'network', mode: 'operational', risk: 'safe', tags: ['dhcp', 'lease'] },
	{ id: 'net-25', command: 'show dhcp client state all', description: 'Show DHCP client state', category: 'network', mode: 'operational', risk: 'safe', tags: ['dhcp', 'client'] },
	{ id: 'net-26', command: 'show dns-proxy cache all', description: 'Show DNS proxy cache', category: 'network', mode: 'operational', risk: 'safe', tags: ['dns', 'cache'] },
	{ id: 'net-27', command: 'show lldp neighbors all', description: 'Show LLDP neighbors', category: 'network', mode: 'operational', risk: 'safe', tags: ['lldp', 'cdp'] },
	{ id: 'net-28', command: 'show lacp aggregate-ethernet all', description: 'Show LACP aggregation status', category: 'network', mode: 'operational', risk: 'safe', tags: ['lacp', 'lag', 'aggregate'] },
	{ id: 'net-29', command: 'show zone all', description: 'Show all zones', category: 'network', mode: 'operational', risk: 'safe', tags: ['zone'] },
	{ id: 'net-30', command: 'show zone-protection zone <zone>', description: 'Show zone protection profile', category: 'network', mode: 'operational', risk: 'safe', tags: ['zone', 'protection'] },

	// ═══════════════════════════════════════════════════════════════
	// SESSION COMMANDS
	// ═══════════════════════════════════════════════════════════════
	{ id: 'sess-1', command: 'show session all', description: 'Show all active sessions', category: 'session', mode: 'operational', risk: 'safe', tags: ['connections', 'flows'] },
	{ id: 'sess-2', command: 'show session all filter source <ip>', description: 'Filter sessions by source IP', category: 'session', mode: 'operational', risk: 'safe', tags: ['filter'] },
	{ id: 'sess-3', command: 'show session all filter destination <ip>', description: 'Filter sessions by destination IP', category: 'session', mode: 'operational', risk: 'safe', tags: ['filter'] },
	{ id: 'sess-4', command: 'show session all filter application <app>', description: 'Filter sessions by application', category: 'session', mode: 'operational', risk: 'safe', tags: ['filter', 'app'] },
	{ id: 'sess-5', command: 'show session all filter from <zone> to <zone>', description: 'Filter sessions by zones', category: 'session', mode: 'operational', risk: 'safe', tags: ['filter', 'zone'] },
	{ id: 'sess-6', command: 'show session all filter dport <port>', description: 'Filter by destination port', category: 'session', mode: 'operational', risk: 'safe', tags: ['filter', 'port'] },
	{ id: 'sess-7', command: 'show session all filter nat yes', description: 'Show only NATed sessions', category: 'session', mode: 'operational', risk: 'safe', tags: ['nat'] },
	{ id: 'sess-8', command: 'show session all filter ssl-decrypt yes', description: 'Show decrypted sessions', category: 'session', mode: 'operational', risk: 'safe', tags: ['ssl', 'decrypt'] },
	{ id: 'sess-9', command: 'show session all count', description: 'Count total sessions', category: 'session', mode: 'operational', risk: 'safe', tags: ['count'] },
	{ id: 'sess-10', command: 'show session id <session-id>', description: 'Show specific session details', category: 'session', mode: 'operational', risk: 'safe', tags: ['detail'] },
	{ id: 'sess-11', command: 'show session info', description: 'Show session table info/utilization', category: 'session', mode: 'operational', risk: 'safe', tags: ['info', 'utilization'] },
	{ id: 'sess-12', command: 'show session meter', description: 'Show session rate/meter', category: 'session', mode: 'operational', risk: 'safe', tags: ['rate', 'cps'] },
	{ id: 'sess-13', command: 'clear session all', description: 'Clear all sessions', category: 'session', mode: 'operational', risk: 'high', tags: ['clear', 'disconnect'] },
	{ id: 'sess-14', command: 'clear session id <id>', description: 'Clear specific session', category: 'session', mode: 'operational', risk: 'moderate', tags: ['clear'] },
	{ id: 'sess-15', command: 'clear session all filter source <ip>', description: 'Clear sessions from source', category: 'session', mode: 'operational', risk: 'moderate', tags: ['clear', 'filter'] },

	// ═══════════════════════════════════════════════════════════════
	// POLICY & RULES
	// ═══════════════════════════════════════════════════════════════
	{ id: 'pol-1', command: 'show running security-policy', description: 'Show active security policy', category: 'policy', mode: 'operational', risk: 'safe', tags: ['security', 'rules'] },
	{ id: 'pol-2', command: 'show running nat-policy', description: 'Show active NAT policy', category: 'policy', mode: 'operational', risk: 'safe', tags: ['nat', 'rules'] },
	{ id: 'pol-3', command: 'show running pbf-policy', description: 'Show policy-based forwarding rules', category: 'policy', mode: 'operational', risk: 'safe', tags: ['pbf', 'routing'] },
	{ id: 'pol-4', command: 'show running qos-policy', description: 'Show QoS policy', category: 'policy', mode: 'operational', risk: 'safe', tags: ['qos'] },
	{ id: 'pol-5', command: 'show running dos-policy', description: 'Show DoS protection policy', category: 'policy', mode: 'operational', risk: 'safe', tags: ['dos', 'protection'] },
	{ id: 'pol-6', command: 'show running decryption-policy', description: 'Show SSL decryption policy', category: 'policy', mode: 'operational', risk: 'safe', tags: ['ssl', 'decryption'] },
	{ id: 'pol-7', command: 'show running authentication-policy', description: 'Show authentication policy', category: 'policy', mode: 'operational', risk: 'safe', tags: ['auth'] },
	{ id: 'pol-8', command: 'show running sdwan-policy', description: 'Show SD-WAN policy', category: 'policy', mode: 'operational', risk: 'safe', tags: ['sdwan'] },
	{ id: 'pol-9', command: 'show running application-override-policy', description: 'Show app override policy', category: 'policy', mode: 'operational', risk: 'safe', tags: ['app-override'] },
	{ id: 'pol-10', command: 'show rule-hit-count vsys vsys1 rule-base security rules all', description: 'Show security rule hit counts', category: 'policy', mode: 'operational', risk: 'safe', tags: ['hit-count', 'statistics'] },
	{ id: 'pol-11', command: 'show rule-hit-count vsys vsys1 rule-base security rules rule-name <name>', description: 'Show hit count for specific rule', category: 'policy', mode: 'operational', risk: 'safe', tags: ['hit-count'] },
	{ id: 'pol-12', command: 'show rule-hit-count vsys vsys1 rule-base nat rules all', description: 'Show NAT rule hit counts', category: 'policy', mode: 'operational', risk: 'safe', tags: ['nat', 'hit-count'] },

	// ═══════════════════════════════════════════════════════════════
	// THREATS & CONTENT
	// ═══════════════════════════════════════════════════════════════
	{ id: 'threat-1', command: 'show threat id <threat-id>', description: 'Show threat signature details', category: 'threats', mode: 'operational', risk: 'safe', tags: ['signature', 'ips'] },
	{ id: 'threat-2', command: 'show predefined application <app>', description: 'Show application details', category: 'threats', mode: 'operational', risk: 'safe', tags: ['application', 'app-id'] },
	{ id: 'threat-3', command: 'show predefined service', description: 'Show predefined services', category: 'threats', mode: 'operational', risk: 'safe', tags: ['service'] },
	{ id: 'threat-4', command: 'show predefined url-categories', description: 'Show URL categories', category: 'threats', mode: 'operational', risk: 'safe', tags: ['url', 'category'] },
	{ id: 'threat-5', command: 'show running application', description: 'Show active applications', category: 'threats', mode: 'operational', risk: 'safe', tags: ['application'] },
	{ id: 'threat-6', command: 'show running content-id-status', description: 'Show content-ID status', category: 'threats', mode: 'operational', risk: 'safe', tags: ['content'] },
	{ id: 'threat-7', command: 'show running url-filter', description: 'Show URL filtering status', category: 'threats', mode: 'operational', risk: 'safe', tags: ['url'] },
	{ id: 'threat-8', command: 'show wildfire status', description: 'Show WildFire status', category: 'threats', mode: 'operational', risk: 'safe', tags: ['wildfire'] },
	{ id: 'threat-9', command: 'show wildfire statistics', description: 'Show WildFire statistics', category: 'threats', mode: 'operational', risk: 'safe', tags: ['wildfire', 'stats'] },
	{ id: 'threat-10', command: 'show wildfire last <n> reports', description: 'Show recent WildFire reports', category: 'threats', mode: 'operational', risk: 'safe', tags: ['wildfire'] },

	// ═══════════════════════════════════════════════════════════════
	// LOGGING
	// ═══════════════════════════════════════════════════════════════
	{ id: 'log-1', command: 'show log traffic', description: 'Show traffic logs', category: 'logs', mode: 'operational', risk: 'safe', tags: ['traffic'] },
	{ id: 'log-2', command: 'show log traffic start-time equal <YYYY/MM/DD@HH:MM:SS>', description: 'Show traffic logs from time', category: 'logs', mode: 'operational', risk: 'safe', tags: ['traffic', 'time'] },
	{ id: 'log-3', command: 'show log traffic query equal <filter>', description: 'Filter traffic logs', category: 'logs', mode: 'operational', risk: 'safe', tags: ['traffic', 'filter'] },
	{ id: 'log-4', command: 'show log threat', description: 'Show threat logs', category: 'logs', mode: 'operational', risk: 'safe', tags: ['threat', 'ips'] },
	{ id: 'log-5', command: 'show log url', description: 'Show URL filtering logs', category: 'logs', mode: 'operational', risk: 'safe', tags: ['url'] },
	{ id: 'log-6', command: 'show log wildfire', description: 'Show WildFire logs', category: 'logs', mode: 'operational', risk: 'safe', tags: ['wildfire'] },
	{ id: 'log-7', command: 'show log data', description: 'Show data filtering logs', category: 'logs', mode: 'operational', risk: 'safe', tags: ['dlp', 'data'] },
	{ id: 'log-8', command: 'show log config', description: 'Show configuration logs', category: 'logs', mode: 'operational', risk: 'safe', tags: ['config', 'audit'] },
	{ id: 'log-9', command: 'show log system', description: 'Show system logs', category: 'logs', mode: 'operational', risk: 'safe', tags: ['system'] },
	{ id: 'log-10', command: 'show log alarm', description: 'Show alarm logs', category: 'logs', mode: 'operational', risk: 'safe', tags: ['alarm', 'alert'] },
	{ id: 'log-11', command: 'show log authentication', description: 'Show authentication logs', category: 'logs', mode: 'operational', risk: 'safe', tags: ['auth'] },
	{ id: 'log-12', command: 'show log globalprotect', description: 'Show GlobalProtect logs', category: 'logs', mode: 'operational', risk: 'safe', tags: ['gp'] },
	{ id: 'log-13', command: 'show log tunnel', description: 'Show tunnel logs', category: 'logs', mode: 'operational', risk: 'safe', tags: ['tunnel', 'vpn'] },
	{ id: 'log-14', command: 'show log decryption', description: 'Show decryption logs', category: 'logs', mode: 'operational', risk: 'safe', tags: ['ssl', 'decrypt'] },
	{ id: 'log-15', command: 'show log userid', description: 'Show User-ID logs', category: 'logs', mode: 'operational', risk: 'safe', tags: ['userid'] },
	{ id: 'log-16', command: 'less mp-log <logfile>', description: 'View management plane log file', category: 'logs', mode: 'operational', risk: 'safe', tags: ['mp', 'debug'] },
	{ id: 'log-17', command: 'tail follow yes mp-log <logfile>', description: 'Follow management plane log', category: 'logs', mode: 'operational', risk: 'safe', tags: ['tail', 'follow'] },
	{ id: 'log-18', command: 'grep pattern <regex> mp-log <logfile>', description: 'Search in log file', category: 'logs', mode: 'operational', risk: 'safe', tags: ['grep', 'search'] },

	// ═══════════════════════════════════════════════════════════════
	// VPN & IPSEC
	// ═══════════════════════════════════════════════════════════════
	{ id: 'vpn-1', command: 'show vpn ipsec-sa', description: 'Show IPSec security associations', category: 'vpn', mode: 'operational', risk: 'safe', tags: ['ipsec', 'sa'] },
	{ id: 'vpn-2', command: 'show vpn ipsec-sa tunnel <name>', description: 'Show specific tunnel SA', category: 'vpn', mode: 'operational', risk: 'safe', tags: ['ipsec', 'tunnel'] },
	{ id: 'vpn-3', command: 'show vpn ike-sa', description: 'Show IKE security associations', category: 'vpn', mode: 'operational', risk: 'safe', tags: ['ike', 'sa'] },
	{ id: 'vpn-4', command: 'show vpn ike-sa gateway <name>', description: 'Show IKE SA for gateway', category: 'vpn', mode: 'operational', risk: 'safe', tags: ['ike'] },
	{ id: 'vpn-5', command: 'show vpn flow', description: 'Show VPN flow statistics', category: 'vpn', mode: 'operational', risk: 'safe', tags: ['flow', 'stats'] },
	{ id: 'vpn-6', command: 'show vpn tunnel', description: 'Show VPN tunnels', category: 'vpn', mode: 'operational', risk: 'safe', tags: ['tunnel'] },
	{ id: 'vpn-7', command: 'show vpn gateway', description: 'Show VPN gateways', category: 'vpn', mode: 'operational', risk: 'safe', tags: ['gateway'] },
	{ id: 'vpn-8', command: 'debug ike stat', description: 'Show IKE debug statistics', category: 'vpn', mode: 'operational', risk: 'safe', tags: ['debug', 'ike'] },
	{ id: 'vpn-9', command: 'debug ipsec stat', description: 'Show IPSec debug statistics', category: 'vpn', mode: 'operational', risk: 'safe', tags: ['debug', 'ipsec'] },

	// ═══════════════════════════════════════════════════════════════
	// GLOBALPROTECT
	// ═══════════════════════════════════════════════════════════════
	{ id: 'gp-1', command: 'show global-protect-gateway current-user', description: 'Show connected GP users', category: 'globalprotect', mode: 'operational', risk: 'safe', tags: ['users', 'vpn'] },
	{ id: 'gp-2', command: 'show global-protect-gateway current-user gateway <gw>', description: 'Show users on specific gateway', category: 'globalprotect', mode: 'operational', risk: 'safe', tags: ['users'] },
	{ id: 'gp-3', command: 'show global-protect-gateway statistics', description: 'Show GP gateway statistics', category: 'globalprotect', mode: 'operational', risk: 'safe', tags: ['stats'] },
	{ id: 'gp-4', command: 'show global-protect-gateway flow', description: 'Show GP gateway flow info', category: 'globalprotect', mode: 'operational', risk: 'safe', tags: ['flow'] },
	{ id: 'gp-5', command: 'show global-protect-gateway previous-user', description: 'Show previous GP users', category: 'globalprotect', mode: 'operational', risk: 'safe', tags: ['users', 'history'] },
	{ id: 'gp-6', command: 'show global-protect-portal current-user', description: 'Show portal connected users', category: 'globalprotect', mode: 'operational', risk: 'safe', tags: ['portal', 'users'] },
	{ id: 'gp-7', command: 'show global-protect-portal statistics', description: 'Show portal statistics', category: 'globalprotect', mode: 'operational', risk: 'safe', tags: ['portal', 'stats'] },
	{ id: 'gp-8', command: 'show global-protect-satellite current-peer', description: 'Show satellite peers', category: 'globalprotect', mode: 'operational', risk: 'safe', tags: ['satellite', 'lsvpn'] },
	{ id: 'gp-9', command: 'request global-protect-client logout user <user> computer <computer> gateway <gw>', description: 'Log out GP user', category: 'globalprotect', mode: 'operational', risk: 'moderate', tags: ['logout', 'disconnect'] },

	// ═══════════════════════════════════════════════════════════════
	// USER-ID
	// ═══════════════════════════════════════════════════════════════
	{ id: 'uid-1', command: 'show user ip-user-mapping all', description: 'Show all IP-to-user mappings', category: 'userid', mode: 'operational', risk: 'safe', tags: ['mapping'] },
	{ id: 'uid-2', command: 'show user ip-user-mapping all type <GP|AD|CP>', description: 'Filter mappings by type', category: 'userid', mode: 'operational', risk: 'safe', tags: ['mapping', 'filter'] },
	{ id: 'uid-3', command: 'show user ip-user-mapping ip <ip>', description: 'Show mapping for specific IP', category: 'userid', mode: 'operational', risk: 'safe', tags: ['mapping'] },
	{ id: 'uid-4', command: 'show user group-mapping state all', description: 'Show group mapping status', category: 'userid', mode: 'operational', risk: 'safe', tags: ['group', 'ldap'] },
	{ id: 'uid-5', command: 'show user group-mapping statistics', description: 'Show group mapping stats', category: 'userid', mode: 'operational', risk: 'safe', tags: ['group', 'stats'] },
	{ id: 'uid-6', command: 'show user group name <group>', description: 'Show group members', category: 'userid', mode: 'operational', risk: 'safe', tags: ['group'] },
	{ id: 'uid-7', command: 'show user group list', description: 'List all groups', category: 'userid', mode: 'operational', risk: 'safe', tags: ['group'] },
	{ id: 'uid-8', command: 'show user user-id-agent state all', description: 'Show User-ID agent status', category: 'userid', mode: 'operational', risk: 'safe', tags: ['agent'] },
	{ id: 'uid-9', command: 'show user server-monitor state all', description: 'Show server monitor status', category: 'userid', mode: 'operational', risk: 'safe', tags: ['server', 'monitor'] },

	// ═══════════════════════════════════════════════════════════════
	// COUNTERS & STATISTICS
	// ═══════════════════════════════════════════════════════════════
	{ id: 'cnt-1', command: 'show counter global', description: 'Show all global counters', category: 'counters', mode: 'operational', risk: 'safe', tags: ['stats'] },
	{ id: 'cnt-2', command: 'show counter global filter delta yes', description: 'Show counter deltas', category: 'counters', mode: 'operational', risk: 'safe', tags: ['delta'] },
	{ id: 'cnt-3', command: 'show counter global filter severity drop', description: 'Show drop counters', category: 'counters', mode: 'operational', risk: 'safe', tags: ['drops'] },
	{ id: 'cnt-4', command: 'show counter global filter severity error', description: 'Show error counters', category: 'counters', mode: 'operational', risk: 'safe', tags: ['errors'] },
	{ id: 'cnt-5', command: 'show counter global filter category <category>', description: 'Filter by category (flow,tcp,session)', category: 'counters', mode: 'operational', risk: 'safe', tags: ['filter'] },
	{ id: 'cnt-6', command: 'show counter global filter packet-filter yes', description: 'Show packet filter counters', category: 'counters', mode: 'operational', risk: 'safe', tags: ['packet'] },
	{ id: 'cnt-7', command: 'show counter interface <interface>', description: 'Show interface counters', category: 'counters', mode: 'operational', risk: 'safe', tags: ['interface'] },
	{ id: 'cnt-8', command: 'show counter global name <counter-name>', description: 'Show specific counter', category: 'counters', mode: 'operational', risk: 'safe', tags: ['specific'] },
	{ id: 'cnt-9', command: 'clear counter all', description: 'Clear all counters', category: 'counters', mode: 'operational', risk: 'moderate', tags: ['clear'] },
	{ id: 'cnt-10', command: 'show running resource-monitor second', description: 'Show per-second resource usage', category: 'counters', mode: 'operational', risk: 'safe', tags: ['resources'] },
	{ id: 'cnt-11', command: 'show running resource-monitor minute', description: 'Show per-minute resource usage', category: 'counters', mode: 'operational', risk: 'safe', tags: ['resources'] },
	{ id: 'cnt-12', command: 'show running resource-monitor hour', description: 'Show hourly resource usage', category: 'counters', mode: 'operational', risk: 'safe', tags: ['resources'] },
	{ id: 'cnt-13', command: 'show running resource-monitor ingress-backlogs', description: 'Show ingress backlog info', category: 'counters', mode: 'operational', risk: 'safe', tags: ['backlog'] },
	{ id: 'cnt-14', command: 'show system statistics session', description: 'Show session statistics', category: 'counters', mode: 'operational', risk: 'safe', tags: ['session'] },
	{ id: 'cnt-15', command: 'show system statistics application', description: 'Show application statistics', category: 'counters', mode: 'operational', risk: 'safe', tags: ['application'] },

	// ═══════════════════════════════════════════════════════════════
	// REQUEST COMMANDS
	// ═══════════════════════════════════════════════════════════════
	{ id: 'req-1', command: 'request restart system', description: 'Restart the entire system', category: 'request', mode: 'operational', risk: 'high', tags: ['reboot'] },
	{ id: 'req-2', command: 'request shutdown system', description: 'Shutdown the system', category: 'request', mode: 'operational', risk: 'high', tags: ['shutdown'] },
	{ id: 'req-3', command: 'request restart dataplane', description: 'Restart dataplane only', category: 'request', mode: 'operational', risk: 'high', tags: ['restart'] },
	{ id: 'req-4', command: 'request restart management-plane', description: 'Restart management plane', category: 'request', mode: 'operational', risk: 'moderate', tags: ['restart'] },
	{ id: 'req-5', command: 'request system software info', description: 'Show available software', category: 'request', mode: 'operational', risk: 'safe', tags: ['software'] },
	{ id: 'req-6', command: 'request system software check', description: 'Check for software updates', category: 'request', mode: 'operational', risk: 'safe', tags: ['update'] },
	{ id: 'req-7', command: 'request system software download version <version>', description: 'Download PAN-OS version', category: 'request', mode: 'operational', risk: 'safe', tags: ['download'] },
	{ id: 'req-8', command: 'request system software install version <version>', description: 'Install PAN-OS version', category: 'request', mode: 'operational', risk: 'high', tags: ['install', 'upgrade'] },
	{ id: 'req-9', command: 'request content upgrade check', description: 'Check for content updates', category: 'request', mode: 'operational', risk: 'safe', tags: ['content'] },
	{ id: 'req-10', command: 'request content upgrade download latest', description: 'Download latest content', category: 'request', mode: 'operational', risk: 'safe', tags: ['content', 'download'] },
	{ id: 'req-11', command: 'request content upgrade install version <version>', description: 'Install content update', category: 'request', mode: 'operational', risk: 'moderate', tags: ['content', 'install'] },
	{ id: 'req-12', command: 'request anti-virus upgrade check', description: 'Check for AV updates', category: 'request', mode: 'operational', risk: 'safe', tags: ['antivirus'] },
	{ id: 'req-13', command: 'request anti-virus upgrade download latest', description: 'Download latest AV', category: 'request', mode: 'operational', risk: 'safe', tags: ['antivirus'] },
	{ id: 'req-14', command: 'request wildfire upgrade check', description: 'Check WildFire updates', category: 'request', mode: 'operational', risk: 'safe', tags: ['wildfire'] },
	{ id: 'req-15', command: 'request tech-support dump', description: 'Generate tech support file', category: 'request', mode: 'operational', risk: 'safe', tags: ['support', 'dump'] },
	{ id: 'req-16', command: 'request stats dump', description: 'Generate statistics dump', category: 'request', mode: 'operational', risk: 'safe', tags: ['stats', 'dump'] },
	{ id: 'req-17', command: 'request system disk-usage cleanup threshold <pct>', description: 'Clean up disk space', category: 'request', mode: 'operational', risk: 'moderate', tags: ['disk', 'cleanup'] },
	{ id: 'req-18', command: 'request config-lock add comment <comment>', description: 'Acquire config lock', category: 'request', mode: 'operational', risk: 'safe', tags: ['lock'] },
	{ id: 'req-19', command: 'request config-lock remove', description: 'Release config lock', category: 'request', mode: 'operational', risk: 'safe', tags: ['lock'] },
	{ id: 'req-20', command: 'request clear-log traffic', description: 'Clear traffic logs', category: 'request', mode: 'operational', risk: 'moderate', tags: ['logs', 'clear'] },
	{ id: 'req-21', command: 'request clear-log threat', description: 'Clear threat logs', category: 'request', mode: 'operational', risk: 'moderate', tags: ['logs', 'clear'] },

	// ═══════════════════════════════════════════════════════════════
	// TEST COMMANDS
	// ═══════════════════════════════════════════════════════════════
	{ id: 'test-1', command: 'test security-policy-match source <ip> destination <ip> protocol <num> application <app> from <zone> to <zone> destination-port <port>', description: 'Test security policy match', category: 'test', mode: 'operational', risk: 'safe', tags: ['policy', 'match'] },
	{ id: 'test-2', command: 'test nat-policy-match source <ip> destination <ip> protocol <num> from <zone> to <zone> destination-port <port>', description: 'Test NAT policy match', category: 'test', mode: 'operational', risk: 'safe', tags: ['nat', 'match'] },
	{ id: 'test-3', command: 'test pbf-policy-match source <ip> destination <ip> protocol <num> from <zone> to <zone> destination-port <port>', description: 'Test PBF policy match', category: 'test', mode: 'operational', risk: 'safe', tags: ['pbf', 'match'] },
	{ id: 'test-4', command: 'test decryption-policy-match source <ip> destination <ip> from <zone> to <zone> destination-port <port>', description: 'Test decryption policy match', category: 'test', mode: 'operational', risk: 'safe', tags: ['ssl', 'match'] },
	{ id: 'test-5', command: 'test authentication-policy-match source <ip> destination <ip> from <zone> to <zone>', description: 'Test auth policy match', category: 'test', mode: 'operational', risk: 'safe', tags: ['auth', 'match'] },
	{ id: 'test-6', command: 'test routing fib-lookup virtual-router <vr> ip <ip>', description: 'Test routing lookup', category: 'test', mode: 'operational', risk: 'safe', tags: ['routing', 'fib'] },
	{ id: 'test-7', command: 'test url-info-cloud <url>', description: 'Test URL categorization (cloud)', category: 'test', mode: 'operational', risk: 'safe', tags: ['url', 'category'] },
	{ id: 'test-8', command: 'test url-info-host <url>', description: 'Test URL categorization (local)', category: 'test', mode: 'operational', risk: 'safe', tags: ['url', 'category'] },
	{ id: 'test-9', command: 'test wildfire registration', description: 'Test WildFire connectivity', category: 'test', mode: 'operational', risk: 'safe', tags: ['wildfire'] },
	{ id: 'test-10', command: 'test authentication authentication-profile <profile> username <user> password', description: 'Test authentication', category: 'test', mode: 'operational', risk: 'safe', tags: ['auth', 'ldap', 'radius'] },
	{ id: 'test-11', command: 'test user-id-agent <agent>', description: 'Test User-ID agent', category: 'test', mode: 'operational', risk: 'safe', tags: ['userid', 'agent'] },
	{ id: 'test-12', command: 'test cp-policy-match source <ip> from <zone>', description: 'Test captive portal match', category: 'test', mode: 'operational', risk: 'safe', tags: ['captive', 'portal'] },

	// ═══════════════════════════════════════════════════════════════
	// DEBUG COMMANDS
	// ═══════════════════════════════════════════════════════════════
	{ id: 'dbg-1', command: 'debug dataplane packet-diag set filter match <filter>', description: 'Set packet filter for capture', category: 'debug', mode: 'operational', risk: 'safe', tags: ['packet', 'filter'] },
	{ id: 'dbg-2', command: 'debug dataplane packet-diag set filter on', description: 'Enable packet filter', category: 'debug', mode: 'operational', risk: 'safe', tags: ['packet', 'filter'] },
	{ id: 'dbg-3', command: 'debug dataplane packet-diag set log feature flow basic', description: 'Enable basic flow logging', category: 'debug', mode: 'operational', risk: 'safe', tags: ['flow', 'log'] },
	{ id: 'dbg-4', command: 'debug dataplane packet-diag set log feature flow all', description: 'Enable all flow logging', category: 'debug', mode: 'operational', risk: 'safe', tags: ['flow', 'log'] },
	{ id: 'dbg-5', command: 'debug dataplane packet-diag set capture stage receive file rx.pcap', description: 'Capture received packets', category: 'debug', mode: 'operational', risk: 'safe', tags: ['pcap', 'capture'] },
	{ id: 'dbg-6', command: 'debug dataplane packet-diag set capture stage transmit file tx.pcap', description: 'Capture transmitted packets', category: 'debug', mode: 'operational', risk: 'safe', tags: ['pcap', 'capture'] },
	{ id: 'dbg-7', command: 'debug dataplane packet-diag set capture stage firewall file fw.pcap', description: 'Capture firewall stage', category: 'debug', mode: 'operational', risk: 'safe', tags: ['pcap', 'capture'] },
	{ id: 'dbg-8', command: 'debug dataplane packet-diag set capture stage drop file dp.pcap', description: 'Capture dropped packets', category: 'debug', mode: 'operational', risk: 'safe', tags: ['pcap', 'drop'] },
	{ id: 'dbg-9', command: 'debug dataplane packet-diag set capture on', description: 'Start packet capture', category: 'debug', mode: 'operational', risk: 'safe', tags: ['capture', 'start'] },
	{ id: 'dbg-10', command: 'debug dataplane packet-diag set capture off', description: 'Stop packet capture', category: 'debug', mode: 'operational', risk: 'safe', tags: ['capture', 'stop'] },
	{ id: 'dbg-11', command: 'debug dataplane packet-diag clear all', description: 'Clear all packet diag settings', category: 'debug', mode: 'operational', risk: 'safe', tags: ['clear'] },
	{ id: 'dbg-12', command: 'debug dataplane packet-diag show counter', description: 'Show packet diag counters', category: 'debug', mode: 'operational', risk: 'safe', tags: ['counter'] },
	{ id: 'dbg-13', command: 'debug dataplane packet-diag dump', description: 'Dump packet diagnostic logs', category: 'debug', mode: 'operational', risk: 'safe', tags: ['dump'] },
	{ id: 'dbg-14', command: 'debug dataplane packet-diag show setting', description: 'Show packet diag settings', category: 'debug', mode: 'operational', risk: 'safe', tags: ['settings'] },
	{ id: 'dbg-15', command: 'debug dataplane pool statistics', description: 'Show dataplane pool stats', category: 'debug', mode: 'operational', risk: 'safe', tags: ['pool'] },
	{ id: 'dbg-16', command: 'debug ike global on <level>', description: 'Enable IKE debugging', category: 'debug', mode: 'operational', risk: 'safe', tags: ['ike'] },
	{ id: 'dbg-17', command: 'debug ike global off', description: 'Disable IKE debugging', category: 'debug', mode: 'operational', risk: 'safe', tags: ['ike'] },
	{ id: 'dbg-18', command: 'debug ipsec global on <level>', description: 'Enable IPSec debugging', category: 'debug', mode: 'operational', risk: 'safe', tags: ['ipsec'] },

	// ═══════════════════════════════════════════════════════════════
	// NETWORK UTILITIES
	// ═══════════════════════════════════════════════════════════════
	{ id: 'util-1', command: 'ping host <ip-or-hostname>', description: 'Ping a host', category: 'netutil', mode: 'operational', risk: 'safe', tags: ['connectivity'] },
	{ id: 'util-2', command: 'ping source <source-ip> host <ip>', description: 'Ping from source IP', category: 'netutil', mode: 'operational', risk: 'safe', tags: ['connectivity'] },
	{ id: 'util-3', command: 'ping count <count> host <ip>', description: 'Ping with count', category: 'netutil', mode: 'operational', risk: 'safe', tags: ['connectivity'] },
	{ id: 'util-4', command: 'ping size <size> host <ip>', description: 'Ping with size', category: 'netutil', mode: 'operational', risk: 'safe', tags: ['connectivity'] },
	{ id: 'util-5', command: 'ping do-not-fragment host <ip>', description: 'Ping with DF bit', category: 'netutil', mode: 'operational', risk: 'safe', tags: ['mtu'] },
	{ id: 'util-6', command: 'traceroute host <ip>', description: 'Traceroute to host', category: 'netutil', mode: 'operational', risk: 'safe', tags: ['trace', 'path'] },
	{ id: 'util-7', command: 'traceroute source <source-ip> host <ip>', description: 'Traceroute from source', category: 'netutil', mode: 'operational', risk: 'safe', tags: ['trace'] },
	{ id: 'util-8', command: 'mtr host <ip>', description: 'MTR to host', category: 'netutil', mode: 'operational', risk: 'safe', tags: ['mtr', 'trace'] },
	{ id: 'util-9', command: 'ssh host <ip>', description: 'SSH to host', category: 'netutil', mode: 'operational', risk: 'safe', tags: ['ssh'] },
	{ id: 'util-10', command: 'ssh host <ip> port <port>', description: 'SSH to host on port', category: 'netutil', mode: 'operational', risk: 'safe', tags: ['ssh'] },
	{ id: 'util-11', command: 'telnet host <ip> port <port>', description: 'Telnet to host', category: 'netutil', mode: 'operational', risk: 'safe', tags: ['telnet'] },

	// ═══════════════════════════════════════════════════════════════
	// COMMIT & CONFIG MANAGEMENT
	// ═══════════════════════════════════════════════════════════════
	{ id: 'cmt-1', command: 'commit', description: 'Commit pending changes', category: 'commit', mode: 'configuration', risk: 'moderate', tags: ['save'] },
	{ id: 'cmt-2', command: 'commit description <desc>', description: 'Commit with description', category: 'commit', mode: 'configuration', risk: 'moderate', tags: ['save'] },
	{ id: 'cmt-3', command: 'commit force', description: 'Force commit ignoring warnings', category: 'commit', mode: 'configuration', risk: 'high', tags: ['force'] },
	{ id: 'cmt-4', command: 'commit partial admin <admin>', description: 'Commit changes by admin', category: 'commit', mode: 'configuration', risk: 'moderate', tags: ['partial'] },
	{ id: 'cmt-5', command: 'validate', description: 'Validate configuration', category: 'commit', mode: 'configuration', risk: 'safe', tags: ['check'] },
	{ id: 'cmt-6', command: 'validate full', description: 'Full validation', category: 'commit', mode: 'configuration', risk: 'safe', tags: ['check'] },
	{ id: 'cmt-7', command: 'revert config', description: 'Revert to last committed', category: 'commit', mode: 'configuration', risk: 'moderate', tags: ['rollback'] },
	{ id: 'cmt-8', command: 'save config to <filename>', description: 'Save config to file', category: 'commit', mode: 'configuration', risk: 'safe', tags: ['backup'] },
	{ id: 'cmt-9', command: 'load config from <filename>', description: 'Load config from file', category: 'commit', mode: 'configuration', risk: 'moderate', tags: ['restore'] },
	{ id: 'cmt-10', command: 'load config last-saved', description: 'Load last saved config', category: 'commit', mode: 'configuration', risk: 'moderate', tags: ['restore'] },
	{ id: 'cmt-11', command: 'show config running', description: 'Show running configuration', category: 'commit', mode: 'operational', risk: 'safe', tags: ['show'] },
	{ id: 'cmt-12', command: 'show config candidate', description: 'Show candidate configuration', category: 'commit', mode: 'operational', risk: 'safe', tags: ['show'] },
	{ id: 'cmt-13', command: 'show config diff running candidate', description: 'Show config differences', category: 'commit', mode: 'operational', risk: 'safe', tags: ['diff'] },
	{ id: 'cmt-14', command: 'export configuration', description: 'Export configuration', category: 'commit', mode: 'operational', risk: 'safe', tags: ['backup'] },
	{ id: 'cmt-15', command: 'export device-state', description: 'Export device state', category: 'commit', mode: 'operational', risk: 'safe', tags: ['backup'] },
	{ id: 'cmt-16', command: 'export tech-support', description: 'Export tech support bundle', category: 'commit', mode: 'operational', risk: 'safe', tags: ['support'] },

	// ═══════════════════════════════════════════════════════════════
	// FILE OPERATIONS
	// ═══════════════════════════════════════════════════════════════
	{ id: 'file-1', command: 'scp import configuration from <user@host:path>', description: 'Import config via SCP', category: 'files', mode: 'operational', risk: 'moderate', tags: ['scp', 'import'] },
	{ id: 'file-2', command: 'scp export configuration to <user@host:path>', description: 'Export config via SCP', category: 'files', mode: 'operational', risk: 'safe', tags: ['scp', 'export'] },
	{ id: 'file-3', command: 'scp import software from <user@host:path>', description: 'Import software via SCP', category: 'files', mode: 'operational', risk: 'moderate', tags: ['scp', 'software'] },
	{ id: 'file-4', command: 'scp export tech-support to <user@host:path>', description: 'Export tech support via SCP', category: 'files', mode: 'operational', risk: 'safe', tags: ['scp', 'support'] },
	{ id: 'file-5', command: 'scp export filter-pcap to <user@host:path>', description: 'Export packet captures', category: 'files', mode: 'operational', risk: 'safe', tags: ['scp', 'pcap'] },
	{ id: 'file-6', command: 'scp import certificate from <user@host:path>', description: 'Import certificate via SCP', category: 'files', mode: 'operational', risk: 'moderate', tags: ['scp', 'cert'] },
	{ id: 'file-7', command: 'tftp import configuration from <host> file <filename>', description: 'Import config via TFTP', category: 'files', mode: 'operational', risk: 'moderate', tags: ['tftp'] },
	{ id: 'file-8', command: 'tftp export configuration to <host> file <filename>', description: 'Export config via TFTP', category: 'files', mode: 'operational', risk: 'safe', tags: ['tftp'] },

	// ═══════════════════════════════════════════════════════════════
	// CERTIFICATES
	// ═══════════════════════════════════════════════════════════════
	{ id: 'cert-1', command: 'show sslmgr-store certificate', description: 'Show all certificates', category: 'certificates', mode: 'operational', risk: 'safe', tags: ['list'] },
	{ id: 'cert-2', command: 'show sslmgr-store certificate name <name>', description: 'Show specific certificate', category: 'certificates', mode: 'operational', risk: 'safe', tags: ['detail'] },
	{ id: 'cert-3', command: 'show sslmgr-store crl', description: 'Show certificate revocation lists', category: 'certificates', mode: 'operational', risk: 'safe', tags: ['crl'] },
	{ id: 'cert-4', command: 'request certificate generate signed-by <CA> certificate-name <name> name <cn> algorithm <RSA|ECDSA>', description: 'Generate certificate', category: 'certificates', mode: 'operational', risk: 'moderate', tags: ['generate'] },
	{ id: 'cert-5', command: 'request certificate import certificate-name <name> format <pem|pkcs12> certificate-file <path>', description: 'Import certificate', category: 'certificates', mode: 'operational', risk: 'moderate', tags: ['import'] },
	{ id: 'cert-6', command: 'request certificate export certificate-name <name> format <pem|pkcs12>', description: 'Export certificate', category: 'certificates', mode: 'operational', risk: 'safe', tags: ['export'] },

	// ═══════════════════════════════════════════════════════════════
	// LICENSING
	// ═══════════════════════════════════════════════════════════════
	{ id: 'lic-1', command: 'request license info', description: 'Show license information', category: 'license', mode: 'operational', risk: 'safe', tags: ['info'] },
	{ id: 'lic-2', command: 'request license fetch', description: 'Fetch licenses from server', category: 'license', mode: 'operational', risk: 'safe', tags: ['fetch', 'activate'] },
	{ id: 'lic-3', command: 'request license deactivate VM-Capacity mode <auto|manual>', description: 'Deactivate VM license', category: 'license', mode: 'operational', risk: 'high', tags: ['deactivate'] },
	{ id: 'lic-4', command: 'request license api-key set key <api-key>', description: 'Set license API key', category: 'license', mode: 'operational', risk: 'safe', tags: ['api-key'] },

	// ═══════════════════════════════════════════════════════════════
	// PANORAMA-SPECIFIC
	// ═══════════════════════════════════════════════════════════════
	{ id: 'pan-1', command: 'show devices connected', description: 'Show connected devices', category: 'panorama', mode: 'operational', risk: 'safe', tags: ['devices'] },
	{ id: 'pan-2', command: 'show devices all', description: 'Show all managed devices', category: 'panorama', mode: 'operational', risk: 'safe', tags: ['devices'] },
	{ id: 'pan-3', command: 'show devicegroups', description: 'Show device groups', category: 'panorama', mode: 'operational', risk: 'safe', tags: ['dg'] },
	{ id: 'pan-4', command: 'show templates', description: 'Show templates', category: 'panorama', mode: 'operational', risk: 'safe', tags: ['template'] },
	{ id: 'pan-5', command: 'commit-all shared-policy device-group <dg>', description: 'Push to device group', category: 'panorama', mode: 'configuration', risk: 'moderate', tags: ['push'] },
	{ id: 'pan-6', command: 'commit-all template template-name <template>', description: 'Push template', category: 'panorama', mode: 'configuration', risk: 'moderate', tags: ['push'] },
	{ id: 'pan-7', command: 'request batch software download devices <serial-list> version <version>', description: 'Batch software download', category: 'panorama', mode: 'operational', risk: 'safe', tags: ['batch', 'software'] },
	{ id: 'pan-8', command: 'request batch software install devices <serial-list> version <version>', description: 'Batch software install', category: 'panorama', mode: 'operational', risk: 'high', tags: ['batch', 'upgrade'] },

	// ═══════════════════════════════════════════════════════════════
	// SD-WAN
	// ═══════════════════════════════════════════════════════════════
	{ id: 'sdwan-1', command: 'show sdwan connection all', description: 'Show all SD-WAN connections', category: 'network', mode: 'operational', risk: 'safe', tags: ['sdwan'] },
	{ id: 'sdwan-2', command: 'show sdwan interface', description: 'Show SD-WAN interfaces', category: 'network', mode: 'operational', risk: 'safe', tags: ['sdwan'] },
	{ id: 'sdwan-3', command: 'show sdwan path-quality', description: 'Show SD-WAN path quality', category: 'network', mode: 'operational', risk: 'safe', tags: ['sdwan', 'quality'] },
	{ id: 'sdwan-4', command: 'show sdwan traffic-distribution', description: 'Show SD-WAN traffic distribution', category: 'network', mode: 'operational', risk: 'safe', tags: ['sdwan'] },

	// ═══════════════════════════════════════════════════════════════
	// CONFIG: DEVICE
	// ═══════════════════════════════════════════════════════════════
	{ id: 'cfg-dev-1', command: 'set deviceconfig system hostname <name>', description: 'Set hostname', category: 'config-device', mode: 'configuration', risk: 'safe', tags: ['hostname'] },
	{ id: 'cfg-dev-2', command: 'set deviceconfig system domain <domain>', description: 'Set domain', category: 'config-device', mode: 'configuration', risk: 'safe', tags: ['domain'] },
	{ id: 'cfg-dev-3', command: 'set deviceconfig system ip-address <ip>', description: 'Set management IP', category: 'config-device', mode: 'configuration', risk: 'moderate', tags: ['mgmt', 'ip'] },
	{ id: 'cfg-dev-4', command: 'set deviceconfig system netmask <mask>', description: 'Set management netmask', category: 'config-device', mode: 'configuration', risk: 'moderate', tags: ['mgmt'] },
	{ id: 'cfg-dev-5', command: 'set deviceconfig system default-gateway <ip>', description: 'Set default gateway', category: 'config-device', mode: 'configuration', risk: 'moderate', tags: ['gateway'] },
	{ id: 'cfg-dev-6', command: 'set deviceconfig system dns-setting servers primary <ip>', description: 'Set primary DNS', category: 'config-device', mode: 'configuration', risk: 'safe', tags: ['dns'] },
	{ id: 'cfg-dev-7', command: 'set deviceconfig system ntp-servers primary-ntp-server ntp-server-address <ip>', description: 'Set NTP server', category: 'config-device', mode: 'configuration', risk: 'safe', tags: ['ntp', 'time'] },
	{ id: 'cfg-dev-8', command: 'set deviceconfig system timezone <timezone>', description: 'Set timezone', category: 'config-device', mode: 'configuration', risk: 'safe', tags: ['time'] },
	{ id: 'cfg-dev-9', command: 'set deviceconfig system panorama-server <ip>', description: 'Set Panorama server', category: 'config-device', mode: 'configuration', risk: 'safe', tags: ['panorama'] },
	{ id: 'cfg-dev-10', command: 'set deviceconfig system login-banner <text>', description: 'Set login banner', category: 'config-device', mode: 'configuration', risk: 'safe', tags: ['banner'] },

	// ═══════════════════════════════════════════════════════════════
	// CONFIG: NETWORK
	// ═══════════════════════════════════════════════════════════════
	{ id: 'cfg-net-1', command: 'set network interface ethernet <eth1/X> layer3 ip <ip/mask>', description: 'Set interface IP', category: 'config-network', mode: 'configuration', risk: 'moderate', tags: ['interface', 'ip'] },
	{ id: 'cfg-net-2', command: 'set network interface ethernet <eth1/X> layer3 mtu <mtu>', description: 'Set interface MTU', category: 'config-network', mode: 'configuration', risk: 'safe', tags: ['interface', 'mtu'] },
	{ id: 'cfg-net-3', command: 'set network interface ethernet <eth1/X> layer3 interface-management-profile <profile>', description: 'Set mgmt profile', category: 'config-network', mode: 'configuration', risk: 'safe', tags: ['interface'] },
	{ id: 'cfg-net-4', command: 'set network interface ethernet <eth1/X> link-speed <auto|10|100|1000>', description: 'Set link speed', category: 'config-network', mode: 'configuration', risk: 'safe', tags: ['interface', 'speed'] },
	{ id: 'cfg-net-5', command: 'set network interface loopback units <loopback.X> ip <ip/mask>', description: 'Configure loopback', category: 'config-network', mode: 'configuration', risk: 'safe', tags: ['loopback'] },
	{ id: 'cfg-net-6', command: 'set network interface tunnel units <tunnel.X> ip <ip/mask>', description: 'Configure tunnel interface', category: 'config-network', mode: 'configuration', risk: 'safe', tags: ['tunnel'] },
	{ id: 'cfg-net-7', command: 'set network virtual-router <vr> interface <interface-list>', description: 'Add interfaces to VR', category: 'config-network', mode: 'configuration', risk: 'safe', tags: ['vr', 'routing'] },
	{ id: 'cfg-net-8', command: 'set network virtual-router <vr> routing-table ip static-route <name> destination <ip/mask> nexthop ip-address <ip>', description: 'Add static route', category: 'config-network', mode: 'configuration', risk: 'safe', tags: ['route', 'static'] },
	{ id: 'cfg-net-9', command: 'set zone <zone> network layer3 <interface-list>', description: 'Add interfaces to zone', category: 'config-network', mode: 'configuration', risk: 'safe', tags: ['zone'] },
	{ id: 'cfg-net-10', command: 'set zone <zone> enable-user-identification yes', description: 'Enable User-ID on zone', category: 'config-network', mode: 'configuration', risk: 'safe', tags: ['zone', 'userid'] },

	// ═══════════════════════════════════════════════════════════════
	// CONFIG: POLICY
	// ═══════════════════════════════════════════════════════════════
	{ id: 'cfg-pol-1', command: 'set rulebase security rules <name> from <zone> to <zone> source <any|addr> destination <any|addr> application <app> service <svc> action <allow|deny>', description: 'Create security rule', category: 'config-policy', mode: 'configuration', risk: 'safe', tags: ['security', 'rule'] },
	{ id: 'cfg-pol-2', command: 'set rulebase security rules <name> profile-setting group <profile-group>', description: 'Apply profile group to rule', category: 'config-policy', mode: 'configuration', risk: 'safe', tags: ['profile'] },
	{ id: 'cfg-pol-3', command: 'set rulebase security rules <name> log-end yes', description: 'Enable logging', category: 'config-policy', mode: 'configuration', risk: 'safe', tags: ['logging'] },
	{ id: 'cfg-pol-4', command: 'set rulebase security rules <name> disabled yes', description: 'Disable rule', category: 'config-policy', mode: 'configuration', risk: 'safe', tags: ['disable'] },
	{ id: 'cfg-pol-5', command: 'move rulebase security rules <name> top', description: 'Move rule to top', category: 'config-policy', mode: 'configuration', risk: 'safe', tags: ['move', 'order'] },
	{ id: 'cfg-pol-6', command: 'move rulebase security rules <name> before <other-rule>', description: 'Move rule before another', category: 'config-policy', mode: 'configuration', risk: 'safe', tags: ['move', 'order'] },
	{ id: 'cfg-pol-7', command: 'set rulebase nat rules <name> from <zone> to <zone> source <addr> destination <addr> source-translation dynamic-ip-and-port interface-address interface <if>', description: 'Create NAT rule (PAT)', category: 'config-policy', mode: 'configuration', risk: 'safe', tags: ['nat'] },
	{ id: 'cfg-pol-8', command: 'set rulebase nat rules <name> destination-translation translated-address <ip> translated-port <port>', description: 'Set DNAT translation', category: 'config-policy', mode: 'configuration', risk: 'safe', tags: ['nat', 'dnat'] },

	// ═══════════════════════════════════════════════════════════════
	// CONFIG: OBJECTS
	// ═══════════════════════════════════════════════════════════════
	{ id: 'cfg-obj-1', command: 'set address <name> ip-netmask <ip/mask>', description: 'Create address object', category: 'config-objects', mode: 'configuration', risk: 'safe', tags: ['address'] },
	{ id: 'cfg-obj-2', command: 'set address <name> ip-range <start>-<end>', description: 'Create IP range object', category: 'config-objects', mode: 'configuration', risk: 'safe', tags: ['address', 'range'] },
	{ id: 'cfg-obj-3', command: 'set address <name> fqdn <domain>', description: 'Create FQDN object', category: 'config-objects', mode: 'configuration', risk: 'safe', tags: ['address', 'fqdn'] },
	{ id: 'cfg-obj-4', command: 'set address-group <name> static <address-list>', description: 'Create static address group', category: 'config-objects', mode: 'configuration', risk: 'safe', tags: ['address', 'group'] },
	{ id: 'cfg-obj-5', command: 'set address-group <name> dynamic filter <tag-filter>', description: 'Create dynamic address group', category: 'config-objects', mode: 'configuration', risk: 'safe', tags: ['dag'] },
	{ id: 'cfg-obj-6', command: 'set service <name> protocol tcp port <port>', description: 'Create TCP service', category: 'config-objects', mode: 'configuration', risk: 'safe', tags: ['service', 'tcp'] },
	{ id: 'cfg-obj-7', command: 'set service <name> protocol udp port <port>', description: 'Create UDP service', category: 'config-objects', mode: 'configuration', risk: 'safe', tags: ['service', 'udp'] },
	{ id: 'cfg-obj-8', command: 'set service-group <name> members <service-list>', description: 'Create service group', category: 'config-objects', mode: 'configuration', risk: 'safe', tags: ['service', 'group'] },
	{ id: 'cfg-obj-9', command: 'set tag <name> color <color>', description: 'Create tag', category: 'config-objects', mode: 'configuration', risk: 'safe', tags: ['tag'] },
	{ id: 'cfg-obj-10', command: 'set external-list <name> type ip url <url>', description: 'Create EDL', category: 'config-objects', mode: 'configuration', risk: 'safe', tags: ['edl'] },

	// ═══════════════════════════════════════════════════════════════
	// CONFIG: PROFILES
	// ═══════════════════════════════════════════════════════════════
	{ id: 'cfg-prf-1', command: 'set profiles virus <name> decoder <decoder> action <alert|drop|reset>', description: 'Configure antivirus profile', category: 'config-profiles', mode: 'configuration', risk: 'safe', tags: ['av', 'antivirus'] },
	{ id: 'cfg-prf-2', command: 'set profiles spyware <name> rules <rule> severity <sev> action <action>', description: 'Configure anti-spyware rule', category: 'config-profiles', mode: 'configuration', risk: 'safe', tags: ['spyware', 'ips'] },
	{ id: 'cfg-prf-3', command: 'set profiles vulnerability <name> rules <rule> severity <sev> action <action>', description: 'Configure vulnerability rule', category: 'config-profiles', mode: 'configuration', risk: 'safe', tags: ['vulnerability', 'ips'] },
	{ id: 'cfg-prf-4', command: 'set profiles url-filtering <name> block <url-category-list>', description: 'Configure URL blocking', category: 'config-profiles', mode: 'configuration', risk: 'safe', tags: ['url'] },
	{ id: 'cfg-prf-5', command: 'set profiles file-blocking <name> rules <rule> file-type <type> action <block|alert>', description: 'Configure file blocking', category: 'config-profiles', mode: 'configuration', risk: 'safe', tags: ['file'] },
	{ id: 'cfg-prf-6', command: 'set profiles wildfire-analysis <name> rules <rule> file-type <type> analysis public-cloud', description: 'Configure WildFire analysis', category: 'config-profiles', mode: 'configuration', risk: 'safe', tags: ['wildfire'] },
	{ id: 'cfg-prf-7', command: 'set profile-group <name> virus <av> spyware <as> vulnerability <vp> url-filtering <url>', description: 'Create profile group', category: 'config-profiles', mode: 'configuration', risk: 'safe', tags: ['group'] },

	// ═══════════════════════════════════════════════════════════════
	// CONFIG: VPN
	// ═══════════════════════════════════════════════════════════════
	{ id: 'cfg-vpn-1', command: 'set network ike crypto-profiles ike-crypto-profiles <name> dh-group <group> encryption <enc> hash <hash>', description: 'Create IKE crypto profile', category: 'config-vpn', mode: 'configuration', risk: 'safe', tags: ['ike', 'crypto'] },
	{ id: 'cfg-vpn-2', command: 'set network ike crypto-profiles ipsec-crypto-profiles <name> esp encryption <enc> authentication <auth>', description: 'Create IPSec crypto profile', category: 'config-vpn', mode: 'configuration', risk: 'safe', tags: ['ipsec', 'crypto'] },
	{ id: 'cfg-vpn-3', command: 'set network ike gateway <name> authentication pre-shared-key key <key>', description: 'Configure IKE gateway PSK', category: 'config-vpn', mode: 'configuration', risk: 'safe', tags: ['ike', 'psk'] },
	{ id: 'cfg-vpn-4', command: 'set network ike gateway <name> peer-address ip <ip>', description: 'Set IKE peer address', category: 'config-vpn', mode: 'configuration', risk: 'safe', tags: ['ike', 'peer'] },
	{ id: 'cfg-vpn-5', command: 'set network ike gateway <name> local-address interface <interface>', description: 'Set IKE local interface', category: 'config-vpn', mode: 'configuration', risk: 'safe', tags: ['ike'] },
	{ id: 'cfg-vpn-6', command: 'set network tunnel ipsec <name> auto-key ike-gateway <gw> ipsec-crypto-profile <profile>', description: 'Create IPSec tunnel', category: 'config-vpn', mode: 'configuration', risk: 'safe', tags: ['ipsec', 'tunnel'] },
	{ id: 'cfg-vpn-7', command: 'set network tunnel ipsec <name> tunnel-interface <tunnel.X>', description: 'Bind tunnel to interface', category: 'config-vpn', mode: 'configuration', risk: 'safe', tags: ['tunnel'] },

	// ═══════════════════════════════════════════════════════════════
	// CONFIG: GLOBALPROTECT
	// ═══════════════════════════════════════════════════════════════
	{ id: 'cfg-gp-1', command: 'set network global-protect global-protect-gateway <name> tunnel-interface <tunnel.X>', description: 'Configure GP gateway tunnel', category: 'config-gp', mode: 'configuration', risk: 'safe', tags: ['gateway'] },
	{ id: 'cfg-gp-2', command: 'set network global-protect global-protect-gateway <name> remote-user-tunnel tunnel-mode ip-pool <pool>', description: 'Set GP IP pool', category: 'config-gp', mode: 'configuration', risk: 'safe', tags: ['gateway', 'pool'] },
	{ id: 'cfg-gp-3', command: 'set network global-protect global-protect-gateway <name> authentication-profile <profile>', description: 'Set GP auth profile', category: 'config-gp', mode: 'configuration', risk: 'safe', tags: ['gateway', 'auth'] },
	{ id: 'cfg-gp-4', command: 'set network global-protect global-protect-portal <name> authentication-profile <profile>', description: 'Set portal auth profile', category: 'config-gp', mode: 'configuration', risk: 'safe', tags: ['portal', 'auth'] },

	// ═══════════════════════════════════════════════════════════════
	// CONFIG: HA
	// ═══════════════════════════════════════════════════════════════
	{ id: 'cfg-ha-1', command: 'set deviceconfig high-availability enabled yes', description: 'Enable HA', category: 'config-ha', mode: 'configuration', risk: 'moderate', tags: ['enable'] },
	{ id: 'cfg-ha-2', command: 'set deviceconfig high-availability group group-id <id>', description: 'Set HA group ID', category: 'config-ha', mode: 'configuration', risk: 'safe', tags: ['group'] },
	{ id: 'cfg-ha-3', command: 'set deviceconfig high-availability group mode active-passive', description: 'Set HA mode', category: 'config-ha', mode: 'configuration', risk: 'safe', tags: ['mode'] },
	{ id: 'cfg-ha-4', command: 'set deviceconfig high-availability group peer-ip <ip>', description: 'Set HA peer IP', category: 'config-ha', mode: 'configuration', risk: 'safe', tags: ['peer'] },
	{ id: 'cfg-ha-5', command: 'set deviceconfig high-availability group election-option device-priority <0-255>', description: 'Set HA priority', category: 'config-ha', mode: 'configuration', risk: 'safe', tags: ['priority'] },
	{ id: 'cfg-ha-6', command: 'set deviceconfig high-availability group election-option preemptive yes', description: 'Enable preemption', category: 'config-ha', mode: 'configuration', risk: 'safe', tags: ['preempt'] },
	{ id: 'cfg-ha-7', command: 'set deviceconfig high-availability interface ha1 port <mgmt|eth1/X>', description: 'Configure HA1 interface', category: 'config-ha', mode: 'configuration', risk: 'safe', tags: ['ha1'] },
	{ id: 'cfg-ha-8', command: 'set deviceconfig high-availability interface ha2 port <eth1/X>', description: 'Configure HA2 interface', category: 'config-ha', mode: 'configuration', risk: 'safe', tags: ['ha2'] },

	// ═══════════════════════════════════════════════════════════════
	// CONFIG: LOGGING
	// ═══════════════════════════════════════════════════════════════
	{ id: 'cfg-log-1', command: 'set shared log-settings syslog <profile> server <name> server <ip> port <port> transport <UDP|TCP|SSL>', description: 'Configure syslog server', category: 'config-logging', mode: 'configuration', risk: 'safe', tags: ['syslog'] },
	{ id: 'cfg-log-2', command: 'set shared log-settings profiles <name> match-list <entry> log-type <type> send-syslog <profile>', description: 'Configure log forwarding', category: 'config-logging', mode: 'configuration', risk: 'safe', tags: ['forwarding'] },
	{ id: 'cfg-log-3', command: 'set shared log-settings snmptrap <profile> version v2c server <name> manager <ip> community <string>', description: 'Configure SNMP trap', category: 'config-logging', mode: 'configuration', risk: 'safe', tags: ['snmp'] },

	// ═══════════════════════════════════════════════════════════════
	// CONFIG: AUTHENTICATION
	// ═══════════════════════════════════════════════════════════════
	{ id: 'cfg-auth-1', command: 'set shared server-profile ldap <name> server <server> address <ip> port <port>', description: 'Configure LDAP server', category: 'config-auth', mode: 'configuration', risk: 'safe', tags: ['ldap'] },
	{ id: 'cfg-auth-2', command: 'set shared server-profile ldap <name> ldap-type active-directory base <base-dn> bind-dn <bind-dn>', description: 'Set LDAP bind settings', category: 'config-auth', mode: 'configuration', risk: 'safe', tags: ['ldap', 'ad'] },
	{ id: 'cfg-auth-3', command: 'set shared server-profile radius <name> server <server> ip-address <ip> secret <secret>', description: 'Configure RADIUS server', category: 'config-auth', mode: 'configuration', risk: 'safe', tags: ['radius'] },
	{ id: 'cfg-auth-4', command: 'set shared authentication-profile <name> type ldap server-profile <profile>', description: 'Create auth profile', category: 'config-auth', mode: 'configuration', risk: 'safe', tags: ['profile'] },
	{ id: 'cfg-auth-5', command: 'set mgt-config users <user> permissions role-based superuser yes', description: 'Create admin user', category: 'config-auth', mode: 'configuration', risk: 'moderate', tags: ['admin', 'user'] },
];

// Helper function to search commands
export function searchCommands(query: string, category?: string): PanosCommand[] {
	const lowerQuery = query.toLowerCase().trim();

	return PANOS_COMMANDS.filter(cmd => {
		// Category filter
		if (category && cmd.category !== category) return false;

		// Empty query returns all in category
		if (!lowerQuery) return true;

		// Search in command, description, and tags
		return (
			cmd.command.toLowerCase().includes(lowerQuery) ||
			cmd.description.toLowerCase().includes(lowerQuery) ||
			cmd.tags?.some(tag => tag.toLowerCase().includes(lowerQuery))
		);
	});
}

// Get commands by category
export function getCommandsByCategory(categoryId: string): PanosCommand[] {
	return PANOS_COMMANDS.filter(cmd => cmd.category === categoryId);
}

// Get category info
export function getCategoryInfo(categoryId: string): CommandCategory | undefined {
	return COMMAND_CATEGORIES.find(cat => cat.id === categoryId);
}
