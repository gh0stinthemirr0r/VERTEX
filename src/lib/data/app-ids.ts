/**
 * Palo Alto Networks APP-ID Database
 * Comprehensive Application Identifier Registry for Policy Enumeration
 * 
 * Based on Palo Alto Networks Applipedia - https://applipedia.paloaltonetworks.com/
 * 
 * Categories: business-systems, collaboration, general-internet, media, networking, saas
 * Risk Levels: 1 (Low) - 5 (Critical)
 * 
 * @version 2.0.0
 * @license Proprietary - Data sourced from Palo Alto Networks Applipedia
 */

// ============================================================================
// TYPE DEFINITIONS
// ============================================================================

export type AppCategory =
  | 'business-systems'
  | 'collaboration'
  | 'general-internet'
  | 'media'
  | 'networking'
  | 'saas';

export type AppSubcategory =
  | 'analytics'
  | 'artificial-intelligence'
  | 'audio-streaming'
  | 'auth-service'
  | 'content-management'
  | 'customer-service'
  | 'data-privacy'
  | 'database'
  | 'design'
  | 'development'
  | 'email'
  | 'encrypted-tunnel'
  | 'erp-crm'
  | 'file-sharing'
  | 'gaming'
  | 'general-business'
  | 'hr'
  | 'ics-protocols'
  | 'infrastructure'
  | 'instant-messaging'
  | 'internet-conferencing'
  | 'internet-utility'
  | 'iot-management'
  | 'ip-protocol'
  | 'it-infrastructure'
  | 'it-management'
  | 'management'
  | 'marketing'
  | 'medical'
  | 'office-programs'
  | 'photo-video'
  | 'proxy'
  | 'remote-access'
  | 'routing'
  | 'security'
  | 'social-business'
  | 'social-networking'
  | 'software-development'
  | 'software-update'
  | 'storage-backup'
  | 'supply-chain-logistics'
  | 'vertical-industry'
  | 'voip-video'
  | 'web-posting';

export type AppTechnology =
  | 'browser-based'
  | 'client-server'
  | 'network-protocol'
  | 'peer-to-peer';

export interface AppCharacteristics {
  evasive?: boolean;
  excessiveBandwidth?: boolean;
  proneToMisuse?: boolean;
  saas?: boolean;
  transfersFiles?: boolean;
  tunnelsOtherApps?: boolean;
  usedByMalware?: boolean;
  hasVulnerabilities?: boolean;
  widelyUsed?: boolean;
}

export interface AppId {
  id: string;
  name: string;
  category: AppCategory;
  subcategory?: AppSubcategory;
  description?: string;
  risk: 1 | 2 | 3 | 4 | 5;
  technology?: AppTechnology[];
  characteristics?: AppCharacteristics;
  ports?: string[];
  dependsOn?: string[];
  implicitUse?: string[];
}

// ============================================================================
// APPLICATION DATABASE
// ============================================================================

export const APP_IDS: AppId[] = [
  // ============================================================================
  // NETWORKING - IP PROTOCOLS & INFRASTRUCTURE
  // ============================================================================
  
  // Core Internet Protocols
  { id: 'ip', name: 'IP', category: 'networking', subcategory: 'ip-protocol', description: 'Internet Protocol', risk: 1, technology: ['network-protocol'] },
  { id: 'tcp', name: 'TCP', category: 'networking', subcategory: 'ip-protocol', description: 'Transmission Control Protocol', risk: 1, technology: ['network-protocol'] },
  { id: 'udp', name: 'UDP', category: 'networking', subcategory: 'ip-protocol', description: 'User Datagram Protocol', risk: 1, technology: ['network-protocol'] },
  { id: 'icmp', name: 'ICMP', category: 'networking', subcategory: 'ip-protocol', description: 'Internet Control Message Protocol', risk: 1, technology: ['network-protocol'] },
  { id: 'igmp', name: 'IGMP', category: 'networking', subcategory: 'ip-protocol', description: 'Internet Group Management Protocol', risk: 1, technology: ['network-protocol'] },
  { id: 'gre', name: 'GRE', category: 'networking', subcategory: 'ip-protocol', description: 'Generic Routing Encapsulation', risk: 2, technology: ['network-protocol'] },
  { id: 'esp', name: 'ESP', category: 'networking', subcategory: 'ip-protocol', description: 'Encapsulating Security Payload', risk: 2, technology: ['network-protocol'] },
  { id: 'ah', name: 'AH', category: 'networking', subcategory: 'ip-protocol', description: 'Authentication Header', risk: 2, technology: ['network-protocol'] },
  { id: 'sctp', name: 'SCTP', category: 'networking', subcategory: 'ip-protocol', description: 'Stream Control Transmission Protocol', risk: 2, technology: ['network-protocol'] },
  { id: 'ipv6', name: 'IPv6', category: 'networking', subcategory: 'ip-protocol', description: 'Internet Protocol Version 6', risk: 1, technology: ['network-protocol'] },
  { id: 'ipv6-icmp', name: 'ICMPv6', category: 'networking', subcategory: 'ip-protocol', description: 'ICMP for IPv6', risk: 1, technology: ['network-protocol'] },
  { id: 'ipip', name: 'IP-in-IP', category: 'networking', subcategory: 'ip-protocol', description: 'IP Encapsulation within IP', risk: 2, technology: ['network-protocol'] },
  
  // Routing Protocols
  { id: 'eigrp', name: 'EIGRP', category: 'networking', subcategory: 'routing', description: 'Enhanced Interior Gateway Routing Protocol', risk: 2, technology: ['network-protocol'] },
  { id: 'ospf', name: 'OSPF', category: 'networking', subcategory: 'routing', description: 'Open Shortest Path First', risk: 2, technology: ['network-protocol'] },
  { id: 'rip', name: 'RIP', category: 'networking', subcategory: 'routing', description: 'Routing Information Protocol', risk: 2, technology: ['network-protocol'] },
  { id: 'bgp', name: 'BGP', category: 'networking', subcategory: 'routing', description: 'Border Gateway Protocol', risk: 3, technology: ['network-protocol'], ports: ['179'] },
  { id: 'isis', name: 'IS-IS', category: 'networking', subcategory: 'routing', description: 'Intermediate System to Intermediate System', risk: 2, technology: ['network-protocol'] },
  { id: 'pim', name: 'PIM', category: 'networking', subcategory: 'routing', description: 'Protocol Independent Multicast', risk: 2, technology: ['network-protocol'] },
  { id: 'vrrp', name: 'VRRP', category: 'networking', subcategory: 'routing', description: 'Virtual Router Redundancy Protocol', risk: 2, technology: ['network-protocol'] },
  { id: 'hsrp', name: 'HSRP', category: 'networking', subcategory: 'routing', description: 'Hot Standby Router Protocol', risk: 2, technology: ['network-protocol'] },
  { id: 'glbp', name: 'GLBP', category: 'networking', subcategory: 'routing', description: 'Gateway Load Balancing Protocol', risk: 2, technology: ['network-protocol'] },
  { id: 'mpls', name: 'MPLS', category: 'networking', subcategory: 'routing', description: 'Multiprotocol Label Switching', risk: 2, technology: ['network-protocol'] },
  { id: 'ldp', name: 'LDP', category: 'networking', subcategory: 'routing', description: 'Label Distribution Protocol', risk: 2, technology: ['network-protocol'] },
  { id: 'rsvp', name: 'RSVP', category: 'networking', subcategory: 'routing', description: 'Resource Reservation Protocol', risk: 2, technology: ['network-protocol'] },
  
  // Network Services
  { id: 'dns', name: 'DNS', category: 'networking', subcategory: 'infrastructure', description: 'Domain Name System', risk: 1, technology: ['network-protocol'], ports: ['53'] },
  { id: 'dns-over-https', name: 'DNS over HTTPS', category: 'networking', subcategory: 'infrastructure', description: 'DNS queries over HTTPS', risk: 2, technology: ['browser-based'], ports: ['443'], characteristics: { evasive: true } },
  { id: 'dns-over-tls', name: 'DNS over TLS', category: 'networking', subcategory: 'infrastructure', description: 'DNS queries over TLS', risk: 2, technology: ['network-protocol'], ports: ['853'] },
  { id: 'dhcp', name: 'DHCP', category: 'networking', subcategory: 'infrastructure', description: 'Dynamic Host Configuration Protocol', risk: 1, technology: ['network-protocol'], ports: ['67', '68'] },
  { id: 'dhcpv6', name: 'DHCPv6', category: 'networking', subcategory: 'infrastructure', description: 'DHCP for IPv6', risk: 1, technology: ['network-protocol'] },
  { id: 'ntp', name: 'NTP', category: 'networking', subcategory: 'infrastructure', description: 'Network Time Protocol', risk: 1, technology: ['network-protocol'], ports: ['123'] },
  { id: 'sntp', name: 'SNTP', category: 'networking', subcategory: 'infrastructure', description: 'Simple Network Time Protocol', risk: 1, technology: ['network-protocol'], ports: ['123'] },
  { id: 'arp', name: 'ARP', category: 'networking', subcategory: 'infrastructure', description: 'Address Resolution Protocol', risk: 1, technology: ['network-protocol'] },
  { id: 'rarp', name: 'RARP', category: 'networking', subcategory: 'infrastructure', description: 'Reverse Address Resolution Protocol', risk: 1, technology: ['network-protocol'] },
  { id: 'bootp', name: 'BOOTP', category: 'networking', subcategory: 'infrastructure', description: 'Bootstrap Protocol', risk: 1, technology: ['network-protocol'], ports: ['67', '68'] },
  { id: 'tftp', name: 'TFTP', category: 'networking', subcategory: 'infrastructure', description: 'Trivial File Transfer Protocol', risk: 3, technology: ['network-protocol'], ports: ['69'], characteristics: { transfersFiles: true } },
  { id: 'netbios-ns', name: 'NetBIOS-NS', category: 'networking', subcategory: 'infrastructure', description: 'NetBIOS Name Service', risk: 2, technology: ['network-protocol'], ports: ['137'] },
  { id: 'netbios-dgm', name: 'NetBIOS-DGM', category: 'networking', subcategory: 'infrastructure', description: 'NetBIOS Datagram Service', risk: 2, technology: ['network-protocol'], ports: ['138'] },
  { id: 'netbios-ssn', name: 'NetBIOS-SSN', category: 'networking', subcategory: 'infrastructure', description: 'NetBIOS Session Service', risk: 2, technology: ['network-protocol'], ports: ['139'] },
  { id: 'llmnr', name: 'LLMNR', category: 'networking', subcategory: 'infrastructure', description: 'Link-Local Multicast Name Resolution', risk: 2, technology: ['network-protocol'], ports: ['5355'] },
  { id: 'mdns', name: 'mDNS', category: 'networking', subcategory: 'infrastructure', description: 'Multicast DNS', risk: 1, technology: ['network-protocol'], ports: ['5353'] },
  { id: 'ssdp', name: 'SSDP', category: 'networking', subcategory: 'infrastructure', description: 'Simple Service Discovery Protocol', risk: 2, technology: ['network-protocol'], ports: ['1900'] },
  { id: 'upnp', name: 'UPnP', category: 'networking', subcategory: 'infrastructure', description: 'Universal Plug and Play', risk: 3, technology: ['network-protocol'], characteristics: { hasVulnerabilities: true } },
  { id: 'syslog', name: 'Syslog', category: 'networking', subcategory: 'infrastructure', description: 'System Logging Protocol', risk: 1, technology: ['network-protocol'], ports: ['514'] },
  { id: 'syslog-tls', name: 'Syslog TLS', category: 'networking', subcategory: 'infrastructure', description: 'Syslog over TLS', risk: 1, technology: ['network-protocol'], ports: ['6514'] },
  
  // Network Management
  { id: 'snmp', name: 'SNMP', category: 'networking', subcategory: 'management', description: 'Simple Network Management Protocol', risk: 2, technology: ['network-protocol'], ports: ['161', '162'] },
  { id: 'snmpv3', name: 'SNMPv3', category: 'networking', subcategory: 'management', description: 'SNMP Version 3', risk: 2, technology: ['network-protocol'], ports: ['161', '162'] },
  { id: 'netconf', name: 'NETCONF', category: 'networking', subcategory: 'management', description: 'Network Configuration Protocol', risk: 3, technology: ['network-protocol'], ports: ['830'] },
  { id: 'restconf', name: 'RESTCONF', category: 'networking', subcategory: 'management', description: 'REST-like NETCONF', risk: 3, technology: ['client-server'], ports: ['443'] },
  { id: 'netflow', name: 'NetFlow', category: 'networking', subcategory: 'management', description: 'Cisco NetFlow', risk: 1, technology: ['network-protocol'], ports: ['2055', '9995', '9996'] },
  { id: 'sflow', name: 'sFlow', category: 'networking', subcategory: 'management', description: 'Sampled Flow', risk: 1, technology: ['network-protocol'], ports: ['6343'] },
  { id: 'ipfix', name: 'IPFIX', category: 'networking', subcategory: 'management', description: 'IP Flow Information Export', risk: 1, technology: ['network-protocol'], ports: ['4739'] },
  { id: 'icinga', name: 'Icinga', category: 'networking', subcategory: 'management', description: 'Icinga Network Monitoring', risk: 2, technology: ['client-server'] },
  { id: 'nagios', name: 'Nagios', category: 'networking', subcategory: 'management', description: 'Nagios Network Monitoring', risk: 2, technology: ['client-server'] },
  { id: 'zabbix', name: 'Zabbix', category: 'networking', subcategory: 'management', description: 'Zabbix Network Monitoring', risk: 2, technology: ['client-server'] },
  { id: 'prtg', name: 'PRTG', category: 'networking', subcategory: 'management', description: 'PRTG Network Monitor', risk: 2, technology: ['client-server'] },
  { id: 'solarwinds', name: 'SolarWinds', category: 'networking', subcategory: 'management', description: 'SolarWinds Network Management', risk: 2, technology: ['client-server'] },
  
  // Authentication & Security
  { id: 'ldap', name: 'LDAP', category: 'networking', subcategory: 'auth-service', description: 'Lightweight Directory Access Protocol', risk: 2, technology: ['network-protocol'], ports: ['389'] },
  { id: 'ldaps', name: 'LDAPS', category: 'networking', subcategory: 'auth-service', description: 'LDAP over SSL', risk: 2, technology: ['network-protocol'], ports: ['636'] },
  { id: 'kerberos', name: 'Kerberos', category: 'networking', subcategory: 'auth-service', description: 'Kerberos Authentication', risk: 2, technology: ['network-protocol'], ports: ['88'] },
  { id: 'radius', name: 'RADIUS', category: 'networking', subcategory: 'auth-service', description: 'Remote Authentication Dial-In User Service', risk: 2, technology: ['network-protocol'], ports: ['1812', '1813'] },
  { id: 'tacacs', name: 'TACACS+', category: 'networking', subcategory: 'auth-service', description: 'Terminal Access Controller Access-Control System Plus', risk: 2, technology: ['network-protocol'], ports: ['49'] },
  { id: 'ntlm', name: 'NTLM', category: 'networking', subcategory: 'auth-service', description: 'NT LAN Manager Authentication', risk: 2, technology: ['network-protocol'] },
  { id: 'saml', name: 'SAML', category: 'networking', subcategory: 'auth-service', description: 'Security Assertion Markup Language', risk: 2, technology: ['browser-based'] },
  { id: 'oauth', name: 'OAuth', category: 'networking', subcategory: 'auth-service', description: 'OAuth Authorization', risk: 2, technology: ['browser-based'] },
  { id: 'openid', name: 'OpenID', category: 'networking', subcategory: 'auth-service', description: 'OpenID Authentication', risk: 2, technology: ['browser-based'] },
  { id: 'openid-connect', name: 'OpenID Connect', category: 'networking', subcategory: 'auth-service', description: 'OpenID Connect Authentication', risk: 2, technology: ['browser-based'] },
  { id: 'duo-security', name: 'Duo Security', category: 'networking', subcategory: 'auth-service', description: 'Duo Multi-Factor Authentication', risk: 1, technology: ['client-server'], characteristics: { saas: true } },
  { id: 'okta', name: 'Okta', category: 'networking', subcategory: 'auth-service', description: 'Okta Identity Management', risk: 1, technology: ['browser-based', 'client-server'], characteristics: { saas: true, widelyUsed: true } },
  { id: 'onelogin', name: 'OneLogin', category: 'networking', subcategory: 'auth-service', description: 'OneLogin Identity Management', risk: 1, technology: ['browser-based', 'client-server'], characteristics: { saas: true } },
  { id: 'auth0', name: 'Auth0', category: 'networking', subcategory: 'auth-service', description: 'Auth0 Identity Platform', risk: 1, technology: ['browser-based', 'client-server'], characteristics: { saas: true } },
  { id: 'ping-identity', name: 'Ping Identity', category: 'networking', subcategory: 'auth-service', description: 'Ping Identity Management', risk: 1, technology: ['browser-based', 'client-server'], characteristics: { saas: true } },
  { id: 'azure-ad', name: 'Azure Active Directory', category: 'networking', subcategory: 'auth-service', description: 'Microsoft Azure AD', risk: 1, technology: ['browser-based', 'client-server'], characteristics: { saas: true, widelyUsed: true } },
  
  // VPN & Tunneling
  { id: 'ipsec', name: 'IPSec', category: 'networking', subcategory: 'encrypted-tunnel', description: 'IP Security Protocol', risk: 2, technology: ['network-protocol'], characteristics: { tunnelsOtherApps: true } },
  { id: 'ipsec-esp', name: 'IPSec ESP', category: 'networking', subcategory: 'encrypted-tunnel', description: 'IPSec Encapsulating Security Payload', risk: 2, technology: ['network-protocol'] },
  { id: 'ipsec-ike', name: 'IKE', category: 'networking', subcategory: 'encrypted-tunnel', description: 'Internet Key Exchange', risk: 2, technology: ['network-protocol'], ports: ['500', '4500'] },
  { id: 'ikev2', name: 'IKEv2', category: 'networking', subcategory: 'encrypted-tunnel', description: 'Internet Key Exchange Version 2', risk: 2, technology: ['network-protocol'], ports: ['500', '4500'] },
  { id: 'openvpn', name: 'OpenVPN', category: 'networking', subcategory: 'encrypted-tunnel', description: 'OpenVPN', risk: 3, technology: ['client-server'], ports: ['1194'], characteristics: { tunnelsOtherApps: true, evasive: true } },
  { id: 'wireguard', name: 'WireGuard', category: 'networking', subcategory: 'encrypted-tunnel', description: 'WireGuard VPN Protocol', risk: 2, technology: ['network-protocol'], ports: ['51820'], characteristics: { tunnelsOtherApps: true } },
  { id: 'pptp', name: 'PPTP', category: 'networking', subcategory: 'encrypted-tunnel', description: 'Point-to-Point Tunneling Protocol', risk: 4, technology: ['network-protocol'], ports: ['1723'], characteristics: { tunnelsOtherApps: true, hasVulnerabilities: true } },
  { id: 'l2tp', name: 'L2TP', category: 'networking', subcategory: 'encrypted-tunnel', description: 'Layer 2 Tunneling Protocol', risk: 3, technology: ['network-protocol'], ports: ['1701'], characteristics: { tunnelsOtherApps: true } },
  { id: 'sstp', name: 'SSTP', category: 'networking', subcategory: 'encrypted-tunnel', description: 'Secure Socket Tunneling Protocol', risk: 3, technology: ['network-protocol'], ports: ['443'], characteristics: { tunnelsOtherApps: true, evasive: true } },
  { id: 'softether', name: 'SoftEther VPN', category: 'networking', subcategory: 'encrypted-tunnel', description: 'SoftEther VPN', risk: 3, technology: ['client-server'], characteristics: { tunnelsOtherApps: true, evasive: true } },
  { id: 'cisco-anyconnect', name: 'Cisco AnyConnect', category: 'networking', subcategory: 'encrypted-tunnel', description: 'Cisco AnyConnect VPN', risk: 2, technology: ['client-server'], characteristics: { tunnelsOtherApps: true, widelyUsed: true } },
  { id: 'globalprotect', name: 'GlobalProtect', category: 'networking', subcategory: 'encrypted-tunnel', description: 'Palo Alto GlobalProtect VPN', risk: 2, technology: ['client-server'], characteristics: { tunnelsOtherApps: true } },
  { id: 'pulse-secure', name: 'Pulse Secure', category: 'networking', subcategory: 'encrypted-tunnel', description: 'Pulse Secure VPN', risk: 2, technology: ['client-server'], characteristics: { tunnelsOtherApps: true } },
  { id: 'fortinet-vpn', name: 'Fortinet VPN', category: 'networking', subcategory: 'encrypted-tunnel', description: 'Fortinet FortiClient VPN', risk: 2, technology: ['client-server'], characteristics: { tunnelsOtherApps: true } },
  { id: 'zscaler-tunnel', name: 'Zscaler Tunnel', category: 'networking', subcategory: 'encrypted-tunnel', description: 'Zscaler Private Access Tunnel', risk: 2, technology: ['client-server'], characteristics: { tunnelsOtherApps: true, saas: true } },
  { id: 'cloudflare-warp', name: 'Cloudflare WARP', category: 'networking', subcategory: 'encrypted-tunnel', description: 'Cloudflare WARP VPN', risk: 2, technology: ['client-server'], characteristics: { tunnelsOtherApps: true } },
  { id: 'nordvpn', name: 'NordVPN', category: 'networking', subcategory: 'encrypted-tunnel', description: 'NordVPN Service', risk: 3, technology: ['client-server'], characteristics: { tunnelsOtherApps: true, proneToMisuse: true } },
  { id: 'expressvpn', name: 'ExpressVPN', category: 'networking', subcategory: 'encrypted-tunnel', description: 'ExpressVPN Service', risk: 3, technology: ['client-server'], characteristics: { tunnelsOtherApps: true, proneToMisuse: true } },
  { id: 'privateinternetaccess', name: 'Private Internet Access', category: 'networking', subcategory: 'encrypted-tunnel', description: 'Private Internet Access VPN', risk: 3, technology: ['client-server'], characteristics: { tunnelsOtherApps: true, proneToMisuse: true } },
  { id: 'protonvpn', name: 'ProtonVPN', category: 'networking', subcategory: 'encrypted-tunnel', description: 'ProtonVPN Service', risk: 3, technology: ['client-server'], characteristics: { tunnelsOtherApps: true, proneToMisuse: true } },
  { id: 'surfshark', name: 'Surfshark', category: 'networking', subcategory: 'encrypted-tunnel', description: 'Surfshark VPN', risk: 3, technology: ['client-server'], characteristics: { tunnelsOtherApps: true, proneToMisuse: true } },
  { id: 'cyberghost', name: 'CyberGhost', category: 'networking', subcategory: 'encrypted-tunnel', description: 'CyberGhost VPN', risk: 3, technology: ['client-server'], characteristics: { tunnelsOtherApps: true, proneToMisuse: true } },
  { id: 'mullvad', name: 'Mullvad', category: 'networking', subcategory: 'encrypted-tunnel', description: 'Mullvad VPN', risk: 3, technology: ['client-server'], characteristics: { tunnelsOtherApps: true, proneToMisuse: true } },
  { id: 'psiphon', name: 'Psiphon', category: 'networking', subcategory: 'encrypted-tunnel', description: 'Psiphon Circumvention Tool', risk: 4, technology: ['client-server'], characteristics: { tunnelsOtherApps: true, evasive: true, proneToMisuse: true } },
  { id: 'ultrasurf', name: 'Ultrasurf', category: 'networking', subcategory: 'encrypted-tunnel', description: 'Ultrasurf Proxy', risk: 4, technology: ['client-server'], characteristics: { tunnelsOtherApps: true, evasive: true, proneToMisuse: true } },
  { id: 'tor', name: 'Tor', category: 'networking', subcategory: 'encrypted-tunnel', description: 'The Onion Router', risk: 5, technology: ['client-server'], characteristics: { tunnelsOtherApps: true, evasive: true, proneToMisuse: true, usedByMalware: true } },
  { id: 'i2p', name: 'I2P', category: 'networking', subcategory: 'encrypted-tunnel', description: 'Invisible Internet Project', risk: 5, technology: ['peer-to-peer'], characteristics: { tunnelsOtherApps: true, evasive: true, proneToMisuse: true } },
  
  // Proxy Services
  { id: 'http-proxy', name: 'HTTP Proxy', category: 'networking', subcategory: 'proxy', description: 'HTTP Proxy Traffic', risk: 2, technology: ['client-server'], characteristics: { tunnelsOtherApps: true } },
  { id: 'socks', name: 'SOCKS', category: 'networking', subcategory: 'proxy', description: 'SOCKS Proxy Protocol', risk: 3, technology: ['client-server'], ports: ['1080'], characteristics: { tunnelsOtherApps: true, evasive: true } },
  { id: 'socks5', name: 'SOCKS5', category: 'networking', subcategory: 'proxy', description: 'SOCKS5 Proxy Protocol', risk: 3, technology: ['client-server'], ports: ['1080'], characteristics: { tunnelsOtherApps: true, evasive: true } },
  { id: 'squid', name: 'Squid Proxy', category: 'networking', subcategory: 'proxy', description: 'Squid Caching Proxy', risk: 2, technology: ['client-server'], ports: ['3128'] },
  { id: 'shadowsocks', name: 'Shadowsocks', category: 'networking', subcategory: 'proxy', description: 'Shadowsocks Proxy', risk: 4, technology: ['client-server'], characteristics: { tunnelsOtherApps: true, evasive: true, proneToMisuse: true } },
  { id: 'v2ray', name: 'V2Ray', category: 'networking', subcategory: 'proxy', description: 'V2Ray Platform', risk: 4, technology: ['client-server'], characteristics: { tunnelsOtherApps: true, evasive: true, proneToMisuse: true } },
  { id: 'cloudflare-proxy', name: 'Cloudflare Proxy', category: 'networking', subcategory: 'proxy', description: 'Cloudflare Web Proxy', risk: 1, technology: ['browser-based'], characteristics: { widelyUsed: true } },
  { id: 'akamai', name: 'Akamai CDN', category: 'networking', subcategory: 'proxy', description: 'Akamai Content Delivery Network', risk: 1, technology: ['browser-based'], characteristics: { widelyUsed: true } },
  { id: 'fastly', name: 'Fastly CDN', category: 'networking', subcategory: 'proxy', description: 'Fastly Content Delivery Network', risk: 1, technology: ['browser-based'], characteristics: { widelyUsed: true } },
  
  // ============================================================================
  // GENERAL-INTERNET - WEB BROWSING & PROTOCOLS
  // ============================================================================
  
  { id: 'web-browsing', name: 'Web Browsing', category: 'general-internet', subcategory: 'internet-utility', description: 'General web browsing traffic', risk: 1, technology: ['browser-based'], characteristics: { widelyUsed: true } },
  { id: 'http', name: 'HTTP', category: 'general-internet', subcategory: 'internet-utility', description: 'Hypertext Transfer Protocol', risk: 2, technology: ['browser-based'], ports: ['80'], characteristics: { widelyUsed: true } },
  { id: 'https', name: 'HTTPS', category: 'general-internet', subcategory: 'internet-utility', description: 'HTTP Secure', risk: 1, technology: ['browser-based'], ports: ['443'], characteristics: { widelyUsed: true } },
  { id: 'ssl', name: 'SSL', category: 'general-internet', subcategory: 'internet-utility', description: 'Secure Sockets Layer', risk: 1, technology: ['network-protocol'], characteristics: { widelyUsed: true } },
  { id: 'tls', name: 'TLS', category: 'general-internet', subcategory: 'internet-utility', description: 'Transport Layer Security', risk: 1, technology: ['network-protocol'], characteristics: { widelyUsed: true } },
  { id: 'quic', name: 'QUIC', category: 'general-internet', subcategory: 'internet-utility', description: 'Quick UDP Internet Connections', risk: 1, technology: ['network-protocol'], characteristics: { widelyUsed: true } },
  { id: 'http2', name: 'HTTP/2', category: 'general-internet', subcategory: 'internet-utility', description: 'HTTP Version 2', risk: 1, technology: ['browser-based'], characteristics: { widelyUsed: true } },
  { id: 'http3', name: 'HTTP/3', category: 'general-internet', subcategory: 'internet-utility', description: 'HTTP Version 3', risk: 1, technology: ['browser-based'], characteristics: { widelyUsed: true } },
  { id: 'websocket', name: 'WebSocket', category: 'general-internet', subcategory: 'internet-utility', description: 'WebSocket Protocol', risk: 2, technology: ['browser-based'], characteristics: { widelyUsed: true } },
  { id: 'webrtc', name: 'WebRTC', category: 'general-internet', subcategory: 'internet-utility', description: 'Web Real-Time Communication', risk: 2, technology: ['browser-based', 'peer-to-peer'], characteristics: { widelyUsed: true } },
  
  // Search Engines
  { id: 'google-base', name: 'Google', category: 'general-internet', subcategory: 'internet-utility', description: 'Google Search and Services', risk: 1, technology: ['browser-based'], characteristics: { widelyUsed: true, saas: true } },
  { id: 'google-search', name: 'Google Search', category: 'general-internet', subcategory: 'internet-utility', description: 'Google Search Engine', risk: 1, technology: ['browser-based'], characteristics: { widelyUsed: true, saas: true } },
  { id: 'bing', name: 'Bing', category: 'general-internet', subcategory: 'internet-utility', description: 'Microsoft Bing Search', risk: 1, technology: ['browser-based'], characteristics: { widelyUsed: true, saas: true } },
  { id: 'yahoo', name: 'Yahoo', category: 'general-internet', subcategory: 'internet-utility', description: 'Yahoo Services', risk: 1, technology: ['browser-based'], characteristics: { widelyUsed: true, saas: true } },
  { id: 'duckduckgo', name: 'DuckDuckGo', category: 'general-internet', subcategory: 'internet-utility', description: 'DuckDuckGo Search', risk: 1, technology: ['browser-based'], characteristics: { saas: true } },
  { id: 'baidu', name: 'Baidu', category: 'general-internet', subcategory: 'internet-utility', description: 'Baidu Search', risk: 2, technology: ['browser-based'], characteristics: { widelyUsed: true, saas: true } },
  { id: 'yandex', name: 'Yandex', category: 'general-internet', subcategory: 'internet-utility', description: 'Yandex Search', risk: 2, technology: ['browser-based'], characteristics: { saas: true } },
  
  // Web Utilities
  { id: 'google-translate', name: 'Google Translate', category: 'general-internet', subcategory: 'internet-utility', description: 'Google Translation Service', risk: 1, technology: ['browser-based'], characteristics: { saas: true, widelyUsed: true } },
  { id: 'google-maps', name: 'Google Maps', category: 'general-internet', subcategory: 'internet-utility', description: 'Google Maps Service', risk: 1, technology: ['browser-based'], characteristics: { saas: true, widelyUsed: true } },
  { id: 'google-analytics', name: 'Google Analytics', category: 'general-internet', subcategory: 'analytics', description: 'Google Analytics Tracking', risk: 1, technology: ['browser-based'], characteristics: { saas: true, widelyUsed: true } },
  { id: 'google-tag-manager', name: 'Google Tag Manager', category: 'general-internet', subcategory: 'analytics', description: 'Google Tag Manager', risk: 1, technology: ['browser-based'], characteristics: { saas: true } },
  { id: 'cloudflare', name: 'Cloudflare', category: 'general-internet', subcategory: 'internet-utility', description: 'Cloudflare Services', risk: 1, technology: ['browser-based'], characteristics: { widelyUsed: true, saas: true } },
  { id: 'recaptcha', name: 'reCAPTCHA', category: 'general-internet', subcategory: 'internet-utility', description: 'Google reCAPTCHA', risk: 1, technology: ['browser-based'], characteristics: { widelyUsed: true } },
  
  // ============================================================================
  // COLLABORATION - COMMUNICATION & TEAMWORK
  // ============================================================================
  
  // Email Services
  { id: 'smtp', name: 'SMTP', category: 'collaboration', subcategory: 'email', description: 'Simple Mail Transfer Protocol', risk: 2, technology: ['network-protocol'], ports: ['25', '587'], characteristics: { transfersFiles: true, widelyUsed: true } },
  { id: 'smtps', name: 'SMTPS', category: 'collaboration', subcategory: 'email', description: 'SMTP over TLS', risk: 2, technology: ['network-protocol'], ports: ['465'], characteristics: { transfersFiles: true } },
  { id: 'pop3', name: 'POP3', category: 'collaboration', subcategory: 'email', description: 'Post Office Protocol 3', risk: 2, technology: ['client-server'], ports: ['110'], characteristics: { transfersFiles: true } },
  { id: 'pop3s', name: 'POP3S', category: 'collaboration', subcategory: 'email', description: 'POP3 over SSL', risk: 2, technology: ['client-server'], ports: ['995'], characteristics: { transfersFiles: true } },
  { id: 'imap', name: 'IMAP', category: 'collaboration', subcategory: 'email', description: 'Internet Message Access Protocol', risk: 2, technology: ['client-server'], ports: ['143'], characteristics: { transfersFiles: true, widelyUsed: true } },
  { id: 'imaps', name: 'IMAPS', category: 'collaboration', subcategory: 'email', description: 'IMAP over SSL', risk: 2, technology: ['client-server'], ports: ['993'], characteristics: { transfersFiles: true, widelyUsed: true } },
  { id: 'gmail-base', name: 'Gmail', category: 'collaboration', subcategory: 'email', description: 'Google Gmail', risk: 1, technology: ['browser-based', 'client-server'], characteristics: { saas: true, transfersFiles: true, widelyUsed: true } },
  { id: 'outlook-web', name: 'Outlook Web', category: 'collaboration', subcategory: 'email', description: 'Microsoft Outlook Web Access', risk: 1, technology: ['browser-based'], characteristics: { saas: true, transfersFiles: true, widelyUsed: true } },
  { id: 'outlook-365', name: 'Outlook 365', category: 'collaboration', subcategory: 'email', description: 'Microsoft Outlook 365', risk: 1, technology: ['client-server', 'browser-based'], characteristics: { saas: true, transfersFiles: true, widelyUsed: true } },
  { id: 'exchange', name: 'Microsoft Exchange', category: 'collaboration', subcategory: 'email', description: 'Microsoft Exchange Server', risk: 2, technology: ['client-server'], characteristics: { transfersFiles: true, widelyUsed: true } },
  { id: 'exchange-online', name: 'Exchange Online', category: 'collaboration', subcategory: 'email', description: 'Microsoft Exchange Online', risk: 1, technology: ['client-server', 'browser-based'], characteristics: { saas: true, transfersFiles: true, widelyUsed: true } },
  { id: 'yahoo-mail', name: 'Yahoo Mail', category: 'collaboration', subcategory: 'email', description: 'Yahoo Mail Service', risk: 1, technology: ['browser-based'], characteristics: { saas: true, transfersFiles: true, widelyUsed: true } },
  { id: 'protonmail', name: 'ProtonMail', category: 'collaboration', subcategory: 'email', description: 'ProtonMail Encrypted Email', risk: 2, technology: ['browser-based'], characteristics: { saas: true, transfersFiles: true } },
  { id: 'tutanota', name: 'Tutanota', category: 'collaboration', subcategory: 'email', description: 'Tutanota Secure Email', risk: 2, technology: ['browser-based'], characteristics: { saas: true, transfersFiles: true } },
  { id: 'zoho-mail', name: 'Zoho Mail', category: 'collaboration', subcategory: 'email', description: 'Zoho Mail Service', risk: 1, technology: ['browser-based', 'client-server'], characteristics: { saas: true, transfersFiles: true } },
  { id: 'mailchimp', name: 'Mailchimp', category: 'collaboration', subcategory: 'email', description: 'Mailchimp Email Marketing', risk: 1, technology: ['browser-based'], characteristics: { saas: true } },
  { id: 'sendgrid', name: 'SendGrid', category: 'collaboration', subcategory: 'email', description: 'SendGrid Email Service', risk: 1, technology: ['browser-based', 'client-server'], characteristics: { saas: true } },
  
  // Instant Messaging
  { id: 'slack', name: 'Slack', category: 'collaboration', subcategory: 'instant-messaging', description: 'Slack Team Communication', risk: 1, technology: ['browser-based', 'client-server'], characteristics: { saas: true, transfersFiles: true, widelyUsed: true } },
  { id: 'slack-file-sharing', name: 'Slack File Sharing', category: 'collaboration', subcategory: 'instant-messaging', description: 'Slack File Transfer', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true, transfersFiles: true } },
  { id: 'microsoft-teams', name: 'Microsoft Teams', category: 'collaboration', subcategory: 'instant-messaging', description: 'Microsoft Teams', risk: 1, technology: ['browser-based', 'client-server'], characteristics: { saas: true, transfersFiles: true, widelyUsed: true } },
  { id: 'teams-file-sharing', name: 'Teams File Sharing', category: 'collaboration', subcategory: 'instant-messaging', description: 'Microsoft Teams File Transfer', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true, transfersFiles: true } },
  { id: 'discord', name: 'Discord', category: 'collaboration', subcategory: 'instant-messaging', description: 'Discord Communication', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true, transfersFiles: true, widelyUsed: true } },
  { id: 'telegram', name: 'Telegram', category: 'collaboration', subcategory: 'instant-messaging', description: 'Telegram Messaging', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true, transfersFiles: true, widelyUsed: true, proneToMisuse: true } },
  { id: 'whatsapp', name: 'WhatsApp', category: 'collaboration', subcategory: 'instant-messaging', description: 'WhatsApp Messaging', risk: 2, technology: ['client-server'], characteristics: { saas: true, transfersFiles: true, widelyUsed: true } },
  { id: 'whatsapp-web', name: 'WhatsApp Web', category: 'collaboration', subcategory: 'instant-messaging', description: 'WhatsApp Web Interface', risk: 2, technology: ['browser-based'], characteristics: { saas: true, transfersFiles: true } },
  { id: 'signal', name: 'Signal', category: 'collaboration', subcategory: 'instant-messaging', description: 'Signal Private Messenger', risk: 2, technology: ['client-server'], characteristics: { saas: true, transfersFiles: true } },
  { id: 'messenger', name: 'Facebook Messenger', category: 'collaboration', subcategory: 'instant-messaging', description: 'Facebook Messenger', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true, transfersFiles: true, widelyUsed: true } },
  { id: 'wechat', name: 'WeChat', category: 'collaboration', subcategory: 'instant-messaging', description: 'WeChat Messaging', risk: 3, technology: ['client-server'], characteristics: { saas: true, transfersFiles: true, widelyUsed: true } },
  { id: 'line', name: 'LINE', category: 'collaboration', subcategory: 'instant-messaging', description: 'LINE Messaging', risk: 2, technology: ['client-server'], characteristics: { saas: true, transfersFiles: true } },
  { id: 'viber', name: 'Viber', category: 'collaboration', subcategory: 'instant-messaging', description: 'Viber Messaging', risk: 2, technology: ['client-server'], characteristics: { saas: true, transfersFiles: true } },
  { id: 'kakaotalk', name: 'KakaoTalk', category: 'collaboration', subcategory: 'instant-messaging', description: 'KakaoTalk Messaging', risk: 2, technology: ['client-server'], characteristics: { saas: true, transfersFiles: true } },
  { id: 'qq', name: 'QQ', category: 'collaboration', subcategory: 'instant-messaging', description: 'Tencent QQ', risk: 3, technology: ['client-server'], characteristics: { saas: true, transfersFiles: true } },
  { id: 'skype', name: 'Skype', category: 'collaboration', subcategory: 'instant-messaging', description: 'Skype Communication', risk: 2, technology: ['client-server'], characteristics: { saas: true, transfersFiles: true, widelyUsed: true } },
  { id: 'skype-for-business', name: 'Skype for Business', category: 'collaboration', subcategory: 'instant-messaging', description: 'Skype for Business', risk: 2, technology: ['client-server'], characteristics: { saas: true, transfersFiles: true } },
  { id: 'google-chat', name: 'Google Chat', category: 'collaboration', subcategory: 'instant-messaging', description: 'Google Chat', risk: 1, technology: ['browser-based', 'client-server'], characteristics: { saas: true, transfersFiles: true, widelyUsed: true } },
  { id: 'google-hangouts', name: 'Google Hangouts', category: 'collaboration', subcategory: 'instant-messaging', description: 'Google Hangouts', risk: 1, technology: ['browser-based', 'client-server'], characteristics: { saas: true } },
  { id: 'irc', name: 'IRC', category: 'collaboration', subcategory: 'instant-messaging', description: 'Internet Relay Chat', risk: 3, technology: ['client-server'], ports: ['6667'], characteristics: { transfersFiles: true, proneToMisuse: true, usedByMalware: true } },
  { id: 'xmpp', name: 'XMPP', category: 'collaboration', subcategory: 'instant-messaging', description: 'Extensible Messaging and Presence Protocol', risk: 2, technology: ['client-server'], ports: ['5222', '5269'], characteristics: { transfersFiles: true } },
  { id: 'mattermost', name: 'Mattermost', category: 'collaboration', subcategory: 'instant-messaging', description: 'Mattermost Team Communication', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true, transfersFiles: true } },
  { id: 'rocket-chat', name: 'Rocket.Chat', category: 'collaboration', subcategory: 'instant-messaging', description: 'Rocket.Chat Team Communication', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true, transfersFiles: true } },
  { id: 'zulip', name: 'Zulip', category: 'collaboration', subcategory: 'instant-messaging', description: 'Zulip Chat', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true, transfersFiles: true } },
  { id: 'element', name: 'Element', category: 'collaboration', subcategory: 'instant-messaging', description: 'Element Matrix Client', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true, transfersFiles: true } },
  { id: 'wire', name: 'Wire', category: 'collaboration', subcategory: 'instant-messaging', description: 'Wire Secure Messaging', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true, transfersFiles: true } },
  { id: 'threema', name: 'Threema', category: 'collaboration', subcategory: 'instant-messaging', description: 'Threema Secure Messaging', risk: 2, technology: ['client-server'], characteristics: { saas: true, transfersFiles: true } },
  { id: 'wickr', name: 'Wickr', category: 'collaboration', subcategory: 'instant-messaging', description: 'Wickr Secure Messaging', risk: 2, technology: ['client-server'], characteristics: { saas: true, transfersFiles: true } },
  
  // Video Conferencing
  { id: 'zoom', name: 'Zoom', category: 'collaboration', subcategory: 'internet-conferencing', description: 'Zoom Video Conferencing', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true, widelyUsed: true, excessiveBandwidth: true } },
  { id: 'zoom-meeting', name: 'Zoom Meeting', category: 'collaboration', subcategory: 'internet-conferencing', description: 'Zoom Meeting Session', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true, excessiveBandwidth: true } },
  { id: 'webex', name: 'Cisco WebEx', category: 'collaboration', subcategory: 'internet-conferencing', description: 'Cisco WebEx', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true, widelyUsed: true, excessiveBandwidth: true } },
  { id: 'webex-meeting', name: 'WebEx Meeting', category: 'collaboration', subcategory: 'internet-conferencing', description: 'WebEx Meeting Session', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true, excessiveBandwidth: true } },
  { id: 'google-meet', name: 'Google Meet', category: 'collaboration', subcategory: 'internet-conferencing', description: 'Google Meet Video', risk: 1, technology: ['browser-based'], characteristics: { saas: true, widelyUsed: true, excessiveBandwidth: true } },
  { id: 'gotomeeting', name: 'GoToMeeting', category: 'collaboration', subcategory: 'internet-conferencing', description: 'GoToMeeting', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true, excessiveBandwidth: true } },
  { id: 'gotowebinar', name: 'GoToWebinar', category: 'collaboration', subcategory: 'internet-conferencing', description: 'GoToWebinar', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true, excessiveBandwidth: true } },
  { id: 'bluejeans', name: 'BlueJeans', category: 'collaboration', subcategory: 'internet-conferencing', description: 'BlueJeans Video', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true, excessiveBandwidth: true } },
  { id: 'ringcentral', name: 'RingCentral', category: 'collaboration', subcategory: 'internet-conferencing', description: 'RingCentral Video', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true, excessiveBandwidth: true } },
  { id: 'whereby', name: 'Whereby', category: 'collaboration', subcategory: 'internet-conferencing', description: 'Whereby Video', risk: 2, technology: ['browser-based'], characteristics: { saas: true, excessiveBandwidth: true } },
  { id: 'jitsi', name: 'Jitsi Meet', category: 'collaboration', subcategory: 'internet-conferencing', description: 'Jitsi Meet Video', risk: 2, technology: ['browser-based'], characteristics: { excessiveBandwidth: true } },
  { id: 'facetime', name: 'FaceTime', category: 'collaboration', subcategory: 'internet-conferencing', description: 'Apple FaceTime', risk: 2, technology: ['client-server'], characteristics: { excessiveBandwidth: true } },
  
  // VoIP
  { id: 'sip', name: 'SIP', category: 'collaboration', subcategory: 'voip-video', description: 'Session Initiation Protocol', risk: 2, technology: ['network-protocol'], ports: ['5060', '5061'] },
  { id: 'h323', name: 'H.323', category: 'collaboration', subcategory: 'voip-video', description: 'H.323 Video Protocol', risk: 2, technology: ['network-protocol'], ports: ['1720'] },
  { id: 'rtp', name: 'RTP', category: 'collaboration', subcategory: 'voip-video', description: 'Real-time Transport Protocol', risk: 2, technology: ['network-protocol'] },
  { id: 'rtcp', name: 'RTCP', category: 'collaboration', subcategory: 'voip-video', description: 'RTP Control Protocol', risk: 2, technology: ['network-protocol'] },
  { id: 'rtsp', name: 'RTSP', category: 'collaboration', subcategory: 'voip-video', description: 'Real Time Streaming Protocol', risk: 2, technology: ['network-protocol'], ports: ['554'] },
  { id: 'stun', name: 'STUN', category: 'collaboration', subcategory: 'voip-video', description: 'Session Traversal Utilities for NAT', risk: 2, technology: ['network-protocol'], ports: ['3478'] },
  { id: 'turn', name: 'TURN', category: 'collaboration', subcategory: 'voip-video', description: 'Traversal Using Relays around NAT', risk: 2, technology: ['network-protocol'], ports: ['3478'] },
  { id: 'twilio', name: 'Twilio', category: 'collaboration', subcategory: 'voip-video', description: 'Twilio Communication Platform', risk: 1, technology: ['client-server'], characteristics: { saas: true } },
  { id: 'vonage', name: 'Vonage', category: 'collaboration', subcategory: 'voip-video', description: 'Vonage VoIP', risk: 2, technology: ['client-server'], characteristics: { saas: true } },
  
  // Social Business
  { id: 'linkedin', name: 'LinkedIn', category: 'collaboration', subcategory: 'social-business', description: 'LinkedIn Professional Network', risk: 1, technology: ['browser-based'], characteristics: { saas: true, widelyUsed: true } },
  { id: 'linkedin-learning', name: 'LinkedIn Learning', category: 'collaboration', subcategory: 'social-business', description: 'LinkedIn Learning Platform', risk: 1, technology: ['browser-based'], characteristics: { saas: true, excessiveBandwidth: true } },
  { id: 'yammer', name: 'Yammer', category: 'collaboration', subcategory: 'social-business', description: 'Microsoft Yammer', risk: 1, technology: ['browser-based'], characteristics: { saas: true } },
  { id: 'workplace', name: 'Workplace by Meta', category: 'collaboration', subcategory: 'social-business', description: 'Workplace by Facebook', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true } },
  
  // ============================================================================
  // BUSINESS-SYSTEMS - ENTERPRISE APPLICATIONS
  // ============================================================================
  
  // Remote Access
  { id: 'ssh', name: 'SSH', category: 'business-systems', subcategory: 'remote-access', description: 'Secure Shell', risk: 3, technology: ['client-server'], ports: ['22'], characteristics: { widelyUsed: true, tunnelsOtherApps: true } },
  { id: 'rdp', name: 'RDP', category: 'business-systems', subcategory: 'remote-access', description: 'Remote Desktop Protocol', risk: 4, technology: ['client-server'], ports: ['3389'], characteristics: { widelyUsed: true, hasVulnerabilities: true } },
  { id: 'vnc', name: 'VNC', category: 'business-systems', subcategory: 'remote-access', description: 'Virtual Network Computing', risk: 4, technology: ['client-server'], ports: ['5900'], characteristics: { hasVulnerabilities: true } },
  { id: 'telnet', name: 'Telnet', category: 'business-systems', subcategory: 'remote-access', description: 'Telnet Protocol', risk: 5, technology: ['client-server'], ports: ['23'], characteristics: { hasVulnerabilities: true } },
  { id: 'rlogin', name: 'rlogin', category: 'business-systems', subcategory: 'remote-access', description: 'Remote Login', risk: 5, technology: ['client-server'], ports: ['513'], characteristics: { hasVulnerabilities: true } },
  { id: 'teamviewer', name: 'TeamViewer', category: 'business-systems', subcategory: 'remote-access', description: 'TeamViewer Remote Access', risk: 4, technology: ['client-server'], characteristics: { tunnelsOtherApps: true, proneToMisuse: true, widelyUsed: true } },
  { id: 'anydesk', name: 'AnyDesk', category: 'business-systems', subcategory: 'remote-access', description: 'AnyDesk Remote Desktop', risk: 4, technology: ['client-server'], characteristics: { tunnelsOtherApps: true, proneToMisuse: true } },
  { id: 'logmein', name: 'LogMeIn', category: 'business-systems', subcategory: 'remote-access', description: 'LogMeIn Remote Access', risk: 4, technology: ['client-server'], characteristics: { tunnelsOtherApps: true, proneToMisuse: true } },
  { id: 'gotomypc', name: 'GoToMyPC', category: 'business-systems', subcategory: 'remote-access', description: 'GoToMyPC Remote Access', risk: 4, technology: ['client-server'], characteristics: { tunnelsOtherApps: true, proneToMisuse: true } },
  { id: 'splashtop', name: 'Splashtop', category: 'business-systems', subcategory: 'remote-access', description: 'Splashtop Remote Access', risk: 4, technology: ['client-server'], characteristics: { tunnelsOtherApps: true, proneToMisuse: true } },
  { id: 'bomgar', name: 'BeyondTrust Remote Support', category: 'business-systems', subcategory: 'remote-access', description: 'BeyondTrust Remote Support', risk: 3, technology: ['client-server'], characteristics: { tunnelsOtherApps: true } },
  { id: 'citrix', name: 'Citrix', category: 'business-systems', subcategory: 'remote-access', description: 'Citrix Virtual Apps', risk: 3, technology: ['client-server'], characteristics: { widelyUsed: true } },
  { id: 'citrix-ica', name: 'Citrix ICA', category: 'business-systems', subcategory: 'remote-access', description: 'Citrix ICA Protocol', risk: 3, technology: ['client-server'], ports: ['1494', '2598'] },
  { id: 'vmware-horizon', name: 'VMware Horizon', category: 'business-systems', subcategory: 'remote-access', description: 'VMware Horizon VDI', risk: 3, technology: ['client-server'] },
  { id: 'pcoip', name: 'PCoIP', category: 'business-systems', subcategory: 'remote-access', description: 'PC over IP Protocol', risk: 3, technology: ['client-server'], ports: ['4172'] },
  { id: 'connectwise-control', name: 'ConnectWise Control', category: 'business-systems', subcategory: 'remote-access', description: 'ConnectWise Control (ScreenConnect)', risk: 4, technology: ['client-server'], characteristics: { proneToMisuse: true, usedByMalware: true } },
  { id: 'dameware', name: 'DameWare', category: 'business-systems', subcategory: 'remote-access', description: 'SolarWinds DameWare', risk: 3, technology: ['client-server'] },
  { id: 'meshcentral', name: 'MeshCentral', category: 'business-systems', subcategory: 'remote-access', description: 'MeshCentral Remote Management', risk: 4, technology: ['browser-based', 'client-server'], characteristics: { proneToMisuse: true } },
  { id: 'rustdesk', name: 'RustDesk', category: 'business-systems', subcategory: 'remote-access', description: 'RustDesk Remote Desktop', risk: 4, technology: ['client-server'], characteristics: { proneToMisuse: true } },
  
  // File Transfer
  { id: 'ftp', name: 'FTP', category: 'business-systems', subcategory: 'file-sharing', description: 'File Transfer Protocol', risk: 3, technology: ['client-server'], ports: ['20', '21'], characteristics: { transfersFiles: true, hasVulnerabilities: true } },
  { id: 'ftps', name: 'FTPS', category: 'business-systems', subcategory: 'file-sharing', description: 'FTP over SSL', risk: 2, technology: ['client-server'], ports: ['990'], characteristics: { transfersFiles: true } },
  { id: 'sftp', name: 'SFTP', category: 'business-systems', subcategory: 'file-sharing', description: 'SSH File Transfer Protocol', risk: 2, technology: ['client-server'], ports: ['22'], characteristics: { transfersFiles: true } },
  { id: 'scp', name: 'SCP', category: 'business-systems', subcategory: 'file-sharing', description: 'Secure Copy Protocol', risk: 2, technology: ['client-server'], ports: ['22'], characteristics: { transfersFiles: true } },
  { id: 'smb', name: 'SMB', category: 'business-systems', subcategory: 'file-sharing', description: 'Server Message Block', risk: 3, technology: ['client-server'], ports: ['445'], characteristics: { transfersFiles: true, widelyUsed: true, hasVulnerabilities: true } },
  { id: 'smbv1', name: 'SMBv1', category: 'business-systems', subcategory: 'file-sharing', description: 'SMB Version 1', risk: 5, technology: ['client-server'], ports: ['445'], characteristics: { transfersFiles: true, hasVulnerabilities: true, usedByMalware: true } },
  { id: 'cifs', name: 'CIFS', category: 'business-systems', subcategory: 'file-sharing', description: 'Common Internet File System', risk: 3, technology: ['client-server'], ports: ['445'], characteristics: { transfersFiles: true } },
  { id: 'nfs', name: 'NFS', category: 'business-systems', subcategory: 'file-sharing', description: 'Network File System', risk: 3, technology: ['client-server'], ports: ['2049'], characteristics: { transfersFiles: true } },
  { id: 'webdav', name: 'WebDAV', category: 'business-systems', subcategory: 'file-sharing', description: 'Web Distributed Authoring and Versioning', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { transfersFiles: true } },
  { id: 'rsync', name: 'rsync', category: 'business-systems', subcategory: 'file-sharing', description: 'rsync File Synchronization', risk: 2, technology: ['client-server'], ports: ['873'], characteristics: { transfersFiles: true } },
  { id: 'aspera', name: 'Aspera', category: 'business-systems', subcategory: 'file-sharing', description: 'IBM Aspera File Transfer', risk: 2, technology: ['client-server'], characteristics: { transfersFiles: true, excessiveBandwidth: true } },
  
  // Database
  { id: 'ms-sql', name: 'Microsoft SQL Server', category: 'business-systems', subcategory: 'database', description: 'Microsoft SQL Server', risk: 4, technology: ['client-server'], ports: ['1433', '1434'], characteristics: { hasVulnerabilities: true } },
  { id: 'mysql', name: 'MySQL', category: 'business-systems', subcategory: 'database', description: 'MySQL Database', risk: 4, technology: ['client-server'], ports: ['3306'], characteristics: { widelyUsed: true } },
  { id: 'postgresql', name: 'PostgreSQL', category: 'business-systems', subcategory: 'database', description: 'PostgreSQL Database', risk: 4, technology: ['client-server'], ports: ['5432'], characteristics: { widelyUsed: true } },
  { id: 'oracle', name: 'Oracle Database', category: 'business-systems', subcategory: 'database', description: 'Oracle Database', risk: 4, technology: ['client-server'], ports: ['1521'], characteristics: { widelyUsed: true } },
  { id: 'mongodb', name: 'MongoDB', category: 'business-systems', subcategory: 'database', description: 'MongoDB Database', risk: 4, technology: ['client-server'], ports: ['27017'], characteristics: { widelyUsed: true } },
  { id: 'redis', name: 'Redis', category: 'business-systems', subcategory: 'database', description: 'Redis Cache', risk: 3, technology: ['client-server'], ports: ['6379'], characteristics: { widelyUsed: true } },
  { id: 'cassandra', name: 'Apache Cassandra', category: 'business-systems', subcategory: 'database', description: 'Apache Cassandra', risk: 4, technology: ['client-server'], ports: ['9042'] },
  { id: 'elasticsearch', name: 'Elasticsearch', category: 'business-systems', subcategory: 'database', description: 'Elasticsearch', risk: 3, technology: ['client-server'], ports: ['9200', '9300'], characteristics: { widelyUsed: true } },
  { id: 'mariadb', name: 'MariaDB', category: 'business-systems', subcategory: 'database', description: 'MariaDB Database', risk: 4, technology: ['client-server'], ports: ['3306'] },
  { id: 'db2', name: 'IBM DB2', category: 'business-systems', subcategory: 'database', description: 'IBM DB2 Database', risk: 4, technology: ['client-server'], ports: ['50000'] },
  { id: 'couchdb', name: 'CouchDB', category: 'business-systems', subcategory: 'database', description: 'Apache CouchDB', risk: 3, technology: ['client-server'], ports: ['5984'] },
  { id: 'dynamodb', name: 'Amazon DynamoDB', category: 'business-systems', subcategory: 'database', description: 'Amazon DynamoDB', risk: 2, technology: ['client-server'], characteristics: { saas: true } },
  { id: 'firestore', name: 'Google Firestore', category: 'business-systems', subcategory: 'database', description: 'Google Cloud Firestore', risk: 2, technology: ['client-server'], characteristics: { saas: true } },
  { id: 'cosmosdb', name: 'Azure Cosmos DB', category: 'business-systems', subcategory: 'database', description: 'Microsoft Azure Cosmos DB', risk: 2, technology: ['client-server'], characteristics: { saas: true } },
  { id: 'influxdb', name: 'InfluxDB', category: 'business-systems', subcategory: 'database', description: 'InfluxDB Time Series Database', risk: 3, technology: ['client-server'], ports: ['8086'] },
  { id: 'memcached', name: 'Memcached', category: 'business-systems', subcategory: 'database', description: 'Memcached Cache', risk: 3, technology: ['client-server'], ports: ['11211'] },
  { id: 'neo4j', name: 'Neo4j', category: 'business-systems', subcategory: 'database', description: 'Neo4j Graph Database', risk: 3, technology: ['client-server'], ports: ['7474', '7687'] },
  { id: 'clickhouse', name: 'ClickHouse', category: 'business-systems', subcategory: 'database', description: 'ClickHouse Analytics Database', risk: 3, technology: ['client-server'], ports: ['8123', '9000'] },
  
  // ERP & CRM
  { id: 'salesforce', name: 'Salesforce', category: 'business-systems', subcategory: 'erp-crm', description: 'Salesforce CRM', risk: 1, technology: ['browser-based', 'client-server'], characteristics: { saas: true, widelyUsed: true } },
  { id: 'sap', name: 'SAP', category: 'business-systems', subcategory: 'erp-crm', description: 'SAP ERP', risk: 2, technology: ['client-server'], characteristics: { widelyUsed: true } },
  { id: 'sap-gui', name: 'SAP GUI', category: 'business-systems', subcategory: 'erp-crm', description: 'SAP GUI Client', risk: 2, technology: ['client-server'], ports: ['3200', '3300'] },
  { id: 'sap-s4hana', name: 'SAP S/4HANA', category: 'business-systems', subcategory: 'erp-crm', description: 'SAP S/4HANA Cloud', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true } },
  { id: 'oracle-erp', name: 'Oracle ERP Cloud', category: 'business-systems', subcategory: 'erp-crm', description: 'Oracle ERP Cloud', risk: 2, technology: ['browser-based'], characteristics: { saas: true } },
  { id: 'netsuite', name: 'NetSuite', category: 'business-systems', subcategory: 'erp-crm', description: 'Oracle NetSuite', risk: 1, technology: ['browser-based'], characteristics: { saas: true } },
  { id: 'dynamics-365', name: 'Microsoft Dynamics 365', category: 'business-systems', subcategory: 'erp-crm', description: 'Microsoft Dynamics 365', risk: 1, technology: ['browser-based', 'client-server'], characteristics: { saas: true } },
  { id: 'hubspot', name: 'HubSpot', category: 'business-systems', subcategory: 'erp-crm', description: 'HubSpot CRM', risk: 1, technology: ['browser-based'], characteristics: { saas: true, widelyUsed: true } },
  { id: 'zoho-crm', name: 'Zoho CRM', category: 'business-systems', subcategory: 'erp-crm', description: 'Zoho CRM', risk: 1, technology: ['browser-based'], characteristics: { saas: true } },
  { id: 'pipedrive', name: 'Pipedrive', category: 'business-systems', subcategory: 'erp-crm', description: 'Pipedrive CRM', risk: 1, technology: ['browser-based'], characteristics: { saas: true } },
  { id: 'workday', name: 'Workday', category: 'business-systems', subcategory: 'erp-crm', description: 'Workday HCM', risk: 1, technology: ['browser-based'], characteristics: { saas: true, widelyUsed: true } },
  { id: 'servicenow', name: 'ServiceNow', category: 'business-systems', subcategory: 'erp-crm', description: 'ServiceNow Platform', risk: 1, technology: ['browser-based'], characteristics: { saas: true, widelyUsed: true } },
  { id: 'zendesk', name: 'Zendesk', category: 'business-systems', subcategory: 'customer-service', description: 'Zendesk Support', risk: 1, technology: ['browser-based'], characteristics: { saas: true, widelyUsed: true } },
  { id: 'freshdesk', name: 'Freshdesk', category: 'business-systems', subcategory: 'customer-service', description: 'Freshdesk Support', risk: 1, technology: ['browser-based'], characteristics: { saas: true } },
  { id: 'intercom', name: 'Intercom', category: 'business-systems', subcategory: 'customer-service', description: 'Intercom Messaging', risk: 1, technology: ['browser-based'], characteristics: { saas: true } },
  
  // Office & Productivity
  { id: 'office365', name: 'Microsoft 365', category: 'business-systems', subcategory: 'office-programs', description: 'Microsoft Office 365', risk: 1, technology: ['browser-based', 'client-server'], characteristics: { saas: true, widelyUsed: true, transfersFiles: true } },
  { id: 'ms-office', name: 'Microsoft Office', category: 'business-systems', subcategory: 'office-programs', description: 'Microsoft Office Desktop', risk: 1, technology: ['client-server'], characteristics: { widelyUsed: true, transfersFiles: true } },
  { id: 'ms-word', name: 'Microsoft Word', category: 'business-systems', subcategory: 'office-programs', description: 'Microsoft Word', risk: 1, technology: ['client-server'], characteristics: { widelyUsed: true, transfersFiles: true } },
  { id: 'ms-excel', name: 'Microsoft Excel', category: 'business-systems', subcategory: 'office-programs', description: 'Microsoft Excel', risk: 1, technology: ['client-server'], characteristics: { widelyUsed: true, transfersFiles: true } },
  { id: 'ms-powerpoint', name: 'Microsoft PowerPoint', category: 'business-systems', subcategory: 'office-programs', description: 'Microsoft PowerPoint', risk: 1, technology: ['client-server'], characteristics: { widelyUsed: true, transfersFiles: true } },
  { id: 'google-docs', name: 'Google Docs', category: 'business-systems', subcategory: 'office-programs', description: 'Google Docs', risk: 1, technology: ['browser-based'], characteristics: { saas: true, widelyUsed: true, transfersFiles: true } },
  { id: 'google-sheets', name: 'Google Sheets', category: 'business-systems', subcategory: 'office-programs', description: 'Google Sheets', risk: 1, technology: ['browser-based'], characteristics: { saas: true, widelyUsed: true, transfersFiles: true } },
  { id: 'google-slides', name: 'Google Slides', category: 'business-systems', subcategory: 'office-programs', description: 'Google Slides', risk: 1, technology: ['browser-based'], characteristics: { saas: true, widelyUsed: true, transfersFiles: true } },
  { id: 'google-workspace', name: 'Google Workspace', category: 'business-systems', subcategory: 'office-programs', description: 'Google Workspace Suite', risk: 1, technology: ['browser-based'], characteristics: { saas: true, widelyUsed: true, transfersFiles: true } },
  { id: 'notion', name: 'Notion', category: 'business-systems', subcategory: 'office-programs', description: 'Notion Workspace', risk: 1, technology: ['browser-based', 'client-server'], characteristics: { saas: true, widelyUsed: true, transfersFiles: true } },
  { id: 'evernote', name: 'Evernote', category: 'business-systems', subcategory: 'office-programs', description: 'Evernote Notes', risk: 1, technology: ['browser-based', 'client-server'], characteristics: { saas: true, transfersFiles: true } },
  { id: 'onenote', name: 'Microsoft OneNote', category: 'business-systems', subcategory: 'office-programs', description: 'Microsoft OneNote', risk: 1, technology: ['client-server', 'browser-based'], characteristics: { saas: true, transfersFiles: true } },
  { id: 'confluence', name: 'Confluence', category: 'business-systems', subcategory: 'office-programs', description: 'Atlassian Confluence', risk: 1, technology: ['browser-based'], characteristics: { saas: true, widelyUsed: true, transfersFiles: true } },
  { id: 'sharepoint', name: 'SharePoint', category: 'business-systems', subcategory: 'office-programs', description: 'Microsoft SharePoint', risk: 1, technology: ['browser-based', 'client-server'], characteristics: { saas: true, widelyUsed: true, transfersFiles: true } },
  { id: 'airtable', name: 'Airtable', category: 'business-systems', subcategory: 'office-programs', description: 'Airtable Database', risk: 1, technology: ['browser-based'], characteristics: { saas: true, widelyUsed: true } },
  
  // Project Management
  { id: 'jira', name: 'Jira', category: 'business-systems', subcategory: 'management', description: 'Atlassian Jira', risk: 1, technology: ['browser-based'], characteristics: { saas: true, widelyUsed: true } },
  { id: 'trello', name: 'Trello', category: 'business-systems', subcategory: 'management', description: 'Trello Boards', risk: 1, technology: ['browser-based'], characteristics: { saas: true, widelyUsed: true } },
  { id: 'asana', name: 'Asana', category: 'business-systems', subcategory: 'management', description: 'Asana Project Management', risk: 1, technology: ['browser-based'], characteristics: { saas: true, widelyUsed: true } },
  { id: 'monday', name: 'Monday.com', category: 'business-systems', subcategory: 'management', description: 'Monday.com Work OS', risk: 1, technology: ['browser-based'], characteristics: { saas: true, widelyUsed: true } },
  { id: 'basecamp', name: 'Basecamp', category: 'business-systems', subcategory: 'management', description: 'Basecamp Project Management', risk: 1, technology: ['browser-based'], characteristics: { saas: true } },
  { id: 'clickup', name: 'ClickUp', category: 'business-systems', subcategory: 'management', description: 'ClickUp Productivity', risk: 1, technology: ['browser-based'], characteristics: { saas: true } },
  { id: 'wrike', name: 'Wrike', category: 'business-systems', subcategory: 'management', description: 'Wrike Project Management', risk: 1, technology: ['browser-based'], characteristics: { saas: true } },
  { id: 'smartsheet', name: 'Smartsheet', category: 'business-systems', subcategory: 'management', description: 'Smartsheet Work Management', risk: 1, technology: ['browser-based'], characteristics: { saas: true } },
  { id: 'ms-project', name: 'Microsoft Project', category: 'business-systems', subcategory: 'management', description: 'Microsoft Project', risk: 1, technology: ['client-server', 'browser-based'], characteristics: { saas: true } },
  { id: 'linear', name: 'Linear', category: 'business-systems', subcategory: 'management', description: 'Linear Issue Tracking', risk: 1, technology: ['browser-based'], characteristics: { saas: true } },
  
  // Medical/Healthcare
  { id: 'dicom', name: 'DICOM', category: 'business-systems', subcategory: 'medical', description: 'Digital Imaging and Communications in Medicine', risk: 3, technology: ['client-server'], ports: ['104'] },
  { id: 'hl7', name: 'HL7', category: 'business-systems', subcategory: 'medical', description: 'Health Level 7', risk: 3, technology: ['client-server'] },
  { id: 'fhir', name: 'FHIR', category: 'business-systems', subcategory: 'medical', description: 'Fast Healthcare Interoperability Resources', risk: 2, technology: ['client-server'] },
  { id: 'epic-ehr', name: 'Epic EHR', category: 'business-systems', subcategory: 'medical', description: 'Epic Electronic Health Records', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { widelyUsed: true } },
  { id: 'cerner', name: 'Cerner', category: 'business-systems', subcategory: 'medical', description: 'Cerner EHR', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { widelyUsed: true } },
  { id: 'meditech', name: 'MEDITECH', category: 'business-systems', subcategory: 'medical', description: 'MEDITECH EHR', risk: 2, technology: ['browser-based', 'client-server'] },
  { id: 'athenahealth', name: 'athenahealth', category: 'business-systems', subcategory: 'medical', description: 'athenahealth EHR', risk: 2, technology: ['browser-based'], characteristics: { saas: true } },
  { id: 'teladoc', name: 'Teladoc', category: 'business-systems', subcategory: 'medical', description: 'Teladoc Telehealth', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true } },
  
  // E-Signature & General Business
  { id: 'docusign', name: 'DocuSign', category: 'business-systems', subcategory: 'general-business', description: 'DocuSign eSignature', risk: 1, technology: ['browser-based'], characteristics: { saas: true, widelyUsed: true } },
  { id: 'adobe-sign', name: 'Adobe Sign', category: 'business-systems', subcategory: 'general-business', description: 'Adobe Sign eSignature', risk: 1, technology: ['browser-based'], characteristics: { saas: true } },
  
  // ============================================================================
  // SAAS - CLOUD SERVICES & STORAGE
  // ============================================================================
  
  // Cloud Platforms
  { id: 'aws', name: 'Amazon Web Services', category: 'saas', subcategory: 'infrastructure', description: 'AWS Cloud Platform', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true, widelyUsed: true } },
  { id: 'aws-console', name: 'AWS Console', category: 'saas', subcategory: 'infrastructure', description: 'AWS Management Console', risk: 2, technology: ['browser-based'], characteristics: { saas: true } },
  { id: 'aws-cli', name: 'AWS CLI', category: 'saas', subcategory: 'infrastructure', description: 'AWS Command Line Interface', risk: 3, technology: ['client-server'], characteristics: { saas: true } },
  { id: 'aws-s3', name: 'Amazon S3', category: 'saas', subcategory: 'storage-backup', description: 'Amazon Simple Storage Service', risk: 2, technology: ['client-server'], characteristics: { saas: true, transfersFiles: true, widelyUsed: true } },
  { id: 'aws-ec2', name: 'Amazon EC2', category: 'saas', subcategory: 'infrastructure', description: 'Amazon Elastic Compute Cloud', risk: 2, technology: ['client-server'], characteristics: { saas: true } },
  { id: 'aws-lambda', name: 'AWS Lambda', category: 'saas', subcategory: 'infrastructure', description: 'AWS Lambda Functions', risk: 2, technology: ['client-server'], characteristics: { saas: true } },
  { id: 'azure', name: 'Microsoft Azure', category: 'saas', subcategory: 'infrastructure', description: 'Microsoft Azure Cloud', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true, widelyUsed: true } },
  { id: 'azure-portal', name: 'Azure Portal', category: 'saas', subcategory: 'infrastructure', description: 'Azure Management Portal', risk: 2, technology: ['browser-based'], characteristics: { saas: true } },
  { id: 'azure-blob', name: 'Azure Blob Storage', category: 'saas', subcategory: 'storage-backup', description: 'Azure Blob Storage', risk: 2, technology: ['client-server'], characteristics: { saas: true, transfersFiles: true } },
  { id: 'gcp', name: 'Google Cloud Platform', category: 'saas', subcategory: 'infrastructure', description: 'Google Cloud Platform', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true, widelyUsed: true } },
  { id: 'gcp-console', name: 'Google Cloud Console', category: 'saas', subcategory: 'infrastructure', description: 'Google Cloud Console', risk: 2, technology: ['browser-based'], characteristics: { saas: true } },
  { id: 'gcs', name: 'Google Cloud Storage', category: 'saas', subcategory: 'storage-backup', description: 'Google Cloud Storage', risk: 2, technology: ['client-server'], characteristics: { saas: true, transfersFiles: true } },
  { id: 'digitalocean', name: 'DigitalOcean', category: 'saas', subcategory: 'infrastructure', description: 'DigitalOcean Cloud', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true } },
  { id: 'linode', name: 'Linode', category: 'saas', subcategory: 'infrastructure', description: 'Linode Cloud', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true } },
  { id: 'vultr', name: 'Vultr', category: 'saas', subcategory: 'infrastructure', description: 'Vultr Cloud', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true } },
  { id: 'oracle-cloud', name: 'Oracle Cloud', category: 'saas', subcategory: 'infrastructure', description: 'Oracle Cloud Infrastructure', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true } },
  { id: 'ibm-cloud', name: 'IBM Cloud', category: 'saas', subcategory: 'infrastructure', description: 'IBM Cloud', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true } },
  { id: 'alibaba-cloud', name: 'Alibaba Cloud', category: 'saas', subcategory: 'infrastructure', description: 'Alibaba Cloud (Aliyun)', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true } },
  { id: 'heroku', name: 'Heroku', category: 'saas', subcategory: 'infrastructure', description: 'Heroku Cloud Platform', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true } },
  { id: 'vercel', name: 'Vercel', category: 'saas', subcategory: 'infrastructure', description: 'Vercel Deployment Platform', risk: 1, technology: ['browser-based', 'client-server'], characteristics: { saas: true } },
  { id: 'netlify', name: 'Netlify', category: 'saas', subcategory: 'infrastructure', description: 'Netlify Deployment Platform', risk: 1, technology: ['browser-based', 'client-server'], characteristics: { saas: true } },
  
  // Cloud Storage & File Sharing
  { id: 'dropbox', name: 'Dropbox', category: 'saas', subcategory: 'file-sharing', description: 'Dropbox File Sharing', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true, transfersFiles: true, widelyUsed: true } },
  { id: 'google-drive', name: 'Google Drive', category: 'saas', subcategory: 'file-sharing', description: 'Google Drive Storage', risk: 1, technology: ['browser-based', 'client-server'], characteristics: { saas: true, transfersFiles: true, widelyUsed: true } },
  { id: 'onedrive', name: 'Microsoft OneDrive', category: 'saas', subcategory: 'file-sharing', description: 'Microsoft OneDrive', risk: 1, technology: ['browser-based', 'client-server'], characteristics: { saas: true, transfersFiles: true, widelyUsed: true } },
  { id: 'box', name: 'Box', category: 'saas', subcategory: 'file-sharing', description: 'Box File Sharing', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true, transfersFiles: true, widelyUsed: true } },
  { id: 'icloud', name: 'iCloud', category: 'saas', subcategory: 'file-sharing', description: 'Apple iCloud', risk: 1, technology: ['browser-based', 'client-server'], characteristics: { saas: true, transfersFiles: true, widelyUsed: true } },
  { id: 'mega', name: 'MEGA', category: 'saas', subcategory: 'file-sharing', description: 'MEGA Cloud Storage', risk: 3, technology: ['browser-based', 'client-server'], characteristics: { saas: true, transfersFiles: true, proneToMisuse: true } },
  { id: 'mediafire', name: 'MediaFire', category: 'saas', subcategory: 'file-sharing', description: 'MediaFire File Hosting', risk: 3, technology: ['browser-based'], characteristics: { saas: true, transfersFiles: true, proneToMisuse: true } },
  { id: 'wetransfer', name: 'WeTransfer', category: 'saas', subcategory: 'file-sharing', description: 'WeTransfer File Sharing', risk: 2, technology: ['browser-based'], characteristics: { saas: true, transfersFiles: true } },
  { id: 'sendspace', name: 'SendSpace', category: 'saas', subcategory: 'file-sharing', description: 'SendSpace File Hosting', risk: 3, technology: ['browser-based'], characteristics: { saas: true, transfersFiles: true, proneToMisuse: true } },
  { id: 'nextcloud', name: 'Nextcloud', category: 'saas', subcategory: 'file-sharing', description: 'Nextcloud Self-Hosted Cloud', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { transfersFiles: true } },
  { id: 'owncloud', name: 'ownCloud', category: 'saas', subcategory: 'file-sharing', description: 'ownCloud Self-Hosted Cloud', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { transfersFiles: true } },
  
  // Developer Tools
  { id: 'github', name: 'GitHub', category: 'saas', subcategory: 'software-development', description: 'GitHub Repository', risk: 1, technology: ['browser-based', 'client-server'], characteristics: { saas: true, transfersFiles: true, widelyUsed: true } },
  { id: 'github-actions', name: 'GitHub Actions', category: 'saas', subcategory: 'software-development', description: 'GitHub CI/CD', risk: 2, technology: ['client-server'], characteristics: { saas: true } },
  { id: 'gitlab', name: 'GitLab', category: 'saas', subcategory: 'software-development', description: 'GitLab Repository', risk: 1, technology: ['browser-based', 'client-server'], characteristics: { saas: true, transfersFiles: true, widelyUsed: true } },
  { id: 'bitbucket', name: 'Bitbucket', category: 'saas', subcategory: 'software-development', description: 'Bitbucket Repository', risk: 1, technology: ['browser-based', 'client-server'], characteristics: { saas: true, transfersFiles: true } },
  { id: 'git', name: 'Git Protocol', category: 'saas', subcategory: 'software-development', description: 'Git Version Control', risk: 2, technology: ['client-server'], ports: ['9418'], characteristics: { transfersFiles: true, widelyUsed: true } },
  { id: 'jenkins', name: 'Jenkins', category: 'saas', subcategory: 'software-development', description: 'Jenkins CI/CD', risk: 3, technology: ['browser-based', 'client-server'] },
  { id: 'circleci', name: 'CircleCI', category: 'saas', subcategory: 'software-development', description: 'CircleCI CI/CD', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true } },
  { id: 'azure-devops', name: 'Azure DevOps', category: 'saas', subcategory: 'software-development', description: 'Azure DevOps Services', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true } },
  { id: 'npm', name: 'npm', category: 'saas', subcategory: 'software-development', description: 'npm Package Manager', risk: 2, technology: ['client-server'], characteristics: { saas: true, transfersFiles: true, widelyUsed: true } },
  { id: 'pypi', name: 'PyPI', category: 'saas', subcategory: 'software-development', description: 'Python Package Index', risk: 2, technology: ['client-server'], characteristics: { saas: true, transfersFiles: true } },
  { id: 'docker-hub', name: 'Docker Hub', category: 'saas', subcategory: 'software-development', description: 'Docker Hub Registry', risk: 2, technology: ['client-server'], characteristics: { saas: true, transfersFiles: true, widelyUsed: true } },
  { id: 'nuget', name: 'NuGet', category: 'saas', subcategory: 'software-development', description: 'NuGet Package Manager', risk: 2, technology: ['client-server'], characteristics: { saas: true, transfersFiles: true } },
  { id: 'maven', name: 'Maven Central', category: 'saas', subcategory: 'software-development', description: 'Maven Central Repository', risk: 2, technology: ['client-server'], characteristics: { saas: true, transfersFiles: true } },
  { id: 'jfrog-artifactory', name: 'JFrog Artifactory', category: 'saas', subcategory: 'software-development', description: 'JFrog Artifactory', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true, transfersFiles: true } },
  { id: 'replit', name: 'Replit', category: 'saas', subcategory: 'software-development', description: 'Replit IDE', risk: 2, technology: ['browser-based'], characteristics: { saas: true } },
  { id: 'codespaces', name: 'GitHub Codespaces', category: 'saas', subcategory: 'software-development', description: 'GitHub Codespaces', risk: 2, technology: ['browser-based'], characteristics: { saas: true } },
  { id: 'sentry', name: 'Sentry', category: 'saas', subcategory: 'software-development', description: 'Sentry Error Tracking', risk: 1, technology: ['client-server'], characteristics: { saas: true } },
  { id: 'datadog', name: 'Datadog', category: 'saas', subcategory: 'software-development', description: 'Datadog Monitoring', risk: 1, technology: ['client-server'], characteristics: { saas: true } },
  { id: 'new-relic', name: 'New Relic', category: 'saas', subcategory: 'software-development', description: 'New Relic Monitoring', risk: 1, technology: ['client-server'], characteristics: { saas: true } },
  { id: 'splunk', name: 'Splunk', category: 'saas', subcategory: 'software-development', description: 'Splunk Data Platform', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true } },
  { id: 'grafana', name: 'Grafana', category: 'saas', subcategory: 'software-development', description: 'Grafana Visualization', risk: 2, technology: ['browser-based'], characteristics: { saas: true } },
  { id: 'prometheus', name: 'Prometheus', category: 'saas', subcategory: 'software-development', description: 'Prometheus Monitoring', risk: 2, technology: ['client-server'] },
  
  // AI Services
  { id: 'openai', name: 'OpenAI', category: 'saas', subcategory: 'artificial-intelligence', description: 'OpenAI API Services', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true, widelyUsed: true } },
  { id: 'chatgpt', name: 'ChatGPT', category: 'saas', subcategory: 'artificial-intelligence', description: 'OpenAI ChatGPT', risk: 2, technology: ['browser-based'], characteristics: { saas: true, widelyUsed: true } },
  { id: 'claude-ai', name: 'Claude AI', category: 'saas', subcategory: 'artificial-intelligence', description: 'Anthropic Claude', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true } },
  { id: 'gemini', name: 'Google Gemini', category: 'saas', subcategory: 'artificial-intelligence', description: 'Google Gemini AI', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true } },
  { id: 'copilot', name: 'Microsoft Copilot', category: 'saas', subcategory: 'artificial-intelligence', description: 'Microsoft Copilot AI', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true } },
  { id: 'github-copilot', name: 'GitHub Copilot', category: 'saas', subcategory: 'artificial-intelligence', description: 'GitHub Copilot Code', risk: 2, technology: ['client-server'], characteristics: { saas: true } },
  { id: 'midjourney', name: 'Midjourney', category: 'saas', subcategory: 'artificial-intelligence', description: 'Midjourney AI Art', risk: 2, technology: ['browser-based'], characteristics: { saas: true } },
  { id: 'dall-e', name: 'DALL-E', category: 'saas', subcategory: 'artificial-intelligence', description: 'OpenAI DALL-E Image Generation', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true } },
  { id: 'stable-diffusion', name: 'Stable Diffusion', category: 'saas', subcategory: 'artificial-intelligence', description: 'Stable Diffusion Image AI', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true } },
  { id: 'huggingface', name: 'Hugging Face', category: 'saas', subcategory: 'artificial-intelligence', description: 'Hugging Face ML Platform', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true } },
  { id: 'perplexity', name: 'Perplexity AI', category: 'saas', subcategory: 'artificial-intelligence', description: 'Perplexity AI Search', risk: 2, technology: ['browser-based'], characteristics: { saas: true } },
  { id: 'deepseek', name: 'DeepSeek', category: 'saas', subcategory: 'artificial-intelligence', description: 'DeepSeek AI', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true } },
  { id: 'cohere', name: 'Cohere', category: 'saas', subcategory: 'artificial-intelligence', description: 'Cohere AI Platform', risk: 2, technology: ['client-server'], characteristics: { saas: true } },
  { id: 'replicate', name: 'Replicate', category: 'saas', subcategory: 'artificial-intelligence', description: 'Replicate ML Platform', risk: 2, technology: ['client-server'], characteristics: { saas: true } },
  { id: 'elevenlabs', name: 'ElevenLabs', category: 'saas', subcategory: 'artificial-intelligence', description: 'ElevenLabs Voice AI', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true } },
  
  // Design Tools
  { id: 'figma', name: 'Figma', category: 'saas', subcategory: 'design', description: 'Figma Design Tool', risk: 1, technology: ['browser-based', 'client-server'], characteristics: { saas: true, widelyUsed: true } },
  { id: 'adobe-creative-cloud', name: 'Adobe Creative Cloud', category: 'saas', subcategory: 'design', description: 'Adobe Creative Cloud', risk: 1, technology: ['client-server', 'browser-based'], characteristics: { saas: true, widelyUsed: true } },
  { id: 'canva', name: 'Canva', category: 'saas', subcategory: 'design', description: 'Canva Design Platform', risk: 1, technology: ['browser-based'], characteristics: { saas: true, widelyUsed: true } },
  { id: 'sketch', name: 'Sketch', category: 'saas', subcategory: 'design', description: 'Sketch Design App', risk: 1, technology: ['client-server', 'browser-based'], characteristics: { saas: true } },
  { id: 'invision', name: 'InVision', category: 'saas', subcategory: 'design', description: 'InVision Prototyping', risk: 1, technology: ['browser-based'], characteristics: { saas: true } },
  { id: 'miro', name: 'Miro', category: 'saas', subcategory: 'design', description: 'Miro Whiteboard', risk: 1, technology: ['browser-based'], characteristics: { saas: true, widelyUsed: true } },
  { id: 'lucidchart', name: 'Lucidchart', category: 'saas', subcategory: 'design', description: 'Lucidchart Diagrams', risk: 1, technology: ['browser-based'], characteristics: { saas: true } },
  
  // ============================================================================
  // MEDIA - STREAMING & ENTERTAINMENT
  // ============================================================================
  
  // Video Streaming
  { id: 'youtube', name: 'YouTube', category: 'media', subcategory: 'photo-video', description: 'YouTube Video Platform', risk: 1, technology: ['browser-based'], characteristics: { saas: true, excessiveBandwidth: true, widelyUsed: true } },
  { id: 'youtube-live', name: 'YouTube Live', category: 'media', subcategory: 'photo-video', description: 'YouTube Live Streaming', risk: 1, technology: ['browser-based'], characteristics: { saas: true, excessiveBandwidth: true } },
  { id: 'netflix', name: 'Netflix', category: 'media', subcategory: 'photo-video', description: 'Netflix Streaming', risk: 1, technology: ['browser-based', 'client-server'], characteristics: { saas: true, excessiveBandwidth: true, widelyUsed: true } },
  { id: 'amazon-prime-video', name: 'Amazon Prime Video', category: 'media', subcategory: 'photo-video', description: 'Amazon Prime Video', risk: 1, technology: ['browser-based', 'client-server'], characteristics: { saas: true, excessiveBandwidth: true, widelyUsed: true } },
  { id: 'disney-plus', name: 'Disney+', category: 'media', subcategory: 'photo-video', description: 'Disney Plus Streaming', risk: 1, technology: ['browser-based', 'client-server'], characteristics: { saas: true, excessiveBandwidth: true, widelyUsed: true } },
  { id: 'hbo-max', name: 'HBO Max', category: 'media', subcategory: 'photo-video', description: 'HBO Max Streaming', risk: 1, technology: ['browser-based', 'client-server'], characteristics: { saas: true, excessiveBandwidth: true } },
  { id: 'hulu', name: 'Hulu', category: 'media', subcategory: 'photo-video', description: 'Hulu Streaming', risk: 1, technology: ['browser-based', 'client-server'], characteristics: { saas: true, excessiveBandwidth: true } },
  { id: 'peacock', name: 'Peacock', category: 'media', subcategory: 'photo-video', description: 'Peacock TV Streaming', risk: 1, technology: ['browser-based', 'client-server'], characteristics: { saas: true, excessiveBandwidth: true } },
  { id: 'paramount-plus', name: 'Paramount+', category: 'media', subcategory: 'photo-video', description: 'Paramount Plus Streaming', risk: 1, technology: ['browser-based', 'client-server'], characteristics: { saas: true, excessiveBandwidth: true } },
  { id: 'apple-tv-plus', name: 'Apple TV+', category: 'media', subcategory: 'photo-video', description: 'Apple TV Plus', risk: 1, technology: ['browser-based', 'client-server'], characteristics: { saas: true, excessiveBandwidth: true } },
  { id: 'twitch', name: 'Twitch', category: 'media', subcategory: 'photo-video', description: 'Twitch Live Streaming', risk: 2, technology: ['browser-based'], characteristics: { saas: true, excessiveBandwidth: true, widelyUsed: true } },
  { id: 'vimeo', name: 'Vimeo', category: 'media', subcategory: 'photo-video', description: 'Vimeo Video Platform', risk: 1, technology: ['browser-based'], characteristics: { saas: true, excessiveBandwidth: true } },
  { id: 'dailymotion', name: 'Dailymotion', category: 'media', subcategory: 'photo-video', description: 'Dailymotion Video', risk: 2, technology: ['browser-based'], characteristics: { saas: true, excessiveBandwidth: true } },
  { id: 'tiktok', name: 'TikTok', category: 'media', subcategory: 'photo-video', description: 'TikTok Short Videos', risk: 3, technology: ['browser-based', 'client-server'], characteristics: { saas: true, excessiveBandwidth: true, widelyUsed: true, proneToMisuse: true } },
  { id: 'bilibili', name: 'Bilibili', category: 'media', subcategory: 'photo-video', description: 'Bilibili Video Platform', risk: 2, technology: ['browser-based'], characteristics: { saas: true, excessiveBandwidth: true } },
  { id: 'youku', name: 'Youku', category: 'media', subcategory: 'photo-video', description: 'Youku Video', risk: 2, technology: ['browser-based'], characteristics: { saas: true, excessiveBandwidth: true } },
  { id: 'iqiyi', name: 'iQIYI', category: 'media', subcategory: 'photo-video', description: 'iQIYI Streaming', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true, excessiveBandwidth: true } },
  { id: 'crunchyroll', name: 'Crunchyroll', category: 'media', subcategory: 'photo-video', description: 'Crunchyroll Anime', risk: 1, technology: ['browser-based', 'client-server'], characteristics: { saas: true, excessiveBandwidth: true } },
  { id: 'kick', name: 'Kick', category: 'media', subcategory: 'photo-video', description: 'Kick Live Streaming', risk: 2, technology: ['browser-based'], characteristics: { saas: true, excessiveBandwidth: true } },
  { id: 'rumble', name: 'Rumble', category: 'media', subcategory: 'photo-video', description: 'Rumble Video Platform', risk: 2, technology: ['browser-based'], characteristics: { saas: true, excessiveBandwidth: true } },
  
  // Music Streaming
  { id: 'spotify', name: 'Spotify', category: 'media', subcategory: 'audio-streaming', description: 'Spotify Music Streaming', risk: 1, technology: ['browser-based', 'client-server'], characteristics: { saas: true, excessiveBandwidth: true, widelyUsed: true } },
  { id: 'apple-music', name: 'Apple Music', category: 'media', subcategory: 'audio-streaming', description: 'Apple Music Streaming', risk: 1, technology: ['browser-based', 'client-server'], characteristics: { saas: true, excessiveBandwidth: true, widelyUsed: true } },
  { id: 'amazon-music', name: 'Amazon Music', category: 'media', subcategory: 'audio-streaming', description: 'Amazon Music', risk: 1, technology: ['browser-based', 'client-server'], characteristics: { saas: true, excessiveBandwidth: true } },
  { id: 'youtube-music', name: 'YouTube Music', category: 'media', subcategory: 'audio-streaming', description: 'YouTube Music', risk: 1, technology: ['browser-based', 'client-server'], characteristics: { saas: true, excessiveBandwidth: true } },
  { id: 'pandora', name: 'Pandora', category: 'media', subcategory: 'audio-streaming', description: 'Pandora Music', risk: 1, technology: ['browser-based', 'client-server'], characteristics: { saas: true, excessiveBandwidth: true } },
  { id: 'soundcloud', name: 'SoundCloud', category: 'media', subcategory: 'audio-streaming', description: 'SoundCloud Audio', risk: 1, technology: ['browser-based'], characteristics: { saas: true, excessiveBandwidth: true } },
  { id: 'tidal', name: 'TIDAL', category: 'media', subcategory: 'audio-streaming', description: 'TIDAL Music', risk: 1, technology: ['browser-based', 'client-server'], characteristics: { saas: true, excessiveBandwidth: true } },
  { id: 'deezer', name: 'Deezer', category: 'media', subcategory: 'audio-streaming', description: 'Deezer Music', risk: 1, technology: ['browser-based', 'client-server'], characteristics: { saas: true, excessiveBandwidth: true } },
  { id: 'audible', name: 'Audible', category: 'media', subcategory: 'audio-streaming', description: 'Audible Audiobooks', risk: 1, technology: ['browser-based', 'client-server'], characteristics: { saas: true, excessiveBandwidth: true } },
  
  // Social Media
  { id: 'facebook', name: 'Facebook', category: 'media', subcategory: 'social-networking', description: 'Facebook Social Network', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true, widelyUsed: true } },
  { id: 'facebook-base', name: 'Facebook Base', category: 'media', subcategory: 'social-networking', description: 'Facebook Platform', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true, widelyUsed: true } },
  { id: 'instagram', name: 'Instagram', category: 'media', subcategory: 'social-networking', description: 'Instagram Social', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true, widelyUsed: true, excessiveBandwidth: true } },
  { id: 'twitter', name: 'X (Twitter)', category: 'media', subcategory: 'social-networking', description: 'X/Twitter Social', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true, widelyUsed: true } },
  { id: 'x', name: 'X', category: 'media', subcategory: 'social-networking', description: 'X Platform', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true, widelyUsed: true } },
  { id: 'pinterest', name: 'Pinterest', category: 'media', subcategory: 'social-networking', description: 'Pinterest Social', risk: 1, technology: ['browser-based'], characteristics: { saas: true, widelyUsed: true } },
  { id: 'reddit', name: 'Reddit', category: 'media', subcategory: 'social-networking', description: 'Reddit Social', risk: 2, technology: ['browser-based'], characteristics: { saas: true, widelyUsed: true } },
  { id: 'snapchat', name: 'Snapchat', category: 'media', subcategory: 'social-networking', description: 'Snapchat Social', risk: 2, technology: ['client-server'], characteristics: { saas: true, widelyUsed: true, excessiveBandwidth: true } },
  { id: 'threads', name: 'Threads', category: 'media', subcategory: 'social-networking', description: 'Threads by Meta', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true } },
  { id: 'bluesky', name: 'Bluesky', category: 'media', subcategory: 'social-networking', description: 'Bluesky Social', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true } },
  { id: 'mastodon', name: 'Mastodon', category: 'media', subcategory: 'social-networking', description: 'Mastodon Social', risk: 2, technology: ['browser-based'], characteristics: { saas: true } },
  { id: 'tumblr', name: 'Tumblr', category: 'media', subcategory: 'social-networking', description: 'Tumblr Social', risk: 2, technology: ['browser-based'], characteristics: { saas: true } },
  { id: 'weibo', name: 'Weibo', category: 'media', subcategory: 'social-networking', description: 'Sina Weibo', risk: 3, technology: ['browser-based', 'client-server'], characteristics: { saas: true } },
  { id: 'douyin', name: 'Douyin', category: 'media', subcategory: 'social-networking', description: 'Douyin (Chinese TikTok)', risk: 3, technology: ['client-server'], characteristics: { saas: true, excessiveBandwidth: true } },
  { id: 'quora', name: 'Quora', category: 'media', subcategory: 'social-networking', description: 'Quora Q&A', risk: 1, technology: ['browser-based'], characteristics: { saas: true } },
  { id: 'medium', name: 'Medium', category: 'media', subcategory: 'web-posting', description: 'Medium Publishing', risk: 1, technology: ['browser-based'], characteristics: { saas: true } },
  { id: 'substack', name: 'Substack', category: 'media', subcategory: 'web-posting', description: 'Substack Newsletter', risk: 1, technology: ['browser-based'], characteristics: { saas: true } },
  { id: 'wordpress', name: 'WordPress', category: 'media', subcategory: 'web-posting', description: 'WordPress Publishing', risk: 2, technology: ['browser-based'], characteristics: { widelyUsed: true } },
  { id: 'wix', name: 'Wix', category: 'media', subcategory: 'web-posting', description: 'Wix Website Builder', risk: 1, technology: ['browser-based'], characteristics: { saas: true } },
  { id: 'squarespace', name: 'Squarespace', category: 'media', subcategory: 'web-posting', description: 'Squarespace Website', risk: 1, technology: ['browser-based'], characteristics: { saas: true } },
  
  // Gaming
  { id: 'steam', name: 'Steam', category: 'media', subcategory: 'gaming', description: 'Steam Gaming Platform', risk: 2, technology: ['client-server'], characteristics: { excessiveBandwidth: true, widelyUsed: true, transfersFiles: true } },
  { id: 'epic-games', name: 'Epic Games', category: 'media', subcategory: 'gaming', description: 'Epic Games Store', risk: 2, technology: ['client-server'], characteristics: { excessiveBandwidth: true, transfersFiles: true } },
  { id: 'origin', name: 'EA Origin', category: 'media', subcategory: 'gaming', description: 'EA Origin/App', risk: 2, technology: ['client-server'], characteristics: { excessiveBandwidth: true, transfersFiles: true } },
  { id: 'battle-net', name: 'Battle.net', category: 'media', subcategory: 'gaming', description: 'Blizzard Battle.net', risk: 2, technology: ['client-server'], characteristics: { excessiveBandwidth: true, transfersFiles: true } },
  { id: 'ubisoft-connect', name: 'Ubisoft Connect', category: 'media', subcategory: 'gaming', description: 'Ubisoft Connect', risk: 2, technology: ['client-server'], characteristics: { excessiveBandwidth: true, transfersFiles: true } },
  { id: 'gog', name: 'GOG', category: 'media', subcategory: 'gaming', description: 'GOG Galaxy', risk: 2, technology: ['client-server'], characteristics: { excessiveBandwidth: true, transfersFiles: true } },
  { id: 'xbox-live', name: 'Xbox Live', category: 'media', subcategory: 'gaming', description: 'Xbox Live', risk: 2, technology: ['client-server'], characteristics: { excessiveBandwidth: true, widelyUsed: true } },
  { id: 'playstation-network', name: 'PlayStation Network', category: 'media', subcategory: 'gaming', description: 'PlayStation Network', risk: 2, technology: ['client-server'], characteristics: { excessiveBandwidth: true, widelyUsed: true } },
  { id: 'nintendo-online', name: 'Nintendo Online', category: 'media', subcategory: 'gaming', description: 'Nintendo Online', risk: 2, technology: ['client-server'], characteristics: { excessiveBandwidth: true } },
  { id: 'roblox', name: 'Roblox', category: 'media', subcategory: 'gaming', description: 'Roblox Gaming', risk: 2, technology: ['client-server'], characteristics: { widelyUsed: true, excessiveBandwidth: true } },
  { id: 'minecraft', name: 'Minecraft', category: 'media', subcategory: 'gaming', description: 'Minecraft Gaming', risk: 2, technology: ['client-server'], characteristics: { widelyUsed: true } },
  { id: 'fortnite', name: 'Fortnite', category: 'media', subcategory: 'gaming', description: 'Fortnite Gaming', risk: 2, technology: ['client-server'], characteristics: { excessiveBandwidth: true, widelyUsed: true } },
  { id: 'league-of-legends', name: 'League of Legends', category: 'media', subcategory: 'gaming', description: 'League of Legends', risk: 2, technology: ['client-server'], characteristics: { excessiveBandwidth: true, widelyUsed: true } },
  { id: 'valorant', name: 'Valorant', category: 'media', subcategory: 'gaming', description: 'Valorant Gaming', risk: 2, technology: ['client-server'], characteristics: { excessiveBandwidth: true } },
  { id: 'dota2', name: 'Dota 2', category: 'media', subcategory: 'gaming', description: 'Dota 2 Gaming', risk: 2, technology: ['client-server'], characteristics: { excessiveBandwidth: true } },
  { id: 'world-of-warcraft', name: 'World of Warcraft', category: 'media', subcategory: 'gaming', description: 'World of Warcraft', risk: 2, technology: ['client-server'], characteristics: { excessiveBandwidth: true } },
  { id: 'apex-legends', name: 'Apex Legends', category: 'media', subcategory: 'gaming', description: 'Apex Legends', risk: 2, technology: ['client-server'], characteristics: { excessiveBandwidth: true } },
  { id: 'nvidia-geforce-now', name: 'NVIDIA GeForce NOW', category: 'media', subcategory: 'gaming', description: 'NVIDIA Cloud Gaming', risk: 2, technology: ['client-server'], characteristics: { saas: true, excessiveBandwidth: true } },
  { id: 'xbox-cloud-gaming', name: 'Xbox Cloud Gaming', category: 'media', subcategory: 'gaming', description: 'Xbox Cloud Gaming', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true, excessiveBandwidth: true } },
  
  // Peer-to-Peer
  { id: 'bittorrent', name: 'BitTorrent', category: 'media', subcategory: 'file-sharing', description: 'BitTorrent Protocol', risk: 4, technology: ['peer-to-peer'], characteristics: { transfersFiles: true, excessiveBandwidth: true, proneToMisuse: true, usedByMalware: true } },
  { id: 'utorrent', name: 'uTorrent', category: 'media', subcategory: 'file-sharing', description: 'uTorrent Client', risk: 4, technology: ['peer-to-peer'], characteristics: { transfersFiles: true, excessiveBandwidth: true, proneToMisuse: true } },
  { id: 'qbittorrent', name: 'qBittorrent', category: 'media', subcategory: 'file-sharing', description: 'qBittorrent Client', risk: 4, technology: ['peer-to-peer'], characteristics: { transfersFiles: true, excessiveBandwidth: true, proneToMisuse: true } },
  { id: 'transmission', name: 'Transmission', category: 'media', subcategory: 'file-sharing', description: 'Transmission BitTorrent', risk: 4, technology: ['peer-to-peer'], characteristics: { transfersFiles: true, excessiveBandwidth: true, proneToMisuse: true } },
  { id: 'emule', name: 'eMule', category: 'media', subcategory: 'file-sharing', description: 'eMule P2P', risk: 4, technology: ['peer-to-peer'], characteristics: { transfersFiles: true, excessiveBandwidth: true, proneToMisuse: true, usedByMalware: true } },
  { id: 'ipfs', name: 'IPFS', category: 'media', subcategory: 'file-sharing', description: 'InterPlanetary File System', risk: 3, technology: ['peer-to-peer'], characteristics: { transfersFiles: true } },
  
  // ============================================================================
  // ICS/SCADA - INDUSTRIAL CONTROL SYSTEMS
  // ============================================================================
  
  { id: 'modbus', name: 'Modbus', category: 'networking', subcategory: 'ics-protocols', description: 'Modbus Industrial Protocol', risk: 4, technology: ['network-protocol'], ports: ['502'], characteristics: { hasVulnerabilities: true } },
  { id: 'modbus-tcp', name: 'Modbus TCP', category: 'networking', subcategory: 'ics-protocols', description: 'Modbus over TCP', risk: 4, technology: ['network-protocol'], ports: ['502'], characteristics: { hasVulnerabilities: true } },
  { id: 'dnp3', name: 'DNP3', category: 'networking', subcategory: 'ics-protocols', description: 'Distributed Network Protocol 3', risk: 4, technology: ['network-protocol'], ports: ['20000'], characteristics: { hasVulnerabilities: true } },
  { id: 'iec-104', name: 'IEC 60870-5-104', category: 'networking', subcategory: 'ics-protocols', description: 'IEC 104 SCADA Protocol', risk: 4, technology: ['network-protocol'], ports: ['2404'] },
  { id: 'bacnet', name: 'BACnet', category: 'networking', subcategory: 'ics-protocols', description: 'Building Automation Protocol', risk: 3, technology: ['network-protocol'], ports: ['47808'] },
  { id: 'opc-ua', name: 'OPC UA', category: 'networking', subcategory: 'ics-protocols', description: 'OPC Unified Architecture', risk: 3, technology: ['network-protocol'], ports: ['4840'] },
  { id: 'opc-da', name: 'OPC DA', category: 'networking', subcategory: 'ics-protocols', description: 'OPC Data Access', risk: 4, technology: ['client-server'] },
  { id: 'profinet', name: 'PROFINET', category: 'networking', subcategory: 'ics-protocols', description: 'PROFINET Industrial Ethernet', risk: 3, technology: ['network-protocol'] },
  { id: 'profibus', name: 'PROFIBUS', category: 'networking', subcategory: 'ics-protocols', description: 'PROFIBUS Industrial', risk: 3, technology: ['network-protocol'] },
  { id: 'ethernet-ip', name: 'EtherNet/IP', category: 'networking', subcategory: 'ics-protocols', description: 'EtherNet/IP Industrial', risk: 3, technology: ['network-protocol'], ports: ['44818'] },
  { id: 'cip', name: 'CIP', category: 'networking', subcategory: 'ics-protocols', description: 'Common Industrial Protocol', risk: 3, technology: ['network-protocol'] },
  { id: 'siemens-s7', name: 'Siemens S7', category: 'networking', subcategory: 'ics-protocols', description: 'Siemens S7 Communication', risk: 4, technology: ['network-protocol'], ports: ['102'], characteristics: { hasVulnerabilities: true } },
  { id: 'enip', name: 'ENIP', category: 'networking', subcategory: 'ics-protocols', description: 'Ethernet Industrial Protocol', risk: 3, technology: ['network-protocol'], ports: ['44818'] },
  { id: 'canopen', name: 'CANopen', category: 'networking', subcategory: 'ics-protocols', description: 'CANopen Protocol', risk: 3, technology: ['network-protocol'] },
  { id: 'lonworks', name: 'LonWorks', category: 'networking', subcategory: 'ics-protocols', description: 'LonWorks Building Automation', risk: 3, technology: ['network-protocol'] },
  { id: 'knx', name: 'KNX', category: 'networking', subcategory: 'ics-protocols', description: 'KNX Building Automation', risk: 3, technology: ['network-protocol'] },
  
  // IoT Protocols
  { id: 'mqtt', name: 'MQTT', category: 'networking', subcategory: 'iot-management', description: 'Message Queuing Telemetry Transport', risk: 2, technology: ['network-protocol'], ports: ['1883', '8883'] },
  { id: 'mqtt-tls', name: 'MQTT over TLS', category: 'networking', subcategory: 'iot-management', description: 'MQTT with TLS Encryption', risk: 2, technology: ['network-protocol'], ports: ['8883'] },
  { id: 'coap', name: 'CoAP', category: 'networking', subcategory: 'iot-management', description: 'Constrained Application Protocol', risk: 2, technology: ['network-protocol'], ports: ['5683'] },
  { id: 'amqp', name: 'AMQP', category: 'networking', subcategory: 'iot-management', description: 'Advanced Message Queuing Protocol', risk: 2, technology: ['network-protocol'], ports: ['5672'] },
  { id: 'zigbee', name: 'Zigbee', category: 'networking', subcategory: 'iot-management', description: 'Zigbee Wireless Protocol', risk: 2, technology: ['network-protocol'] },
  { id: 'z-wave', name: 'Z-Wave', category: 'networking', subcategory: 'iot-management', description: 'Z-Wave Home Automation', risk: 2, technology: ['network-protocol'] },
  { id: 'bluetooth', name: 'Bluetooth', category: 'networking', subcategory: 'iot-management', description: 'Bluetooth Protocol', risk: 2, technology: ['network-protocol'], characteristics: { widelyUsed: true } },
  { id: 'ble', name: 'Bluetooth Low Energy', category: 'networking', subcategory: 'iot-management', description: 'Bluetooth LE', risk: 2, technology: ['network-protocol'], characteristics: { widelyUsed: true } },
  { id: 'matter', name: 'Matter', category: 'networking', subcategory: 'iot-management', description: 'Matter Smart Home Protocol', risk: 2, technology: ['network-protocol'] },
  { id: 'thread', name: 'Thread', category: 'networking', subcategory: 'iot-management', description: 'Thread IoT Protocol', risk: 2, technology: ['network-protocol'] },
  { id: 'homekit', name: 'Apple HomeKit', category: 'networking', subcategory: 'iot-management', description: 'Apple HomeKit', risk: 1, technology: ['client-server'], characteristics: { saas: true } },
  { id: 'google-home', name: 'Google Home', category: 'networking', subcategory: 'iot-management', description: 'Google Home IoT', risk: 1, technology: ['client-server'], characteristics: { saas: true } },
  { id: 'alexa', name: 'Amazon Alexa', category: 'networking', subcategory: 'iot-management', description: 'Amazon Alexa', risk: 1, technology: ['client-server'], characteristics: { saas: true, widelyUsed: true } },
  { id: 'smartthings', name: 'Samsung SmartThings', category: 'networking', subcategory: 'iot-management', description: 'Samsung SmartThings', risk: 2, technology: ['client-server'], characteristics: { saas: true } },
  
  // ============================================================================
  // CRYPTOCURRENCY & BLOCKCHAIN
  // ============================================================================
  
  { id: 'bitcoin', name: 'Bitcoin', category: 'networking', subcategory: 'infrastructure', description: 'Bitcoin Protocol', risk: 4, technology: ['peer-to-peer'], ports: ['8333'], characteristics: { proneToMisuse: true } },
  { id: 'ethereum', name: 'Ethereum', category: 'networking', subcategory: 'infrastructure', description: 'Ethereum Protocol', risk: 4, technology: ['peer-to-peer'], ports: ['30303'], characteristics: { proneToMisuse: true } },
  { id: 'crypto-mining', name: 'Cryptocurrency Mining', category: 'networking', subcategory: 'infrastructure', description: 'Cryptocurrency Mining Traffic', risk: 5, technology: ['client-server', 'peer-to-peer'], characteristics: { excessiveBandwidth: true, proneToMisuse: true, usedByMalware: true } },
  { id: 'stratum', name: 'Stratum Mining', category: 'networking', subcategory: 'infrastructure', description: 'Stratum Mining Protocol', risk: 5, technology: ['client-server'], ports: ['3333', '4444'], characteristics: { usedByMalware: true, proneToMisuse: true } },
  { id: 'coinbase', name: 'Coinbase', category: 'business-systems', subcategory: 'general-business', description: 'Coinbase Exchange', risk: 3, technology: ['browser-based', 'client-server'], characteristics: { saas: true } },
  { id: 'binance', name: 'Binance', category: 'business-systems', subcategory: 'general-business', description: 'Binance Exchange', risk: 3, technology: ['browser-based', 'client-server'], characteristics: { saas: true } },
  { id: 'kraken', name: 'Kraken', category: 'business-systems', subcategory: 'general-business', description: 'Kraken Exchange', risk: 3, technology: ['browser-based', 'client-server'], characteristics: { saas: true } },
  { id: 'metamask', name: 'MetaMask', category: 'business-systems', subcategory: 'general-business', description: 'MetaMask Wallet', risk: 3, technology: ['browser-based'], characteristics: { proneToMisuse: true } },
  
  // ============================================================================
  // SECURITY TOOLS & SOFTWARE UPDATES
  // ============================================================================
  
  // Security Tools
  { id: 'crowdstrike', name: 'CrowdStrike', category: 'networking', subcategory: 'security', description: 'CrowdStrike Falcon', risk: 1, technology: ['client-server'], characteristics: { saas: true } },
  { id: 'sentinelone', name: 'SentinelOne', category: 'networking', subcategory: 'security', description: 'SentinelOne EDR', risk: 1, technology: ['client-server'], characteristics: { saas: true } },
  { id: 'carbon-black', name: 'Carbon Black', category: 'networking', subcategory: 'security', description: 'VMware Carbon Black', risk: 1, technology: ['client-server'], characteristics: { saas: true } },
  { id: 'tanium', name: 'Tanium', category: 'networking', subcategory: 'security', description: 'Tanium Endpoint Management', risk: 2, technology: ['client-server'] },
  { id: 'symantec-endpoint', name: 'Symantec Endpoint', category: 'networking', subcategory: 'security', description: 'Symantec Endpoint Protection', risk: 1, technology: ['client-server'] },
  { id: 'mcafee', name: 'McAfee', category: 'networking', subcategory: 'security', description: 'McAfee Security', risk: 1, technology: ['client-server'], characteristics: { widelyUsed: true } },
  { id: 'kaspersky', name: 'Kaspersky', category: 'networking', subcategory: 'security', description: 'Kaspersky Security', risk: 2, technology: ['client-server'] },
  { id: 'bitdefender', name: 'Bitdefender', category: 'networking', subcategory: 'security', description: 'Bitdefender Security', risk: 1, technology: ['client-server'] },
  { id: 'malwarebytes', name: 'Malwarebytes', category: 'networking', subcategory: 'security', description: 'Malwarebytes Anti-Malware', risk: 1, technology: ['client-server'] },
  { id: 'windows-defender', name: 'Windows Defender', category: 'networking', subcategory: 'security', description: 'Microsoft Defender', risk: 1, technology: ['client-server'], characteristics: { widelyUsed: true } },
  { id: 'qualys', name: 'Qualys', category: 'networking', subcategory: 'security', description: 'Qualys Vulnerability Management', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true } },
  { id: 'tenable', name: 'Tenable', category: 'networking', subcategory: 'security', description: 'Tenable Nessus', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true } },
  { id: 'rapid7', name: 'Rapid7', category: 'networking', subcategory: 'security', description: 'Rapid7 InsightVM', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true } },
  { id: 'zscaler', name: 'Zscaler', category: 'networking', subcategory: 'security', description: 'Zscaler Internet Access', risk: 1, technology: ['client-server'], characteristics: { saas: true, widelyUsed: true } },
  { id: 'palo-alto-cortex', name: 'Palo Alto Cortex', category: 'networking', subcategory: 'security', description: 'Palo Alto Cortex XDR', risk: 1, technology: ['client-server'], characteristics: { saas: true } },
  { id: 'netskope', name: 'Netskope', category: 'networking', subcategory: 'security', description: 'Netskope CASB', risk: 1, technology: ['client-server'], characteristics: { saas: true } },
  { id: '1password', name: '1Password', category: 'networking', subcategory: 'security', description: '1Password Password Manager', risk: 1, technology: ['browser-based', 'client-server'], characteristics: { saas: true } },
  { id: 'lastpass', name: 'LastPass', category: 'networking', subcategory: 'security', description: 'LastPass Password Manager', risk: 1, technology: ['browser-based', 'client-server'], characteristics: { saas: true } },
  { id: 'bitwarden', name: 'Bitwarden', category: 'networking', subcategory: 'security', description: 'Bitwarden Password Manager', risk: 1, technology: ['browser-based', 'client-server'], characteristics: { saas: true } },
  { id: 'dashlane', name: 'Dashlane', category: 'networking', subcategory: 'security', description: 'Dashlane Password Manager', risk: 1, technology: ['browser-based', 'client-server'], characteristics: { saas: true } },
  { id: 'keeper', name: 'Keeper', category: 'networking', subcategory: 'security', description: 'Keeper Password Manager', risk: 1, technology: ['browser-based', 'client-server'], characteristics: { saas: true } },
  { id: 'cyberark', name: 'CyberArk', category: 'networking', subcategory: 'security', description: 'CyberArk PAM', risk: 2, technology: ['browser-based', 'client-server'], characteristics: { saas: true } },
  { id: 'hashicorp-vault', name: 'HashiCorp Vault', category: 'networking', subcategory: 'security', description: 'HashiCorp Vault', risk: 2, technology: ['client-server'] },
  { id: 'ocsp', name: 'OCSP', category: 'networking', subcategory: 'security', description: 'Online Certificate Status Protocol', risk: 1, technology: ['network-protocol'], ports: ['80', '443'] },
  { id: 'crl', name: 'CRL', category: 'networking', subcategory: 'security', description: 'Certificate Revocation List', risk: 1, technology: ['network-protocol'] },
  
  // Software Updates
  { id: 'windows-update', name: 'Windows Update', category: 'networking', subcategory: 'software-update', description: 'Microsoft Windows Update', risk: 1, technology: ['client-server'], characteristics: { widelyUsed: true, excessiveBandwidth: true, transfersFiles: true } },
  { id: 'microsoft-update', name: 'Microsoft Update', category: 'networking', subcategory: 'software-update', description: 'Microsoft Update Services', risk: 1, technology: ['client-server'], characteristics: { widelyUsed: true, transfersFiles: true } },
  { id: 'apple-update', name: 'Apple Software Update', category: 'networking', subcategory: 'software-update', description: 'Apple Software Updates', risk: 1, technology: ['client-server'], characteristics: { widelyUsed: true, excessiveBandwidth: true, transfersFiles: true } },
  { id: 'apt', name: 'APT', category: 'networking', subcategory: 'software-update', description: 'Advanced Package Tool', risk: 2, technology: ['client-server'], characteristics: { transfersFiles: true } },
  { id: 'yum', name: 'YUM', category: 'networking', subcategory: 'software-update', description: 'Yellowdog Updater Modified', risk: 2, technology: ['client-server'], characteristics: { transfersFiles: true } },
  { id: 'dnf', name: 'DNF', category: 'networking', subcategory: 'software-update', description: 'Dandified YUM', risk: 2, technology: ['client-server'], characteristics: { transfersFiles: true } },
  { id: 'homebrew', name: 'Homebrew', category: 'networking', subcategory: 'software-update', description: 'Homebrew Package Manager', risk: 2, technology: ['client-server'], characteristics: { transfersFiles: true } },
  { id: 'chocolatey', name: 'Chocolatey', category: 'networking', subcategory: 'software-update', description: 'Chocolatey Package Manager', risk: 2, technology: ['client-server'], characteristics: { transfersFiles: true } },
  { id: 'flatpak', name: 'Flatpak', category: 'networking', subcategory: 'software-update', description: 'Flatpak Package Manager', risk: 2, technology: ['client-server'], characteristics: { transfersFiles: true } },
  { id: 'snap', name: 'Snap', category: 'networking', subcategory: 'software-update', description: 'Snap Package Manager', risk: 2, technology: ['client-server'], characteristics: { transfersFiles: true } },
  { id: 'google-play', name: 'Google Play', category: 'networking', subcategory: 'software-update', description: 'Google Play Store', risk: 1, technology: ['client-server'], characteristics: { saas: true, widelyUsed: true, transfersFiles: true, excessiveBandwidth: true } },
  { id: 'apple-app-store', name: 'Apple App Store', category: 'networking', subcategory: 'software-update', description: 'Apple App Store', risk: 1, technology: ['client-server'], characteristics: { saas: true, widelyUsed: true, transfersFiles: true, excessiveBandwidth: true } },
  { id: 'microsoft-store', name: 'Microsoft Store', category: 'networking', subcategory: 'software-update', description: 'Microsoft Store', risk: 1, technology: ['client-server'], characteristics: { saas: true, widelyUsed: true, transfersFiles: true } },
  
  // ============================================================================
  // MISCELLANEOUS & UNKNOWN TRAFFIC
  // ============================================================================
  
  { id: 'unknown-tcp', name: 'Unknown TCP', category: 'networking', subcategory: 'infrastructure', description: 'Unknown TCP Traffic', risk: 3, technology: ['network-protocol'] },
  { id: 'unknown-udp', name: 'Unknown UDP', category: 'networking', subcategory: 'infrastructure', description: 'Unknown UDP Traffic', risk: 3, technology: ['network-protocol'] },
  { id: 'insufficient-data', name: 'Insufficient Data', category: 'networking', subcategory: 'infrastructure', description: 'Insufficient Data for Classification', risk: 2, technology: ['network-protocol'] },
  { id: 'non-syn-tcp', name: 'Non-SYN TCP', category: 'networking', subcategory: 'infrastructure', description: 'TCP without SYN flag', risk: 3, technology: ['network-protocol'] },
  { id: 'encrypted-unknown', name: 'Encrypted Unknown', category: 'networking', subcategory: 'infrastructure', description: 'Unknown Encrypted Traffic', risk: 3, technology: ['network-protocol'] },
];

// ============================================================================
// UTILITY FUNCTIONS
// ============================================================================

/**
 * Search APP-IDs by query string
 * Searches across id, name, category, subcategory, and description
 */
export function searchAppIds(query: string, options?: {
  category?: AppCategory;
  subcategory?: AppSubcategory;
  maxRisk?: number;
  minRisk?: number;
  technology?: AppTechnology;
  limit?: number;
}): AppId[] {
  if (!query || query.trim().length === 0) {
    let results = APP_IDS;
    
    if (options?.category) {
      results = results.filter(app => app.category === options.category);
    }
    if (options?.subcategory) {
      results = results.filter(app => app.subcategory === options.subcategory);
    }
    if (options?.maxRisk !== undefined) {
      results = results.filter(app => app.risk <= options.maxRisk!);
    }
    if (options?.minRisk !== undefined) {
      results = results.filter(app => app.risk >= options.minRisk!);
    }
    if (options?.technology) {
      results = results.filter(app => app.technology?.includes(options.technology!));
    }
    if (options?.limit) {
      results = results.slice(0, options.limit);
    }
    
    return results;
  }
  
  const lowerQuery = query.toLowerCase().trim();
  const terms = lowerQuery.split(/\s+/);
  
  let results = APP_IDS.filter(app => {
    const searchableText = [
      app.id,
      app.name,
      app.category,
      app.subcategory,
      app.description,
      ...(app.technology || []),
      ...(app.ports || []),
    ].filter(Boolean).join(' ').toLowerCase();
    
    return terms.every(term => searchableText.includes(term));
  });
  
  if (options?.category) {
    results = results.filter(app => app.category === options.category);
  }
  if (options?.subcategory) {
    results = results.filter(app => app.subcategory === options.subcategory);
  }
  if (options?.maxRisk !== undefined) {
    results = results.filter(app => app.risk <= options.maxRisk!);
  }
  if (options?.minRisk !== undefined) {
    results = results.filter(app => app.risk >= options.minRisk!);
  }
  if (options?.technology) {
    results = results.filter(app => app.technology?.includes(options.technology!));
  }
  if (options?.limit) {
    results = results.slice(0, options.limit);
  }
  
  // Sort by relevance (exact matches first)
  results.sort((a, b) => {
    const aExact = a.id.toLowerCase() === lowerQuery || a.name.toLowerCase() === lowerQuery;
    const bExact = b.id.toLowerCase() === lowerQuery || b.name.toLowerCase() === lowerQuery;
    if (aExact && !bExact) return -1;
    if (!aExact && bExact) return 1;
    
    const aStartsWith = a.id.toLowerCase().startsWith(lowerQuery) || a.name.toLowerCase().startsWith(lowerQuery);
    const bStartsWith = b.id.toLowerCase().startsWith(lowerQuery) || b.name.toLowerCase().startsWith(lowerQuery);
    if (aStartsWith && !bStartsWith) return -1;
    if (!aStartsWith && bStartsWith) return 1;
    
    return a.name.localeCompare(b.name);
  });
  
  return results;
}

/**
 * Get APP-ID by exact ID match
 */
export function getAppIdById(id: string): AppId | undefined {
  return APP_IDS.find(app => app.id === id);
}

/**
 * Get multiple APP-IDs by IDs
 */
export function getAppIdsByIds(ids: string[]): AppId[] {
  const idSet = new Set(ids.map(id => id.toLowerCase()));
  return APP_IDS.filter(app => idSet.has(app.id.toLowerCase()));
}

/**
 * Get APP-IDs by category
 */
export function getAppIdsByCategory(category: AppCategory): AppId[] {
  return APP_IDS.filter(app => app.category === category);
}

/**
 * Get APP-IDs by subcategory
 */
export function getAppIdsBySubcategory(subcategory: AppSubcategory): AppId[] {
  return APP_IDS.filter(app => app.subcategory === subcategory);
}

/**
 * Get APP-IDs by risk level
 */
export function getAppIdsByRisk(risk: 1 | 2 | 3 | 4 | 5): AppId[] {
  return APP_IDS.filter(app => app.risk === risk);
}

/**
 * Get APP-IDs by risk range (inclusive)
 */
export function getAppIdsByRiskRange(minRisk: number, maxRisk: number): AppId[] {
  return APP_IDS.filter(app => app.risk >= minRisk && app.risk <= maxRisk);
}

/**
 * Get high-risk APP-IDs (risk >= 4)
 */
export function getHighRiskAppIds(): AppId[] {
  return APP_IDS.filter(app => app.risk >= 4);
}

/**
 * Get APP-IDs by technology type
 */
export function getAppIdsByTechnology(technology: AppTechnology): AppId[] {
  return APP_IDS.filter(app => app.technology?.includes(technology));
}

/**
 * Get APP-IDs by characteristic
 */
export function getAppIdsByCharacteristic(characteristic: keyof AppCharacteristics): AppId[] {
  return APP_IDS.filter(app => app.characteristics?.[characteristic] === true);
}

/**
 * Get APP-IDs that are SaaS applications
 */
export function getSaasAppIds(): AppId[] {
  return APP_IDS.filter(app => app.characteristics?.saas === true);
}

/**
 * Get APP-IDs that can transfer files
 */
export function getFileTransferAppIds(): AppId[] {
  return APP_IDS.filter(app => app.characteristics?.transfersFiles === true);
}

/**
 * Get APP-IDs that tunnel other applications
 */
export function getTunnelingAppIds(): AppId[] {
  return APP_IDS.filter(app => app.characteristics?.tunnelsOtherApps === true);
}

/**
 * Get APP-IDs commonly used by malware
 */
export function getMalwareAssociatedAppIds(): AppId[] {
  return APP_IDS.filter(app => app.characteristics?.usedByMalware === true);
}

/**
 * Get APP-IDs with excessive bandwidth usage
 */
export function getHighBandwidthAppIds(): AppId[] {
  return APP_IDS.filter(app => app.characteristics?.excessiveBandwidth === true);
}

/**
 * Get APP-IDs that are evasive
 */
export function getEvasiveAppIds(): AppId[] {
  return APP_IDS.filter(app => app.characteristics?.evasive === true);
}

/**
 * Get APP-IDs prone to misuse
 */
export function getMisuseProneAppIds(): AppId[] {
  return APP_IDS.filter(app => app.characteristics?.proneToMisuse === true);
}

/**
 * Get all unique categories
 */
export function getAppIdCategories(): AppCategory[] {
  return [...new Set(APP_IDS.map(app => app.category))] as AppCategory[];
}

/**
 * Get all unique subcategories
 */
export function getAppIdSubcategories(): AppSubcategory[] {
  return [...new Set(APP_IDS.map(app => app.subcategory).filter(Boolean))] as AppSubcategory[];
}

/**
 * Get subcategories for a specific category
 */
export function getSubcategoriesForCategory(category: AppCategory): AppSubcategory[] {
  return [...new Set(
    APP_IDS
      .filter(app => app.category === category)
      .map(app => app.subcategory)
      .filter(Boolean)
  )] as AppSubcategory[];
}

/**
 * Get category statistics
 */
export function getCategoryStats(): Record<AppCategory, { count: number; avgRisk: number }> {
  const stats = {} as Record<AppCategory, { count: number; avgRisk: number; totalRisk: number }>;
  
  APP_IDS.forEach(app => {
    if (!stats[app.category]) {
      stats[app.category] = { count: 0, avgRisk: 0, totalRisk: 0 };
    }
    stats[app.category].count++;
    stats[app.category].totalRisk += app.risk;
  });
  
  Object.keys(stats).forEach(cat => {
    const category = cat as AppCategory;
    stats[category].avgRisk = Math.round((stats[category].totalRisk / stats[category].count) * 10) / 10;
    delete (stats[category] as any).totalRisk;
  });
  
  return stats as Record<AppCategory, { count: number; avgRisk: number }>;
}

/**
 * Get risk distribution statistics
 */
export function getRiskDistribution(): Record<number, number> {
  const distribution: Record<number, number> = { 1: 0, 2: 0, 3: 0, 4: 0, 5: 0 };
  APP_IDS.forEach(app => {
    distribution[app.risk]++;
  });
  return distribution;
}

/**
 * Get total count of APP-IDs
 */
export function getAppIdCount(): number {
  return APP_IDS.length;
}

/**
 * Validate if an ID exists in the database
 */
export function isValidAppId(id: string): boolean {
  return APP_IDS.some(app => app.id === id);
}

/**
 * Get APP-IDs by port number
 */
export function getAppIdsByPort(port: string): AppId[] {
  return APP_IDS.filter(app => app.ports?.includes(port));
}

/**
 * Export APP-IDs as a simplified lookup map (id -> name)
 */
export function getAppIdLookupMap(): Map<string, string> {
  return new Map(APP_IDS.map(app => [app.id, app.name]));
}

/**
 * Export APP-IDs grouped by category
 */
export function getAppIdsGroupedByCategory(): Record<AppCategory, AppId[]> {
  return APP_IDS.reduce((acc, app) => {
    if (!acc[app.category]) {
      acc[app.category] = [];
    }
    acc[app.category].push(app);
    return acc;
  }, {} as Record<AppCategory, AppId[]>);
}

/**
 * Export APP-IDs grouped by subcategory
 */
export function getAppIdsGroupedBySubcategory(): Record<string, AppId[]> {
  return APP_IDS.reduce((acc, app) => {
    const key = app.subcategory || 'uncategorized';
    if (!acc[key]) {
      acc[key] = [];
    }
    acc[key].push(app);
    return acc;
  }, {} as Record<string, AppId[]>);
}

// ============================================================================
// CONSTANTS FOR POLICY RULES
// ============================================================================

/** Pre-defined application groups for common policy scenarios */
export const APP_GROUPS = {
  /** Social media applications */
  SOCIAL_MEDIA: ['facebook', 'instagram', 'twitter', 'x', 'linkedin', 'tiktok', 'snapchat', 'pinterest', 'reddit', 'threads', 'bluesky'],
  
  /** Video streaming services */
  VIDEO_STREAMING: ['youtube', 'netflix', 'amazon-prime-video', 'disney-plus', 'hbo-max', 'hulu', 'twitch', 'vimeo', 'tiktok'],
  
  /** Music streaming services */
  MUSIC_STREAMING: ['spotify', 'apple-music', 'amazon-music', 'youtube-music', 'pandora', 'soundcloud', 'tidal', 'deezer'],
  
  /** Video conferencing applications */
  VIDEO_CONFERENCING: ['zoom', 'webex', 'google-meet', 'microsoft-teams', 'gotomeeting', 'bluejeans', 'ringcentral'],
  
  /** Instant messaging applications */
  INSTANT_MESSAGING: ['slack', 'microsoft-teams', 'discord', 'telegram', 'whatsapp', 'signal', 'messenger', 'google-chat'],
  
  /** Remote access tools (high risk) */
  REMOTE_ACCESS_HIGH_RISK: ['teamviewer', 'anydesk', 'logmein', 'connectwise-control', 'meshcentral', 'rustdesk'],
  
  /** Enterprise remote access */
  REMOTE_ACCESS_ENTERPRISE: ['ssh', 'rdp', 'citrix', 'vmware-horizon', 'cisco-anyconnect', 'globalprotect'],
  
  /** Cloud storage services */
  CLOUD_STORAGE: ['dropbox', 'google-drive', 'onedrive', 'box', 'icloud', 'mega', 'wetransfer'],
  
  /** File sharing (potentially risky) */
  FILE_SHARING_RISKY: ['mega', 'mediafire', 'sendspace', 'bittorrent', 'utorrent', 'qbittorrent'],
  
  /** VPN services (consumer) */
  VPN_CONSUMER: ['nordvpn', 'expressvpn', 'privateinternetaccess', 'protonvpn', 'surfshark', 'cyberghost', 'mullvad'],
  
  /** Anonymization tools */
  ANONYMIZATION: ['tor', 'i2p', 'psiphon', 'ultrasurf'],
  
  /** Cryptocurrency related */
  CRYPTOCURRENCY: ['bitcoin', 'ethereum', 'coinbase', 'binance', 'kraken', 'metamask', 'crypto-mining'],
  
  /** Gaming platforms */
  GAMING: ['steam', 'epic-games', 'origin', 'battle-net', 'xbox-live', 'playstation-network', 'roblox', 'fortnite'],
  
  /** AI services */
  AI_SERVICES: ['openai', 'chatgpt', 'claude-ai', 'gemini', 'copilot', 'github-copilot', 'midjourney', 'dall-e'],
  
  /** Email services */
  EMAIL_SERVICES: ['gmail-base', 'outlook-web', 'outlook-365', 'yahoo-mail', 'protonmail'],
  
  /** Enterprise productivity */
  ENTERPRISE_PRODUCTIVITY: ['office365', 'google-workspace', 'salesforce', 'workday', 'servicenow', 'jira', 'confluence'],
  
  /** Development tools */
  DEVELOPMENT_TOOLS: ['github', 'gitlab', 'bitbucket', 'npm', 'docker-hub', 'jenkins', 'azure-devops'],
  
  /** Web protocols */
  WEB_PROTOCOLS: ['http', 'https', 'ssl', 'tls', 'web-browsing', 'websocket', 'quic'],
  
  /** Infrastructure protocols */
  INFRASTRUCTURE_PROTOCOLS: ['dns', 'dhcp', 'ntp', 'snmp', 'ldap', 'kerberos', 'radius'],
  
  /** ICS/SCADA protocols */
  ICS_SCADA: ['modbus', 'dnp3', 'bacnet', 'opc-ua', 'profinet', 'siemens-s7', 'ethernet-ip'],
  
  /** IoT protocols */
  IOT_PROTOCOLS: ['mqtt', 'coap', 'zigbee', 'z-wave', 'bluetooth', 'ble', 'matter'],
  
  /** Healthcare applications */
  HEALTHCARE: ['epic-ehr', 'cerner', 'meditech', 'athenahealth', 'dicom', 'hl7', 'fhir'],
  
  /** Database services */
  DATABASES: ['ms-sql', 'mysql', 'postgresql', 'oracle', 'mongodb', 'redis', 'elasticsearch'],
} as const;

/** Risk level descriptions */
export const RISK_LEVELS = {
  1: { level: 'Low', description: 'Minimal security risk, widely sanctioned applications' },
  2: { level: 'Medium-Low', description: 'Generally acceptable risk, standard business applications' },
  3: { level: 'Medium', description: 'Moderate risk, may require policy controls' },
  4: { level: 'High', description: 'Elevated risk, recommended for blocking or strict controls' },
  5: { level: 'Critical', description: 'Significant security risk, typically blocked in enterprise' },
} as const;

/** Category descriptions */
export const CATEGORY_INFO: Record<AppCategory, { name: string; description: string }> = {
  'business-systems': { 
    name: 'Business Systems', 
    description: 'Enterprise applications including ERP, CRM, databases, and productivity tools' 
  },
  'collaboration': { 
    name: 'Collaboration', 
    description: 'Communication and teamwork tools including email, messaging, and conferencing' 
  },
  'general-internet': { 
    name: 'General Internet', 
    description: 'Web browsing, search engines, and general internet protocols' 
  },
  'media': { 
    name: 'Media', 
    description: 'Streaming services, social media, gaming, and entertainment' 
  },
  'networking': { 
    name: 'Networking', 
    description: 'Network protocols, VPN, security tools, and infrastructure services' 
  },
  'saas': { 
    name: 'SaaS', 
    description: 'Cloud services, development platforms, and hosted applications' 
  },
} as const;

/** Subcategory descriptions */
export const SUBCATEGORY_INFO: Partial<Record<AppSubcategory, { name: string; description: string }>> = {
  'email': { name: 'Email', description: 'Email protocols and services' },
  'instant-messaging': { name: 'Instant Messaging', description: 'Real-time messaging applications' },
  'internet-conferencing': { name: 'Video Conferencing', description: 'Video and audio conferencing services' },
  'voip-video': { name: 'VoIP/Video', description: 'Voice and video communication protocols' },
  'file-sharing': { name: 'File Sharing', description: 'File transfer and sharing services' },
  'remote-access': { name: 'Remote Access', description: 'Remote desktop and access tools' },
  'database': { name: 'Database', description: 'Database management systems' },
  'erp-crm': { name: 'ERP/CRM', description: 'Enterprise resource planning and CRM systems' },
  'encrypted-tunnel': { name: 'VPN/Tunnel', description: 'VPN and tunneling protocols' },
  'proxy': { name: 'Proxy', description: 'Proxy and anonymization services' },
  'social-networking': { name: 'Social Networking', description: 'Social media platforms' },
  'photo-video': { name: 'Photo/Video', description: 'Video and image streaming services' },
  'audio-streaming': { name: 'Audio Streaming', description: 'Music and audio streaming services' },
  'gaming': { name: 'Gaming', description: 'Gaming platforms and services' },
  'software-development': { name: 'Software Development', description: 'Development tools and platforms' },
  'artificial-intelligence': { name: 'AI Services', description: 'AI and machine learning services' },
  'infrastructure': { name: 'Infrastructure', description: 'Cloud infrastructure services' },
  'storage-backup': { name: 'Storage/Backup', description: 'Cloud storage and backup services' },
  'security': { name: 'Security', description: 'Security tools and services' },
  'ics-protocols': { name: 'ICS/SCADA', description: 'Industrial control system protocols' },
  'iot-management': { name: 'IoT', description: 'Internet of Things protocols and platforms' },
  'medical': { name: 'Healthcare', description: 'Healthcare and medical applications' },
} as const;

// ============================================================================
// DEFAULT EXPORT
// ============================================================================

export default {
  APP_IDS,
  APP_GROUPS,
  RISK_LEVELS,
  CATEGORY_INFO,
  SUBCATEGORY_INFO,
  // Search & Retrieval
  searchAppIds,
  getAppIdById,
  getAppIdsByIds,
  getAppIdsByCategory,
  getAppIdsBySubcategory,
  getAppIdsByRisk,
  getAppIdsByRiskRange,
  getHighRiskAppIds,
  getAppIdsByTechnology,
  getAppIdsByCharacteristic,
  getAppIdsByPort,
  // Characteristic-based queries
  getSaasAppIds,
  getFileTransferAppIds,
  getTunnelingAppIds,
  getMalwareAssociatedAppIds,
  getHighBandwidthAppIds,
  getEvasiveAppIds,
  getMisuseProneAppIds,
  // Metadata
  getAppIdCategories,
  getAppIdSubcategories,
  getSubcategoriesForCategory,
  getCategoryStats,
  getRiskDistribution,
  getAppIdCount,
  isValidAppId,
  // Grouping
  getAppIdLookupMap,
  getAppIdsGroupedByCategory,
  getAppIdsGroupedBySubcategory,
};