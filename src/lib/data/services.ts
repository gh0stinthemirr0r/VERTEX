/**
 * Enterprise Service Port Database
 * Comprehensive TCP/UDP port definitions for Policy Enumeration
 * CNTRL Platform - Healthcare IT Network Management
 * 
 * Format: PROTOCOL-PORT (e.g., TCP-80, UDP-53)
 */

// ============================================================================
// Type Definitions
// ============================================================================

export type Protocol = 'TCP' | 'UDP' | 'TCP/UDP' | 'SCTP' | 'ICMP';
export type RiskLevel = 'critical' | 'high' | 'medium' | 'low' | 'info';
export type EncryptionStatus = 'encrypted' | 'unencrypted' | 'optional' | 'proprietary';
export type ComplianceFramework = 'HIPAA' | 'PCI-DSS' | 'SOX' | 'GDPR' | 'NIST' | 'HITRUST' | 'SOC2';

export interface PortRange {
  start: number;
  end: number;
}

export interface Service {
  /** Unique identifier (protocol-port format) */
  id: string;
  /** Human-readable service name */
  name: string;
  /** Network protocol */
  protocol: Protocol;
  /** Port number or range */
  port: number | PortRange;
  /** Primary category */
  category: ServiceCategory;
  /** Optional subcategory for granular filtering */
  subcategory?: string;
  /** Service description */
  description?: string;
  /** Commonly used service flag */
  common?: boolean;
  /** Security risk level */
  riskLevel?: RiskLevel;
  /** Whether traffic is encrypted */
  encryption?: EncryptionStatus;
  /** Compliance frameworks this service relates to */
  compliance?: ComplianceFramework[];
  /** Whether this service is deprecated/legacy */
  deprecated?: boolean;
  /** Recommended secure alternative */
  secureAlternative?: string;
  /** IANA registered service name */
  ianaName?: string;
  /** Associated vendor or standard */
  vendor?: string;
  /** Tags for flexible searching */
  tags?: string[];
  /** Whether this requires special healthcare considerations */
  healthcareCritical?: boolean;
  /** Bidirectional port requirements */
  bidirectional?: boolean;
  /** Related ports that typically accompany this service */
  relatedPorts?: string[];
}

export type ServiceCategory =
  | 'Web Services'
  | 'Network Services'
  | 'Email'
  | 'Remote Access'
  | 'Database'
  | 'File Transfer'
  | 'Authentication'
  | 'Directory Services'
  | 'Troubleshooting'
  | 'Healthcare'
  | 'Biomed'
  | 'Medical Imaging'
  | 'Cloud Services'
  | 'Collaboration'
  | 'VPN'
  | 'Monitoring'
  | 'Container'
  | 'Security'
  | 'Messaging'
  | 'Streaming'
  | 'Gaming'
  | 'IoT'
  | 'Industrial'
  | 'Voice/Video'
  | 'Printing'
  | 'Time Services'
  | 'Name Services'
  | 'Routing'
  | 'Storage'
  | 'Virtualization'
  | 'Development'
  | 'Legacy'
  | 'Vendor Specific'
  | 'Other';

export interface ServiceGroup {
  id: string;
  name: string;
  description: string;
  services: string[];
  category?: ServiceCategory;
}

// ============================================================================
// Comprehensive Service Database
// ============================================================================

export const SERVICES: Service[] = [
  // ══════════════════════════════════════════════════════════════════════════
  // WEB SERVICES
  // ══════════════════════════════════════════════════════════════════════════
  { id: 'tcp-80', name: 'HTTP', protocol: 'TCP', port: 80, category: 'Web Services', common: true, description: 'Hypertext Transfer Protocol', riskLevel: 'medium', encryption: 'unencrypted', secureAlternative: 'tcp-443', ianaName: 'http', tags: ['web', 'browsing', 'cleartext'] },
  { id: 'tcp-443', name: 'HTTPS', protocol: 'TCP', port: 443, category: 'Web Services', common: true, description: 'HTTP Secure (TLS/SSL)', riskLevel: 'low', encryption: 'encrypted', ianaName: 'https', tags: ['web', 'browsing', 'secure', 'tls'], compliance: ['HIPAA', 'PCI-DSS', 'HITRUST'] },
  { id: 'tcp-8080', name: 'HTTP-Proxy', protocol: 'TCP', port: 8080, category: 'Web Services', common: true, description: 'HTTP Proxy / Alternative HTTP', riskLevel: 'medium', encryption: 'unencrypted', tags: ['web', 'proxy', 'development'] },
  { id: 'tcp-8443', name: 'HTTPS-Alt', protocol: 'TCP', port: 8443, category: 'Web Services', common: true, description: 'HTTPS Alternative Port', riskLevel: 'low', encryption: 'encrypted', tags: ['web', 'secure', 'alternative'] },
  { id: 'tcp-8000', name: 'HTTP-Alt-8000', protocol: 'TCP', port: 8000, category: 'Web Services', description: 'HTTP Alternative (Development)', riskLevel: 'medium', encryption: 'unencrypted', tags: ['web', 'development'] },
  { id: 'tcp-8888', name: 'HTTP-Alt-8888', protocol: 'TCP', port: 8888, category: 'Web Services', description: 'HTTP Alternative (Jupyter/Development)', riskLevel: 'medium', encryption: 'unencrypted', tags: ['web', 'development', 'jupyter'] },
  { id: 'tcp-3000', name: 'HTTP-Dev-3000', protocol: 'TCP', port: 3000, category: 'Web Services', description: 'Development Server (Node.js/React)', riskLevel: 'medium', encryption: 'unencrypted', tags: ['web', 'development', 'nodejs'] },
  { id: 'tcp-5000', name: 'HTTP-Dev-5000', protocol: 'TCP', port: 5000, category: 'Web Services', description: 'Development Server (Flask/Python)', riskLevel: 'medium', encryption: 'unencrypted', tags: ['web', 'development', 'python'] },
  { id: 'tcp-4200', name: 'Angular-Dev', protocol: 'TCP', port: 4200, category: 'Web Services', description: 'Angular Development Server', riskLevel: 'medium', encryption: 'unencrypted', tags: ['web', 'development', 'angular'] },
  { id: 'tcp-5173', name: 'Vite-Dev', protocol: 'TCP', port: 5173, category: 'Web Services', description: 'Vite Development Server', riskLevel: 'medium', encryption: 'unencrypted', tags: ['web', 'development', 'vite', 'svelte'] },
  { id: 'tcp-81', name: 'HTTP-Alt-81', protocol: 'TCP', port: 81, category: 'Web Services', description: 'HTTP Alternative Port 81', riskLevel: 'medium', encryption: 'unencrypted', tags: ['web', 'alternative'] },
  { id: 'tcp-8081', name: 'HTTP-Alt-8081', protocol: 'TCP', port: 8081, category: 'Web Services', description: 'HTTP Alternative / Admin Interface', riskLevel: 'medium', encryption: 'unencrypted', tags: ['web', 'admin', 'alternative'] },
  { id: 'tcp-9443', name: 'HTTPS-Alt-9443', protocol: 'TCP', port: 9443, category: 'Web Services', description: 'HTTPS Alternative Port 9443', riskLevel: 'low', encryption: 'encrypted', tags: ['web', 'secure', 'alternative'] },

  // ══════════════════════════════════════════════════════════════════════════
  // NETWORK SERVICES
  // ══════════════════════════════════════════════════════════════════════════
  { id: 'udp-53', name: 'DNS', protocol: 'UDP', port: 53, category: 'Network Services', common: true, description: 'Domain Name System', riskLevel: 'low', encryption: 'unencrypted', ianaName: 'domain', tags: ['dns', 'name-resolution', 'infrastructure'] },
  { id: 'tcp-53', name: 'DNS-TCP', protocol: 'TCP', port: 53, category: 'Network Services', description: 'DNS over TCP (zone transfers, large queries)', riskLevel: 'low', encryption: 'unencrypted', ianaName: 'domain', tags: ['dns', 'zone-transfer'] },
  { id: 'tcp-853', name: 'DNS-over-TLS', protocol: 'TCP', port: 853, category: 'Network Services', description: 'DNS over TLS (DoT)', riskLevel: 'low', encryption: 'encrypted', tags: ['dns', 'secure', 'privacy'], compliance: ['HIPAA'] },
  { id: 'udp-67', name: 'DHCP-Server', protocol: 'UDP', port: 67, category: 'Network Services', common: true, description: 'DHCP Server', riskLevel: 'medium', encryption: 'unencrypted', ianaName: 'bootps', tags: ['dhcp', 'infrastructure', 'ip-assignment'], relatedPorts: ['udp-68'] },
  { id: 'udp-68', name: 'DHCP-Client', protocol: 'UDP', port: 68, category: 'Network Services', common: true, description: 'DHCP Client', riskLevel: 'low', encryption: 'unencrypted', ianaName: 'bootpc', tags: ['dhcp', 'infrastructure'], relatedPorts: ['udp-67'] },
  { id: 'udp-123', name: 'NTP', protocol: 'UDP', port: 123, category: 'Network Services', common: true, description: 'Network Time Protocol', riskLevel: 'low', encryption: 'unencrypted', ianaName: 'ntp', tags: ['time', 'synchronization', 'infrastructure'], compliance: ['HIPAA', 'PCI-DSS'], healthcareCritical: true },
  { id: 'udp-69', name: 'TFTP', protocol: 'UDP', port: 69, category: 'Network Services', description: 'Trivial File Transfer Protocol', riskLevel: 'high', encryption: 'unencrypted', ianaName: 'tftp', tags: ['file-transfer', 'bootstrap', 'network-devices'], compliance: ['PCI-DSS'] },
  { id: 'udp-546', name: 'DHCPv6-Client', protocol: 'UDP', port: 546, category: 'Network Services', description: 'DHCPv6 Client', riskLevel: 'low', encryption: 'unencrypted', tags: ['dhcp', 'ipv6'] },
  { id: 'udp-547', name: 'DHCPv6-Server', protocol: 'UDP', port: 547, category: 'Network Services', description: 'DHCPv6 Server', riskLevel: 'medium', encryption: 'unencrypted', tags: ['dhcp', 'ipv6'] },

  // ══════════════════════════════════════════════════════════════════════════
  // EMAIL SERVICES
  // ══════════════════════════════════════════════════════════════════════════
  { id: 'tcp-25', name: 'SMTP', protocol: 'TCP', port: 25, category: 'Email', common: true, description: 'Simple Mail Transfer Protocol', riskLevel: 'medium', encryption: 'optional', ianaName: 'smtp', tags: ['email', 'mail-transfer'], secureAlternative: 'tcp-465' },
  { id: 'tcp-587', name: 'SMTP-Submission', protocol: 'TCP', port: 587, category: 'Email', common: true, description: 'SMTP Message Submission (STARTTLS)', riskLevel: 'low', encryption: 'optional', ianaName: 'submission', tags: ['email', 'submission', 'starttls'], compliance: ['HIPAA'] },
  { id: 'tcp-465', name: 'SMTPS', protocol: 'TCP', port: 465, category: 'Email', common: true, description: 'SMTP over SSL/TLS (Implicit)', riskLevel: 'low', encryption: 'encrypted', ianaName: 'smtps', tags: ['email', 'secure'], compliance: ['HIPAA'] },
  { id: 'tcp-110', name: 'POP3', protocol: 'TCP', port: 110, category: 'Email', description: 'Post Office Protocol v3', riskLevel: 'high', encryption: 'unencrypted', ianaName: 'pop3', tags: ['email', 'mail-retrieval', 'cleartext'], secureAlternative: 'tcp-995' },
  { id: 'tcp-995', name: 'POP3S', protocol: 'TCP', port: 995, category: 'Email', common: true, description: 'POP3 over SSL/TLS', riskLevel: 'low', encryption: 'encrypted', ianaName: 'pop3s', tags: ['email', 'secure'], compliance: ['HIPAA'] },
  { id: 'tcp-143', name: 'IMAP', protocol: 'TCP', port: 143, category: 'Email', description: 'Internet Message Access Protocol', riskLevel: 'medium', encryption: 'optional', ianaName: 'imap', tags: ['email', 'mail-retrieval'], secureAlternative: 'tcp-993' },
  { id: 'tcp-993', name: 'IMAPS', protocol: 'TCP', port: 993, category: 'Email', common: true, description: 'IMAP over SSL/TLS', riskLevel: 'low', encryption: 'encrypted', ianaName: 'imaps', tags: ['email', 'secure'], compliance: ['HIPAA'] },
  { id: 'tcp-2525', name: 'SMTP-Alt', protocol: 'TCP', port: 2525, category: 'Email', description: 'SMTP Alternative Port', riskLevel: 'medium', encryption: 'optional', tags: ['email', 'alternative'] },

  // ══════════════════════════════════════════════════════════════════════════
  // REMOTE ACCESS
  // ══════════════════════════════════════════════════════════════════════════
  { id: 'tcp-22', name: 'SSH', protocol: 'TCP', port: 22, category: 'Remote Access', common: true, description: 'Secure Shell', riskLevel: 'low', encryption: 'encrypted', ianaName: 'ssh', tags: ['remote', 'secure', 'shell', 'administration'], compliance: ['HIPAA', 'PCI-DSS', 'HITRUST'] },
  { id: 'tcp-23', name: 'Telnet', protocol: 'TCP', port: 23, category: 'Remote Access', description: 'Telnet (Insecure)', riskLevel: 'critical', encryption: 'unencrypted', deprecated: true, secureAlternative: 'tcp-22', ianaName: 'telnet', tags: ['remote', 'legacy', 'insecure', 'cleartext'], compliance: ['PCI-DSS'] },
  { id: 'tcp-3389', name: 'RDP', protocol: 'TCP', port: 3389, category: 'Remote Access', common: true, description: 'Remote Desktop Protocol', riskLevel: 'high', encryption: 'optional', vendor: 'Microsoft', ianaName: 'ms-wbt-server', tags: ['remote', 'desktop', 'windows'], compliance: ['HIPAA'] },
  { id: 'udp-3389', name: 'RDP-UDP', protocol: 'UDP', port: 3389, category: 'Remote Access', description: 'RDP over UDP (Performance)', riskLevel: 'high', encryption: 'optional', vendor: 'Microsoft', tags: ['remote', 'desktop', 'windows'] },
  { id: 'tcp-5900', name: 'VNC', protocol: 'TCP', port: 5900, category: 'Remote Access', common: true, description: 'Virtual Network Computing', riskLevel: 'high', encryption: 'unencrypted', ianaName: 'vnc-server', tags: ['remote', 'desktop', 'cross-platform'] },
  { id: 'tcp-5901', name: 'VNC-1', protocol: 'TCP', port: 5901, category: 'Remote Access', description: 'VNC Display 1', riskLevel: 'high', encryption: 'unencrypted', tags: ['remote', 'desktop'] },
  { id: 'tcp-5902', name: 'VNC-2', protocol: 'TCP', port: 5902, category: 'Remote Access', description: 'VNC Display 2', riskLevel: 'high', encryption: 'unencrypted', tags: ['remote', 'desktop'] },
  { id: 'tcp-5800', name: 'VNC-HTTP', protocol: 'TCP', port: 5800, category: 'Remote Access', description: 'VNC over HTTP (Java Client)', riskLevel: 'high', encryption: 'unencrypted', tags: ['remote', 'desktop', 'web'] },
  { id: 'tcp-5938', name: 'TeamViewer', protocol: 'TCP', port: 5938, category: 'Remote Access', description: 'TeamViewer Remote Desktop', riskLevel: 'medium', encryption: 'encrypted', vendor: 'TeamViewer', tags: ['remote', 'desktop', 'commercial'] },
  { id: 'tcp-8200', name: 'GoToMyPC', protocol: 'TCP', port: 8200, category: 'Remote Access', description: 'GoToMyPC Remote Desktop', riskLevel: 'medium', encryption: 'encrypted', vendor: 'LogMeIn', tags: ['remote', 'desktop', 'commercial'] },
  { id: 'tcp-4899', name: 'Radmin', protocol: 'TCP', port: 4899, category: 'Remote Access', description: 'Radmin Remote Administrator', riskLevel: 'medium', encryption: 'encrypted', vendor: 'Famatech', tags: ['remote', 'desktop', 'commercial'] },
  { id: 'tcp-513', name: 'rlogin', protocol: 'TCP', port: 513, category: 'Remote Access', description: 'Remote Login (BSD)', riskLevel: 'critical', encryption: 'unencrypted', deprecated: true, secureAlternative: 'tcp-22', tags: ['remote', 'legacy', 'insecure'] },
  { id: 'tcp-514-rsh', name: 'rsh', protocol: 'TCP', port: 514, category: 'Remote Access', description: 'Remote Shell (BSD)', riskLevel: 'critical', encryption: 'unencrypted', deprecated: true, secureAlternative: 'tcp-22', tags: ['remote', 'legacy', 'insecure'] },
  { id: 'tcp-512', name: 'rexec', protocol: 'TCP', port: 512, category: 'Remote Access', description: 'Remote Execution', riskLevel: 'critical', encryption: 'unencrypted', deprecated: true, secureAlternative: 'tcp-22', tags: ['remote', 'legacy', 'insecure'] },

  // ══════════════════════════════════════════════════════════════════════════
  // DATABASE SERVICES
  // ══════════════════════════════════════════════════════════════════════════
  { id: 'tcp-1433', name: 'MS-SQL', protocol: 'TCP', port: 1433, category: 'Database', common: true, description: 'Microsoft SQL Server', riskLevel: 'high', encryption: 'optional', vendor: 'Microsoft', ianaName: 'ms-sql-s', tags: ['database', 'relational', 'microsoft'], compliance: ['HIPAA', 'PCI-DSS'], healthcareCritical: true },
  { id: 'udp-1434', name: 'MS-SQL-Browser', protocol: 'UDP', port: 1434, category: 'Database', description: 'SQL Server Browser Service', riskLevel: 'medium', encryption: 'unencrypted', vendor: 'Microsoft', ianaName: 'ms-sql-m', tags: ['database', 'discovery'] },
  { id: 'tcp-3306', name: 'MySQL', protocol: 'TCP', port: 3306, category: 'Database', common: true, description: 'MySQL / MariaDB Database', riskLevel: 'high', encryption: 'optional', ianaName: 'mysql', tags: ['database', 'relational', 'open-source'], compliance: ['HIPAA'], healthcareCritical: true },
  { id: 'tcp-33060', name: 'MySQL-X', protocol: 'TCP', port: 33060, category: 'Database', description: 'MySQL X Protocol', riskLevel: 'high', encryption: 'optional', tags: ['database', 'relational'] },
  { id: 'tcp-1521', name: 'Oracle', protocol: 'TCP', port: 1521, category: 'Database', common: true, description: 'Oracle Database TNS Listener', riskLevel: 'high', encryption: 'optional', vendor: 'Oracle', ianaName: 'oracle', tags: ['database', 'relational', 'enterprise'], compliance: ['HIPAA', 'PCI-DSS'], healthcareCritical: true },
  { id: 'tcp-1522', name: 'Oracle-Alt', protocol: 'TCP', port: 1522, category: 'Database', description: 'Oracle Database Alternative', riskLevel: 'high', encryption: 'optional', vendor: 'Oracle', tags: ['database', 'relational'] },
  { id: 'tcp-5432', name: 'PostgreSQL', protocol: 'TCP', port: 5432, category: 'Database', common: true, description: 'PostgreSQL Database', riskLevel: 'high', encryption: 'optional', ianaName: 'postgresql', tags: ['database', 'relational', 'open-source'], compliance: ['HIPAA'], healthcareCritical: true },
  { id: 'tcp-27017', name: 'MongoDB', protocol: 'TCP', port: 27017, category: 'Database', common: true, description: 'MongoDB Database', riskLevel: 'high', encryption: 'optional', tags: ['database', 'nosql', 'document'] },
  { id: 'tcp-27018', name: 'MongoDB-Shard', protocol: 'TCP', port: 27018, category: 'Database', description: 'MongoDB Shard Server', riskLevel: 'high', encryption: 'optional', tags: ['database', 'nosql', 'sharding'] },
  { id: 'tcp-27019', name: 'MongoDB-Config', protocol: 'TCP', port: 27019, category: 'Database', description: 'MongoDB Config Server', riskLevel: 'high', encryption: 'optional', tags: ['database', 'nosql', 'config'] },
  { id: 'tcp-6379', name: 'Redis', protocol: 'TCP', port: 6379, category: 'Database', common: true, description: 'Redis In-Memory Database', riskLevel: 'high', encryption: 'unencrypted', tags: ['database', 'cache', 'nosql'] },
  { id: 'tcp-6380', name: 'Redis-TLS', protocol: 'TCP', port: 6380, category: 'Database', description: 'Redis over TLS', riskLevel: 'medium', encryption: 'encrypted', tags: ['database', 'cache', 'secure'] },
  { id: 'tcp-9042', name: 'Cassandra', protocol: 'TCP', port: 9042, category: 'Database', description: 'Apache Cassandra CQL', riskLevel: 'high', encryption: 'optional', tags: ['database', 'nosql', 'distributed'] },
  { id: 'tcp-9160', name: 'Cassandra-Thrift', protocol: 'TCP', port: 9160, category: 'Database', description: 'Cassandra Thrift Client', riskLevel: 'high', encryption: 'unencrypted', deprecated: true, tags: ['database', 'nosql', 'legacy'] },
  { id: 'tcp-7000', name: 'Cassandra-Cluster', protocol: 'TCP', port: 7000, category: 'Database', description: 'Cassandra Inter-node Cluster', riskLevel: 'high', encryption: 'optional', tags: ['database', 'nosql', 'cluster'] },
  { id: 'tcp-50000', name: 'DB2', protocol: 'TCP', port: 50000, category: 'Database', description: 'IBM DB2 Database', riskLevel: 'high', encryption: 'optional', vendor: 'IBM', tags: ['database', 'relational', 'enterprise'], compliance: ['HIPAA'], healthcareCritical: true },
  { id: 'tcp-11211', name: 'Memcached', protocol: 'TCP', port: 11211, category: 'Database', description: 'Memcached Caching System', riskLevel: 'high', encryption: 'unencrypted', tags: ['database', 'cache'] },
  { id: 'tcp-9200', name: 'Elasticsearch', protocol: 'TCP', port: 9200, category: 'Database', common: true, description: 'Elasticsearch REST API', riskLevel: 'high', encryption: 'optional', tags: ['database', 'search', 'nosql'] },
  { id: 'tcp-9300', name: 'Elasticsearch-Transport', protocol: 'TCP', port: 9300, category: 'Database', description: 'Elasticsearch Transport/Cluster', riskLevel: 'high', encryption: 'optional', tags: ['database', 'search', 'cluster'] },
  { id: 'tcp-7474', name: 'Neo4j', protocol: 'TCP', port: 7474, category: 'Database', description: 'Neo4j Graph Database HTTP', riskLevel: 'high', encryption: 'unencrypted', tags: ['database', 'graph', 'nosql'] },
  { id: 'tcp-7687', name: 'Neo4j-Bolt', protocol: 'TCP', port: 7687, category: 'Database', description: 'Neo4j Bolt Protocol', riskLevel: 'high', encryption: 'optional', tags: ['database', 'graph'] },
  { id: 'tcp-8086', name: 'InfluxDB', protocol: 'TCP', port: 8086, category: 'Database', description: 'InfluxDB Time Series Database', riskLevel: 'high', encryption: 'optional', tags: ['database', 'timeseries', 'metrics'] },
  { id: 'tcp-9000-clickhouse', name: 'ClickHouse', protocol: 'TCP', port: 9000, category: 'Database', description: 'ClickHouse Native Protocol', riskLevel: 'high', encryption: 'optional', tags: ['database', 'analytics', 'columnar'] },
  { id: 'tcp-8123', name: 'ClickHouse-HTTP', protocol: 'TCP', port: 8123, category: 'Database', description: 'ClickHouse HTTP Interface', riskLevel: 'high', encryption: 'optional', tags: ['database', 'analytics'] },
  { id: 'tcp-2181', name: 'ZooKeeper', protocol: 'TCP', port: 2181, category: 'Database', description: 'Apache ZooKeeper Client Port', riskLevel: 'high', encryption: 'unencrypted', tags: ['coordination', 'distributed'] },
  { id: 'tcp-2888', name: 'ZooKeeper-Peer', protocol: 'TCP', port: 2888, category: 'Database', description: 'ZooKeeper Peer Communication', riskLevel: 'high', encryption: 'unencrypted', tags: ['coordination', 'cluster'] },
  { id: 'tcp-3888', name: 'ZooKeeper-Election', protocol: 'TCP', port: 3888, category: 'Database', description: 'ZooKeeper Leader Election', riskLevel: 'high', encryption: 'unencrypted', tags: ['coordination', 'cluster'] },

  // ══════════════════════════════════════════════════════════════════════════
  // FILE TRANSFER
  // ══════════════════════════════════════════════════════════════════════════
  { id: 'tcp-21', name: 'FTP-Control', protocol: 'TCP', port: 21, category: 'File Transfer', common: true, description: 'FTP Control Channel', riskLevel: 'critical', encryption: 'unencrypted', secureAlternative: 'tcp-22', ianaName: 'ftp', tags: ['file-transfer', 'legacy', 'cleartext'], compliance: ['PCI-DSS', 'HIPAA'] },
  { id: 'tcp-20', name: 'FTP-Data', protocol: 'TCP', port: 20, category: 'File Transfer', description: 'FTP Data Channel (Active)', riskLevel: 'critical', encryption: 'unencrypted', ianaName: 'ftp-data', tags: ['file-transfer', 'legacy'], relatedPorts: ['tcp-21'] },
  { id: 'tcp-990', name: 'FTPS-Control', protocol: 'TCP', port: 990, category: 'File Transfer', description: 'FTP over SSL/TLS (Implicit)', riskLevel: 'low', encryption: 'encrypted', ianaName: 'ftps', tags: ['file-transfer', 'secure'], compliance: ['HIPAA'] },
  { id: 'tcp-989', name: 'FTPS-Data', protocol: 'TCP', port: 989, category: 'File Transfer', description: 'FTPS Data Channel', riskLevel: 'low', encryption: 'encrypted', ianaName: 'ftps-data', tags: ['file-transfer', 'secure'], relatedPorts: ['tcp-990'] },
  { id: 'tcp-22-sftp', name: 'SFTP', protocol: 'TCP', port: 22, category: 'File Transfer', common: true, description: 'SSH File Transfer Protocol', riskLevel: 'low', encryption: 'encrypted', tags: ['file-transfer', 'secure'], compliance: ['HIPAA', 'PCI-DSS'] },
  { id: 'tcp-445', name: 'SMB', protocol: 'TCP', port: 445, category: 'File Transfer', common: true, description: 'Server Message Block (Direct)', riskLevel: 'high', encryption: 'optional', vendor: 'Microsoft', ianaName: 'microsoft-ds', tags: ['file-transfer', 'windows', 'shares'], compliance: ['HIPAA'] },
  { id: 'tcp-139', name: 'NetBIOS-Session', protocol: 'TCP', port: 139, category: 'File Transfer', description: 'NetBIOS Session Service (SMB over NetBIOS)', riskLevel: 'high', encryption: 'unencrypted', vendor: 'Microsoft', ianaName: 'netbios-ssn', tags: ['file-transfer', 'windows', 'legacy'] },
  { id: 'tcp-2049', name: 'NFS', protocol: 'TCP', port: 2049, category: 'File Transfer', common: true, description: 'Network File System', riskLevel: 'high', encryption: 'optional', ianaName: 'nfs', tags: ['file-transfer', 'unix', 'network-storage'], compliance: ['HIPAA'] },
  { id: 'udp-2049', name: 'NFS-UDP', protocol: 'UDP', port: 2049, category: 'File Transfer', description: 'NFS over UDP', riskLevel: 'high', encryption: 'unencrypted', tags: ['file-transfer', 'unix'] },
  { id: 'tcp-111', name: 'RPC-Portmapper', protocol: 'TCP', port: 111, category: 'File Transfer', description: 'RPC Portmapper (NFS)', riskLevel: 'high', encryption: 'unencrypted', ianaName: 'sunrpc', tags: ['rpc', 'nfs'], relatedPorts: ['tcp-2049'] },
  { id: 'udp-111', name: 'RPC-Portmapper-UDP', protocol: 'UDP', port: 111, category: 'File Transfer', description: 'RPC Portmapper UDP', riskLevel: 'high', encryption: 'unencrypted', tags: ['rpc', 'nfs'] },
  { id: 'tcp-873', name: 'rsync', protocol: 'TCP', port: 873, category: 'File Transfer', description: 'rsync File Synchronization', riskLevel: 'medium', encryption: 'unencrypted', ianaName: 'rsync', tags: ['file-transfer', 'synchronization', 'backup'] },
  { id: 'tcp-548', name: 'AFP', protocol: 'TCP', port: 548, category: 'File Transfer', description: 'Apple Filing Protocol', riskLevel: 'medium', encryption: 'optional', vendor: 'Apple', ianaName: 'afp', tags: ['file-transfer', 'apple', 'mac'], deprecated: true, secureAlternative: 'tcp-445' },
  { id: 'tcp-9418', name: 'Git', protocol: 'TCP', port: 9418, category: 'File Transfer', description: 'Git Protocol', riskLevel: 'medium', encryption: 'unencrypted', tags: ['version-control', 'development'] },

  // ══════════════════════════════════════════════════════════════════════════
  // AUTHENTICATION & DIRECTORY SERVICES
  // ══════════════════════════════════════════════════════════════════════════
  { id: 'tcp-389', name: 'LDAP', protocol: 'TCP', port: 389, category: 'Authentication', common: true, description: 'Lightweight Directory Access Protocol', riskLevel: 'medium', encryption: 'optional', ianaName: 'ldap', tags: ['directory', 'authentication', 'identity'], compliance: ['HIPAA'], healthcareCritical: true },
  { id: 'udp-389', name: 'LDAP-UDP', protocol: 'UDP', port: 389, category: 'Authentication', description: 'LDAP over UDP (CLDAP)', riskLevel: 'medium', encryption: 'unencrypted', tags: ['directory', 'discovery'] },
  { id: 'tcp-636', name: 'LDAPS', protocol: 'TCP', port: 636, category: 'Authentication', common: true, description: 'LDAP over SSL/TLS', riskLevel: 'low', encryption: 'encrypted', ianaName: 'ldaps', tags: ['directory', 'authentication', 'secure'], compliance: ['HIPAA', 'PCI-DSS'], healthcareCritical: true },
  { id: 'tcp-3268', name: 'LDAP-GC', protocol: 'TCP', port: 3268, category: 'Authentication', description: 'LDAP Global Catalog', riskLevel: 'medium', encryption: 'optional', vendor: 'Microsoft', tags: ['directory', 'active-directory'] },
  { id: 'tcp-3269', name: 'LDAPS-GC', protocol: 'TCP', port: 3269, category: 'Authentication', description: 'LDAP Global Catalog SSL', riskLevel: 'low', encryption: 'encrypted', vendor: 'Microsoft', tags: ['directory', 'active-directory', 'secure'] },
  { id: 'tcp-88', name: 'Kerberos', protocol: 'TCP', port: 88, category: 'Authentication', common: true, description: 'Kerberos Authentication', riskLevel: 'low', encryption: 'encrypted', ianaName: 'kerberos', tags: ['authentication', 'sso', 'active-directory'], compliance: ['HIPAA'], healthcareCritical: true },
  { id: 'udp-88', name: 'Kerberos-UDP', protocol: 'UDP', port: 88, category: 'Authentication', common: true, description: 'Kerberos UDP', riskLevel: 'low', encryption: 'encrypted', tags: ['authentication', 'sso'] },
  { id: 'tcp-464', name: 'Kerberos-Password', protocol: 'TCP', port: 464, category: 'Authentication', description: 'Kerberos Password Change', riskLevel: 'medium', encryption: 'encrypted', tags: ['authentication', 'password'] },
  { id: 'udp-464', name: 'Kerberos-Password-UDP', protocol: 'UDP', port: 464, category: 'Authentication', description: 'Kerberos Password Change UDP', riskLevel: 'medium', encryption: 'encrypted', tags: ['authentication', 'password'] },
  { id: 'udp-1812', name: 'RADIUS-Auth', protocol: 'UDP', port: 1812, category: 'Authentication', common: true, description: 'RADIUS Authentication', riskLevel: 'medium', encryption: 'proprietary', ianaName: 'radius', tags: ['authentication', 'network-access', 'nac'], compliance: ['HIPAA'], healthcareCritical: true },
  { id: 'udp-1813', name: 'RADIUS-Accounting', protocol: 'UDP', port: 1813, category: 'Authentication', common: true, description: 'RADIUS Accounting', riskLevel: 'low', encryption: 'proprietary', ianaName: 'radius-acct', tags: ['authentication', 'accounting'], relatedPorts: ['udp-1812'] },
  { id: 'tcp-1812', name: 'RADIUS-TCP', protocol: 'TCP', port: 1812, category: 'Authentication', description: 'RADIUS over TCP', riskLevel: 'medium', encryption: 'proprietary', tags: ['authentication', 'network-access'] },
  { id: 'udp-1645', name: 'RADIUS-Auth-Old', protocol: 'UDP', port: 1645, category: 'Authentication', description: 'RADIUS Authentication (Legacy)', riskLevel: 'medium', encryption: 'proprietary', deprecated: true, secureAlternative: 'udp-1812', tags: ['authentication', 'legacy'] },
  { id: 'udp-1646', name: 'RADIUS-Acct-Old', protocol: 'UDP', port: 1646, category: 'Authentication', description: 'RADIUS Accounting (Legacy)', riskLevel: 'low', encryption: 'proprietary', deprecated: true, secureAlternative: 'udp-1813', tags: ['authentication', 'legacy'] },
  { id: 'tcp-2083', name: 'RADIUS-TLS', protocol: 'TCP', port: 2083, category: 'Authentication', description: 'RADIUS over TLS (RadSec)', riskLevel: 'low', encryption: 'encrypted', tags: ['authentication', 'secure'], compliance: ['HIPAA'] },
  { id: 'tcp-49', name: 'TACACS', protocol: 'TCP', port: 49, category: 'Authentication', common: true, description: 'TACACS+ Authentication', riskLevel: 'medium', encryption: 'proprietary', ianaName: 'tacacs', tags: ['authentication', 'network-devices', 'cisco'], compliance: ['HIPAA'] },
  { id: 'tcp-1080', name: 'SOCKS', protocol: 'TCP', port: 1080, category: 'Authentication', description: 'SOCKS Proxy', riskLevel: 'high', encryption: 'unencrypted', ianaName: 'socks', tags: ['proxy', 'tunneling'] },

  // ══════════════════════════════════════════════════════════════════════════
  // MONITORING & MANAGEMENT
  // ══════════════════════════════════════════════════════════════════════════
  { id: 'udp-161', name: 'SNMP', protocol: 'UDP', port: 161, category: 'Troubleshooting', common: true, description: 'Simple Network Management Protocol', riskLevel: 'high', encryption: 'unencrypted', ianaName: 'snmp', tags: ['monitoring', 'network-management', 'snmp'] },
  { id: 'udp-162', name: 'SNMP-Trap', protocol: 'UDP', port: 162, category: 'Troubleshooting', common: true, description: 'SNMP Trap Receiver', riskLevel: 'medium', encryption: 'unencrypted', ianaName: 'snmptrap', tags: ['monitoring', 'alerts'], relatedPorts: ['udp-161'] },
  { id: 'tcp-161', name: 'SNMP-TCP', protocol: 'TCP', port: 161, category: 'Troubleshooting', description: 'SNMP over TCP', riskLevel: 'high', encryption: 'unencrypted', tags: ['monitoring', 'network-management'] },
  { id: 'udp-10161', name: 'SNMP-TLS', protocol: 'UDP', port: 10161, category: 'Troubleshooting', description: 'SNMP over DTLS', riskLevel: 'low', encryption: 'encrypted', tags: ['monitoring', 'secure'] },
  { id: 'udp-10162', name: 'SNMP-Trap-TLS', protocol: 'UDP', port: 10162, category: 'Troubleshooting', description: 'SNMP Trap over DTLS', riskLevel: 'low', encryption: 'encrypted', tags: ['monitoring', 'alerts', 'secure'] },
  { id: 'udp-514', name: 'Syslog', protocol: 'UDP', port: 514, category: 'Troubleshooting', common: true, description: 'System Logging Protocol', riskLevel: 'medium', encryption: 'unencrypted', ianaName: 'syslog', tags: ['logging', 'monitoring'], compliance: ['HIPAA', 'PCI-DSS'] },
  { id: 'tcp-514', name: 'Syslog-TCP', protocol: 'TCP', port: 514, category: 'Troubleshooting', description: 'Syslog over TCP (Reliable)', riskLevel: 'medium', encryption: 'unencrypted', tags: ['logging', 'reliable'] },
  { id: 'tcp-601', name: 'Syslog-Reliable', protocol: 'TCP', port: 601, category: 'Troubleshooting', description: 'Syslog Reliable Delivery', riskLevel: 'medium', encryption: 'unencrypted', ianaName: 'syslog-conn', tags: ['logging', 'reliable'] },
  { id: 'tcp-6514', name: 'Syslog-TLS', protocol: 'TCP', port: 6514, category: 'Troubleshooting', common: true, description: 'Syslog over TLS', riskLevel: 'low', encryption: 'encrypted', ianaName: 'syslog-tls', tags: ['logging', 'secure'], compliance: ['HIPAA', 'PCI-DSS'] },
  { id: 'tcp-135', name: 'MS-RPC', protocol: 'TCP', port: 135, category: 'Troubleshooting', description: 'Microsoft RPC Endpoint Mapper', riskLevel: 'high', encryption: 'unencrypted', vendor: 'Microsoft', ianaName: 'epmap', tags: ['rpc', 'windows'] },
  { id: 'udp-137', name: 'NetBIOS-NS', protocol: 'UDP', port: 137, category: 'Troubleshooting', description: 'NetBIOS Name Service', riskLevel: 'high', encryption: 'unencrypted', vendor: 'Microsoft', ianaName: 'netbios-ns', tags: ['netbios', 'name-resolution', 'windows'] },
  { id: 'udp-138', name: 'NetBIOS-DGM', protocol: 'UDP', port: 138, category: 'Troubleshooting', description: 'NetBIOS Datagram Service', riskLevel: 'high', encryption: 'unencrypted', vendor: 'Microsoft', ianaName: 'netbios-dgm', tags: ['netbios', 'browsing', 'windows'] },
  { id: 'tcp-5985', name: 'WinRM-HTTP', protocol: 'TCP', port: 5985, category: 'Troubleshooting', common: true, description: 'Windows Remote Management HTTP', riskLevel: 'medium', encryption: 'unencrypted', vendor: 'Microsoft', ianaName: 'wsman', tags: ['remote-management', 'powershell', 'windows'] },
  { id: 'tcp-5986', name: 'WinRM-HTTPS', protocol: 'TCP', port: 5986, category: 'Troubleshooting', common: true, description: 'Windows Remote Management HTTPS', riskLevel: 'low', encryption: 'encrypted', vendor: 'Microsoft', ianaName: 'wsmans', tags: ['remote-management', 'powershell', 'secure'], compliance: ['HIPAA'] },
  { id: 'tcp-9090', name: 'Prometheus', protocol: 'TCP', port: 9090, category: 'Monitoring', common: true, description: 'Prometheus Metrics Server', riskLevel: 'medium', encryption: 'optional', tags: ['monitoring', 'metrics', 'cloud-native'] },
  { id: 'tcp-9091', name: 'Prometheus-Pushgateway', protocol: 'TCP', port: 9091, category: 'Monitoring', description: 'Prometheus Pushgateway', riskLevel: 'medium', encryption: 'optional', tags: ['monitoring', 'metrics'] },
  { id: 'tcp-9093', name: 'Alertmanager', protocol: 'TCP', port: 9093, category: 'Monitoring', description: 'Prometheus Alertmanager', riskLevel: 'medium', encryption: 'optional', tags: ['monitoring', 'alerting'] },
  { id: 'tcp-9100', name: 'Node-Exporter', protocol: 'TCP', port: 9100, category: 'Monitoring', description: 'Prometheus Node Exporter', riskLevel: 'medium', encryption: 'unencrypted', tags: ['monitoring', 'metrics', 'linux'] },
  { id: 'tcp-9182', name: 'Windows-Exporter', protocol: 'TCP', port: 9182, category: 'Monitoring', description: 'Prometheus Windows Exporter', riskLevel: 'medium', encryption: 'unencrypted', tags: ['monitoring', 'metrics', 'windows'] },
  { id: 'tcp-3000-grafana', name: 'Grafana', protocol: 'TCP', port: 3000, category: 'Monitoring', common: true, description: 'Grafana Dashboard', riskLevel: 'medium', encryption: 'optional', tags: ['monitoring', 'visualization', 'dashboards'] },
  { id: 'tcp-5601', name: 'Kibana', protocol: 'TCP', port: 5601, category: 'Monitoring', common: true, description: 'Kibana Dashboard', riskLevel: 'medium', encryption: 'optional', vendor: 'Elastic', tags: ['monitoring', 'visualization', 'elk'] },
  { id: 'tcp-9600', name: 'Logstash', protocol: 'TCP', port: 9600, category: 'Monitoring', description: 'Logstash API', riskLevel: 'medium', encryption: 'optional', vendor: 'Elastic', tags: ['logging', 'pipeline', 'elk'] },
  { id: 'tcp-5044', name: 'Beats', protocol: 'TCP', port: 5044, category: 'Monitoring', description: 'Elastic Beats / Logstash Beats Input', riskLevel: 'medium', encryption: 'optional', vendor: 'Elastic', tags: ['logging', 'agent', 'elk'] },
  { id: 'tcp-8089', name: 'Splunk-Management', protocol: 'TCP', port: 8089, category: 'Monitoring', description: 'Splunk Management Port', riskLevel: 'high', encryption: 'encrypted', vendor: 'Splunk', tags: ['siem', 'logging'] },
  { id: 'tcp-9997', name: 'Splunk-Forwarder', protocol: 'TCP', port: 9997, category: 'Monitoring', description: 'Splunk Forwarder Receiving', riskLevel: 'medium', encryption: 'optional', vendor: 'Splunk', tags: ['siem', 'logging'] },
  { id: 'tcp-8088', name: 'Splunk-HEC', protocol: 'TCP', port: 8088, category: 'Monitoring', description: 'Splunk HTTP Event Collector', riskLevel: 'medium', encryption: 'optional', vendor: 'Splunk', tags: ['siem', 'logging', 'api'] },
  { id: 'tcp-10050', name: 'Zabbix-Agent', protocol: 'TCP', port: 10050, category: 'Monitoring', description: 'Zabbix Agent', riskLevel: 'medium', encryption: 'optional', tags: ['monitoring', 'agent'] },
  { id: 'tcp-10051', name: 'Zabbix-Server', protocol: 'TCP', port: 10051, category: 'Monitoring', description: 'Zabbix Server/Proxy', riskLevel: 'medium', encryption: 'optional', tags: ['monitoring', 'server'] },
  { id: 'tcp-5665', name: 'Icinga2', protocol: 'TCP', port: 5665, category: 'Monitoring', description: 'Icinga 2 API', riskLevel: 'medium', encryption: 'encrypted', tags: ['monitoring', 'nagios-fork'] },
  { id: 'tcp-5666', name: 'NRPE', protocol: 'TCP', port: 5666, category: 'Monitoring', description: 'Nagios Remote Plugin Executor', riskLevel: 'medium', encryption: 'optional', tags: ['monitoring', 'nagios'] },

  // ══════════════════════════════════════════════════════════════════════════
  // TROUBLESHOOTING / DIAGNOSTIC
  // ══════════════════════════════════════════════════════════════════════════
  { id: 'tcp-7', name: 'Echo', protocol: 'TCP', port: 7, category: 'Troubleshooting', description: 'Echo Protocol', riskLevel: 'low', encryption: 'unencrypted', ianaName: 'echo', tags: ['diagnostic', 'testing'] },
  { id: 'udp-7', name: 'Echo-UDP', protocol: 'UDP', port: 7, category: 'Troubleshooting', description: 'Echo UDP', riskLevel: 'low', encryption: 'unencrypted', tags: ['diagnostic', 'testing'] },
  { id: 'tcp-9', name: 'Discard', protocol: 'TCP', port: 9, category: 'Troubleshooting', description: 'Discard Protocol', riskLevel: 'low', encryption: 'unencrypted', ianaName: 'discard', tags: ['diagnostic', 'testing'] },
  { id: 'udp-9', name: 'Discard-UDP', protocol: 'UDP', port: 9, category: 'Troubleshooting', description: 'Discard UDP / Wake-on-LAN', riskLevel: 'low', encryption: 'unencrypted', tags: ['diagnostic', 'wol'] },
  { id: 'tcp-13', name: 'Daytime', protocol: 'TCP', port: 13, category: 'Troubleshooting', description: 'Daytime Protocol', riskLevel: 'low', encryption: 'unencrypted', ianaName: 'daytime', tags: ['diagnostic', 'time'] },
  { id: 'tcp-19', name: 'Chargen', protocol: 'TCP', port: 19, category: 'Troubleshooting', description: 'Character Generator', riskLevel: 'medium', encryption: 'unencrypted', ianaName: 'chargen', tags: ['diagnostic', 'amplification'] },
  { id: 'udp-19', name: 'Chargen-UDP', protocol: 'UDP', port: 19, category: 'Troubleshooting', description: 'Chargen UDP (Amplification Risk)', riskLevel: 'high', encryption: 'unencrypted', tags: ['diagnostic', 'amplification'] },

  // ══════════════════════════════════════════════════════════════════════════
  // HEALTHCARE SERVICES
  // ══════════════════════════════════════════════════════════════════════════
  { id: 'tcp-104', name: 'DICOM', protocol: 'TCP', port: 104, category: 'Healthcare', common: true, description: 'Digital Imaging and Communications in Medicine', riskLevel: 'high', encryption: 'optional', ianaName: 'dicom', tags: ['medical-imaging', 'radiology', 'phi'], compliance: ['HIPAA', 'HITRUST'], healthcareCritical: true },
  { id: 'tcp-2761', name: 'DICOM-TLS', protocol: 'TCP', port: 2761, category: 'Healthcare', description: 'DICOM over TLS', riskLevel: 'low', encryption: 'encrypted', tags: ['medical-imaging', 'secure', 'phi'], compliance: ['HIPAA', 'HITRUST'], healthcareCritical: true },
  { id: 'tcp-2762', name: 'DICOM-ISCL', protocol: 'TCP', port: 2762, category: 'Healthcare', description: 'DICOM Integrated Secure Communication Layer', riskLevel: 'low', encryption: 'encrypted', tags: ['medical-imaging', 'secure'], compliance: ['HIPAA'] },
  { id: 'tcp-11112', name: 'DICOM-Alt', protocol: 'TCP', port: 11112, category: 'Healthcare', description: 'DICOM Alternative Port', riskLevel: 'high', encryption: 'optional', tags: ['medical-imaging', 'alternative'], compliance: ['HIPAA'], healthcareCritical: true },
  { id: 'tcp-2575', name: 'HL7-MLLP', protocol: 'TCP', port: 2575, category: 'Healthcare', common: true, description: 'HL7 Minimal Lower Layer Protocol', riskLevel: 'high', encryption: 'unencrypted', tags: ['hl7', 'integration', 'phi', 'ehr'], compliance: ['HIPAA', 'HITRUST'], healthcareCritical: true },
  { id: 'tcp-6661', name: 'HL7-MLLP-Alt', protocol: 'TCP', port: 6661, category: 'Healthcare', description: 'HL7 MLLP Alternative Port', riskLevel: 'high', encryption: 'unencrypted', tags: ['hl7', 'integration'], compliance: ['HIPAA'] },
  { id: 'tcp-6662', name: 'HL7-MLLP-Alt-2', protocol: 'TCP', port: 6662, category: 'Healthcare', description: 'HL7 MLLP Alternative Port 2', riskLevel: 'high', encryption: 'unencrypted', tags: ['hl7', 'integration'], compliance: ['HIPAA'] },
  { id: 'tcp-443-fhir', name: 'FHIR', protocol: 'TCP', port: 443, category: 'Healthcare', common: true, description: 'Fast Healthcare Interoperability Resources (REST)', riskLevel: 'low', encryption: 'encrypted', tags: ['fhir', 'api', 'interoperability', 'phi'], compliance: ['HIPAA', 'HITRUST'], healthcareCritical: true },
  { id: 'tcp-8080-fhir', name: 'FHIR-Dev', protocol: 'TCP', port: 8080, category: 'Healthcare', description: 'FHIR Development/Test Server', riskLevel: 'medium', encryption: 'unencrypted', tags: ['fhir', 'development'] },
  { id: 'tcp-8529', name: 'Epic-Interconnect', protocol: 'TCP', port: 8529, category: 'Healthcare', description: 'Epic Interconnect', riskLevel: 'high', encryption: 'optional', vendor: 'Epic', tags: ['ehr', 'epic', 'integration'], compliance: ['HIPAA'], healthcareCritical: true },
  { id: 'tcp-8443-mirth', name: 'Mirth-Connect', protocol: 'TCP', port: 8443, category: 'Healthcare', description: 'Mirth Connect Integration Engine Admin', riskLevel: 'medium', encryption: 'encrypted', vendor: 'NextGen', tags: ['integration-engine', 'hl7'], compliance: ['HIPAA'] },
  { id: 'tcp-8080-mirth', name: 'Mirth-HTTP', protocol: 'TCP', port: 8080, category: 'Healthcare', description: 'Mirth Connect HTTP Listener', riskLevel: 'medium', encryption: 'unencrypted', vendor: 'NextGen', tags: ['integration-engine'] },
  { id: 'tcp-9661', name: 'Rhapsody', protocol: 'TCP', port: 9661, category: 'Healthcare', description: 'Rhapsody Integration Engine', riskLevel: 'medium', encryption: 'optional', vendor: 'Rhapsody Health', tags: ['integration-engine', 'hl7'], compliance: ['HIPAA'] },

  // ══════════════════════════════════════════════════════════════════════════
  // BIOMEDICAL / MEDICAL DEVICES
  // ══════════════════════════════════════════════════════════════════════════
  { id: 'tcp-104-pacs', name: 'PACS', protocol: 'TCP', port: 104, category: 'Biomed', common: true, description: 'Picture Archiving and Communication System', riskLevel: 'high', encryption: 'optional', tags: ['medical-imaging', 'storage', 'dicom'], compliance: ['HIPAA'], healthcareCritical: true },
  { id: 'tcp-11112-pacs', name: 'PACS-Alt', protocol: 'TCP', port: 11112, category: 'Biomed', description: 'PACS Alternative Port', riskLevel: 'high', encryption: 'optional', tags: ['medical-imaging', 'storage'], compliance: ['HIPAA'], healthcareCritical: true },
  { id: 'tcp-104-ris', name: 'RIS', protocol: 'TCP', port: 104, category: 'Biomed', description: 'Radiology Information System', riskLevel: 'high', encryption: 'optional', tags: ['radiology', 'workflow'], compliance: ['HIPAA'], healthcareCritical: true },
  { id: 'tcp-2575-lis', name: 'LIS', protocol: 'TCP', port: 2575, category: 'Biomed', description: 'Laboratory Information System', riskLevel: 'high', encryption: 'unencrypted', tags: ['laboratory', 'hl7'], compliance: ['HIPAA'], healthcareCritical: true },
  { id: 'tcp-502', name: 'Modbus-TCP', protocol: 'TCP', port: 502, category: 'Biomed', description: 'Modbus TCP (Medical Devices/Building Systems)', riskLevel: 'high', encryption: 'unencrypted', ianaName: 'mbap', tags: ['industrial', 'scada', 'iot'] },
  { id: 'udp-47808', name: 'BACnet', protocol: 'UDP', port: 47808, category: 'Biomed', description: 'Building Automation and Control Networks', riskLevel: 'high', encryption: 'unencrypted', ianaName: 'bacnet', tags: ['building-automation', 'hvac', 'facilities'] },
  { id: 'tcp-20000', name: 'Patient-Monitor', protocol: 'TCP', port: 20000, category: 'Biomed', description: 'Patient Monitor Generic Port', riskLevel: 'high', encryption: 'optional', tags: ['patient-monitoring', 'vital-signs'], compliance: ['HIPAA'], healthcareCritical: true },
  { id: 'tcp-24224', name: 'GE-Monitor', protocol: 'TCP', port: 24224, category: 'Biomed', description: 'GE Healthcare Patient Monitor', riskLevel: 'high', encryption: 'optional', vendor: 'GE Healthcare', tags: ['patient-monitoring', 'ge'], compliance: ['HIPAA'], healthcareCritical: true },
  { id: 'tcp-4000', name: 'Philips-Monitor', protocol: 'TCP', port: 4000, category: 'Biomed', description: 'Philips IntelliVue Monitor', riskLevel: 'high', encryption: 'optional', vendor: 'Philips', tags: ['patient-monitoring', 'philips'], compliance: ['HIPAA'], healthcareCritical: true },
  { id: 'tcp-5000-infusion', name: 'Infusion-Pump', protocol: 'TCP', port: 5000, category: 'Biomed', description: 'Infusion Pump Communication', riskLevel: 'critical', encryption: 'optional', tags: ['infusion', 'drug-delivery'], compliance: ['HIPAA'], healthcareCritical: true },
  { id: 'tcp-9100-nurse', name: 'Nurse-Call', protocol: 'TCP', port: 9100, category: 'Biomed', description: 'Nurse Call System', riskLevel: 'medium', encryption: 'optional', tags: ['nurse-call', 'clinical-workflow'], compliance: ['HIPAA'], healthcareCritical: true },

  // ══════════════════════════════════════════════════════════════════════════
  // MEDICAL IMAGING (EXTENDED)
  // ══════════════════════════════════════════════════════════════════════════
  { id: 'tcp-4242', name: 'Orthanc-DICOM', protocol: 'TCP', port: 4242, category: 'Medical Imaging', description: 'Orthanc DICOM Server', riskLevel: 'high', encryption: 'optional', tags: ['dicom', 'open-source', 'pacs'], compliance: ['HIPAA'] },
  { id: 'tcp-8042', name: 'Orthanc-REST', protocol: 'TCP', port: 8042, category: 'Medical Imaging', description: 'Orthanc REST API', riskLevel: 'high', encryption: 'optional', tags: ['dicom', 'api'], compliance: ['HIPAA'] },
  { id: 'tcp-4007', name: 'dcm4chee', protocol: 'TCP', port: 4007, category: 'Medical Imaging', description: 'dcm4chee Archive', riskLevel: 'high', encryption: 'optional', tags: ['dicom', 'open-source', 'pacs'], compliance: ['HIPAA'] },
  { id: 'tcp-11113', name: 'DICOM-Worklist', protocol: 'TCP', port: 11113, category: 'Medical Imaging', description: 'DICOM Modality Worklist', riskLevel: 'high', encryption: 'optional', tags: ['dicom', 'workflow'], compliance: ['HIPAA'] },
  { id: 'tcp-11114', name: 'DICOM-MPPS', protocol: 'TCP', port: 11114, category: 'Medical Imaging', description: 'DICOM Modality Performed Procedure Step', riskLevel: 'high', encryption: 'optional', tags: ['dicom', 'workflow'], compliance: ['HIPAA'] },
  { id: 'tcp-11115', name: 'DICOM-Storage-Commit', protocol: 'TCP', port: 11115, category: 'Medical Imaging', description: 'DICOM Storage Commitment', riskLevel: 'high', encryption: 'optional', tags: ['dicom', 'storage'], compliance: ['HIPAA'] },

  // ══════════════════════════════════════════════════════════════════════════
  // CLOUD SERVICES
  // ══════════════════════════════════════════════════════════════════════════
  { id: 'tcp-443-aws', name: 'AWS-API', protocol: 'TCP', port: 443, category: 'Cloud Services', common: true, description: 'Amazon Web Services API', riskLevel: 'low', encryption: 'encrypted', vendor: 'Amazon', tags: ['cloud', 'aws', 'api'] },
  { id: 'tcp-443-azure', name: 'Azure-API', protocol: 'TCP', port: 443, category: 'Cloud Services', common: true, description: 'Microsoft Azure API', riskLevel: 'low', encryption: 'encrypted', vendor: 'Microsoft', tags: ['cloud', 'azure', 'api'] },
  { id: 'tcp-443-gcp', name: 'GCP-API', protocol: 'TCP', port: 443, category: 'Cloud Services', common: true, description: 'Google Cloud Platform API', riskLevel: 'low', encryption: 'encrypted', vendor: 'Google', tags: ['cloud', 'gcp', 'api'] },
  { id: 'tcp-443-salesforce', name: 'Salesforce', protocol: 'TCP', port: 443, category: 'Cloud Services', description: 'Salesforce CRM', riskLevel: 'low', encryption: 'encrypted', vendor: 'Salesforce', tags: ['cloud', 'crm', 'saas'] },
  { id: 'tcp-443-o365', name: 'Office365', protocol: 'TCP', port: 443, category: 'Cloud Services', common: true, description: 'Microsoft 365', riskLevel: 'low', encryption: 'encrypted', vendor: 'Microsoft', tags: ['cloud', 'productivity', 'saas'], compliance: ['HIPAA'] },
  { id: 'tcp-443-workday', name: 'Workday', protocol: 'TCP', port: 443, category: 'Cloud Services', description: 'Workday HCM', riskLevel: 'low', encryption: 'encrypted', vendor: 'Workday', tags: ['cloud', 'hr', 'saas'] },
  { id: 'tcp-443-servicenow', name: 'ServiceNow', protocol: 'TCP', port: 443, category: 'Cloud Services', description: 'ServiceNow ITSM', riskLevel: 'low', encryption: 'encrypted', vendor: 'ServiceNow', tags: ['cloud', 'itsm', 'saas'] },
  { id: 'tcp-443-dropbox', name: 'Dropbox', protocol: 'TCP', port: 443, category: 'Cloud Services', description: 'Dropbox File Sharing', riskLevel: 'low', encryption: 'encrypted', vendor: 'Dropbox', tags: ['cloud', 'storage', 'file-sharing'] },
  { id: 'tcp-443-box', name: 'Box', protocol: 'TCP', port: 443, category: 'Cloud Services', description: 'Box Enterprise File Sharing', riskLevel: 'low', encryption: 'encrypted', vendor: 'Box', tags: ['cloud', 'storage', 'enterprise'], compliance: ['HIPAA'] },
  { id: 'tcp-443-onedrive', name: 'OneDrive', protocol: 'TCP', port: 443, category: 'Cloud Services', description: 'Microsoft OneDrive', riskLevel: 'low', encryption: 'encrypted', vendor: 'Microsoft', tags: ['cloud', 'storage', 'file-sharing'], compliance: ['HIPAA'] },
  { id: 'tcp-443-gdrive', name: 'Google-Drive', protocol: 'TCP', port: 443, category: 'Cloud Services', description: 'Google Drive', riskLevel: 'low', encryption: 'encrypted', vendor: 'Google', tags: ['cloud', 'storage', 'file-sharing'] },

  // ══════════════════════════════════════════════════════════════════════════
  // COLLABORATION
  // ══════════════════════════════════════════════════════════════════════════
  { id: 'tcp-443-slack', name: 'Slack', protocol: 'TCP', port: 443, category: 'Collaboration', common: true, description: 'Slack Team Communication', riskLevel: 'low', encryption: 'encrypted', vendor: 'Salesforce', tags: ['messaging', 'team-chat'] },
  { id: 'tcp-443-teams', name: 'Teams', protocol: 'TCP', port: 443, category: 'Collaboration', common: true, description: 'Microsoft Teams', riskLevel: 'low', encryption: 'encrypted', vendor: 'Microsoft', tags: ['messaging', 'video', 'team-chat'], compliance: ['HIPAA'] },
  { id: 'tcp-443-zoom', name: 'Zoom', protocol: 'TCP', port: 443, category: 'Collaboration', common: true, description: 'Zoom Video Conferencing', riskLevel: 'low', encryption: 'encrypted', vendor: 'Zoom', tags: ['video', 'conferencing'], compliance: ['HIPAA'] },
  { id: 'udp-8801', name: 'Zoom-Media', protocol: 'UDP', port: 8801, category: 'Collaboration', description: 'Zoom Media (UDP)', riskLevel: 'low', encryption: 'encrypted', vendor: 'Zoom', tags: ['video', 'media'] },
  { id: 'udp-8802', name: 'Zoom-Media-2', protocol: 'UDP', port: 8802, category: 'Collaboration', description: 'Zoom Media Alternate', riskLevel: 'low', encryption: 'encrypted', vendor: 'Zoom', tags: ['video', 'media'] },
  { id: 'tcp-443-webex', name: 'WebEx', protocol: 'TCP', port: 443, category: 'Collaboration', description: 'Cisco WebEx', riskLevel: 'low', encryption: 'encrypted', vendor: 'Cisco', tags: ['video', 'conferencing'], compliance: ['HIPAA'] },
  { id: 'tcp-443-gotomeeting', name: 'GoToMeeting', protocol: 'TCP', port: 443, category: 'Collaboration', description: 'GoToMeeting', riskLevel: 'low', encryption: 'encrypted', vendor: 'LogMeIn', tags: ['video', 'conferencing'] },

  // ══════════════════════════════════════════════════════════════════════════
  // VPN
  // ══════════════════════════════════════════════════════════════════════════
  { id: 'udp-500', name: 'IPSec-IKE', protocol: 'UDP', port: 500, category: 'VPN', common: true, description: 'IPSec Internet Key Exchange', riskLevel: 'low', encryption: 'encrypted', ianaName: 'isakmp', tags: ['vpn', 'ipsec', 'tunnel'], compliance: ['HIPAA', 'PCI-DSS'] },
  { id: 'udp-4500', name: 'IPSec-NAT-T', protocol: 'UDP', port: 4500, category: 'VPN', common: true, description: 'IPSec NAT Traversal', riskLevel: 'low', encryption: 'encrypted', ianaName: 'ipsec-nat-t', tags: ['vpn', 'ipsec', 'nat'], relatedPorts: ['udp-500'] },
  { id: 'tcp-1194', name: 'OpenVPN', protocol: 'TCP', port: 1194, category: 'VPN', common: true, description: 'OpenVPN TCP', riskLevel: 'low', encryption: 'encrypted', ianaName: 'openvpn', tags: ['vpn', 'open-source'], compliance: ['HIPAA'] },
  { id: 'udp-1194', name: 'OpenVPN-UDP', protocol: 'UDP', port: 1194, category: 'VPN', common: true, description: 'OpenVPN UDP (Preferred)', riskLevel: 'low', encryption: 'encrypted', tags: ['vpn', 'open-source'], compliance: ['HIPAA'] },
  { id: 'tcp-1723', name: 'PPTP', protocol: 'TCP', port: 1723, category: 'VPN', description: 'Point-to-Point Tunneling Protocol', riskLevel: 'critical', encryption: 'proprietary', deprecated: true, secureAlternative: 'tcp-1194', ianaName: 'pptp', tags: ['vpn', 'legacy', 'insecure'] },
  { id: 'udp-1701', name: 'L2TP', protocol: 'UDP', port: 1701, category: 'VPN', description: 'Layer 2 Tunneling Protocol', riskLevel: 'medium', encryption: 'optional', ianaName: 'l2tp', tags: ['vpn', 'tunneling'], relatedPorts: ['udp-500', 'udp-4500'] },
  { id: 'tcp-443-sstp', name: 'SSTP', protocol: 'TCP', port: 443, category: 'VPN', description: 'Secure Socket Tunneling Protocol', riskLevel: 'low', encryption: 'encrypted', vendor: 'Microsoft', tags: ['vpn', 'ssl'], compliance: ['HIPAA'] },
  { id: 'udp-51820', name: 'WireGuard', protocol: 'UDP', port: 51820, category: 'VPN', common: true, description: 'WireGuard VPN', riskLevel: 'low', encryption: 'encrypted', tags: ['vpn', 'modern', 'fast'], compliance: ['HIPAA'] },
  { id: 'tcp-443-gp', name: 'GlobalProtect', protocol: 'TCP', port: 443, category: 'VPN', description: 'Palo Alto GlobalProtect', riskLevel: 'low', encryption: 'encrypted', vendor: 'Palo Alto', tags: ['vpn', 'enterprise'], compliance: ['HIPAA'] },
  { id: 'udp-4501', name: 'GlobalProtect-UDP', protocol: 'UDP', port: 4501, category: 'VPN', description: 'GlobalProtect IPSec', riskLevel: 'low', encryption: 'encrypted', vendor: 'Palo Alto', tags: ['vpn', 'enterprise'] },
  { id: 'tcp-443-anyconnect', name: 'AnyConnect', protocol: 'TCP', port: 443, category: 'VPN', description: 'Cisco AnyConnect SSL VPN', riskLevel: 'low', encryption: 'encrypted', vendor: 'Cisco', tags: ['vpn', 'enterprise', 'ssl'], compliance: ['HIPAA'] },
  { id: 'udp-443-anyconnect', name: 'AnyConnect-DTLS', protocol: 'UDP', port: 443, category: 'VPN', description: 'Cisco AnyConnect DTLS', riskLevel: 'low', encryption: 'encrypted', vendor: 'Cisco', tags: ['vpn', 'enterprise'] },
  { id: 'tcp-443-fortinet', name: 'Fortinet-SSLVPN', protocol: 'TCP', port: 443, category: 'VPN', description: 'Fortinet SSL VPN', riskLevel: 'low', encryption: 'encrypted', vendor: 'Fortinet', tags: ['vpn', 'enterprise'], compliance: ['HIPAA'] },
  { id: 'tcp-10443', name: 'Fortinet-SSLVPN-Alt', protocol: 'TCP', port: 10443, category: 'VPN', description: 'Fortinet SSL VPN Alternative', riskLevel: 'low', encryption: 'encrypted', vendor: 'Fortinet', tags: ['vpn', 'enterprise'] },

  // ══════════════════════════════════════════════════════════════════════════
  // CONTAINER & ORCHESTRATION
  // ══════════════════════════════════════════════════════════════════════════
  { id: 'tcp-6443', name: 'Kubernetes-API', protocol: 'TCP', port: 6443, category: 'Container', common: true, description: 'Kubernetes API Server', riskLevel: 'critical', encryption: 'encrypted', tags: ['kubernetes', 'orchestration', 'api'] },
  { id: 'tcp-10250', name: 'Kubelet', protocol: 'TCP', port: 10250, category: 'Container', description: 'Kubernetes Kubelet API', riskLevel: 'high', encryption: 'encrypted', tags: ['kubernetes', 'node'] },
  { id: 'tcp-10251', name: 'Kube-Scheduler', protocol: 'TCP', port: 10251, category: 'Container', description: 'Kubernetes Scheduler', riskLevel: 'high', encryption: 'optional', tags: ['kubernetes', 'control-plane'] },
  { id: 'tcp-10252', name: 'Kube-Controller', protocol: 'TCP', port: 10252, category: 'Container', description: 'Kubernetes Controller Manager', riskLevel: 'high', encryption: 'optional', tags: ['kubernetes', 'control-plane'] },
  { id: 'tcp-2379', name: 'etcd-Client', protocol: 'TCP', port: 2379, category: 'Container', common: true, description: 'etcd Client Port', riskLevel: 'critical', encryption: 'optional', tags: ['kubernetes', 'etcd', 'distributed'] },
  { id: 'tcp-2380', name: 'etcd-Peer', protocol: 'TCP', port: 2380, category: 'Container', description: 'etcd Peer Communication', riskLevel: 'critical', encryption: 'optional', tags: ['kubernetes', 'etcd', 'cluster'], relatedPorts: ['tcp-2379'] },
  { id: 'tcp-2375', name: 'Docker-Daemon', protocol: 'TCP', port: 2375, category: 'Container', description: 'Docker Daemon (Unencrypted)', riskLevel: 'critical', encryption: 'unencrypted', secureAlternative: 'tcp-2376', tags: ['docker', 'container'] },
  { id: 'tcp-2376', name: 'Docker-Daemon-TLS', protocol: 'TCP', port: 2376, category: 'Container', common: true, description: 'Docker Daemon TLS', riskLevel: 'high', encryption: 'encrypted', tags: ['docker', 'container', 'secure'] },
  { id: 'tcp-5000-registry', name: 'Docker-Registry', protocol: 'TCP', port: 5000, category: 'Container', common: true, description: 'Docker Registry', riskLevel: 'high', encryption: 'optional', tags: ['docker', 'registry', 'images'] },
  { id: 'tcp-8500', name: 'Consul-HTTP', protocol: 'TCP', port: 8500, category: 'Container', description: 'HashiCorp Consul HTTP API', riskLevel: 'high', encryption: 'optional', vendor: 'HashiCorp', tags: ['service-mesh', 'discovery'] },
  { id: 'tcp-8501', name: 'Consul-HTTPS', protocol: 'TCP', port: 8501, category: 'Container', description: 'HashiCorp Consul HTTPS API', riskLevel: 'medium', encryption: 'encrypted', vendor: 'HashiCorp', tags: ['service-mesh', 'discovery', 'secure'] },
  { id: 'tcp-8300', name: 'Consul-RPC', protocol: 'TCP', port: 8300, category: 'Container', description: 'Consul Server RPC', riskLevel: 'high', encryption: 'optional', vendor: 'HashiCorp', tags: ['service-mesh', 'rpc'] },
  { id: 'tcp-8200-vault', name: 'Vault', protocol: 'TCP', port: 8200, category: 'Container', common: true, description: 'HashiCorp Vault', riskLevel: 'critical', encryption: 'encrypted', vendor: 'HashiCorp', tags: ['secrets', 'vault', 'security'], compliance: ['HIPAA', 'PCI-DSS'] },
  { id: 'tcp-4646', name: 'Nomad-HTTP', protocol: 'TCP', port: 4646, category: 'Container', description: 'HashiCorp Nomad HTTP API', riskLevel: 'high', encryption: 'optional', vendor: 'HashiCorp', tags: ['orchestration', 'scheduler'] },
  { id: 'tcp-30000-32767', name: 'Kubernetes-NodePort', protocol: 'TCP', port: { start: 30000, end: 32767 }, category: 'Container', description: 'Kubernetes NodePort Range', riskLevel: 'medium', encryption: 'optional', tags: ['kubernetes', 'services'] },

  // ══════════════════════════════════════════════════════════════════════════
  // SECURITY SERVICES
  // ══════════════════════════════════════════════════════════════════════════
  { id: 'tcp-443-ise', name: 'Cisco-ISE', protocol: 'TCP', port: 443, category: 'Security', common: true, description: 'Cisco ISE Admin Portal', riskLevel: 'medium', encryption: 'encrypted', vendor: 'Cisco', tags: ['nac', 'identity', 'cisco-ise'], compliance: ['HIPAA'], healthcareCritical: true },
  { id: 'tcp-8443-ise', name: 'Cisco-ISE-Admin', protocol: 'TCP', port: 8443, category: 'Security', description: 'Cisco ISE Admin (Alternative)', riskLevel: 'medium', encryption: 'encrypted', vendor: 'Cisco', tags: ['nac', 'identity'] },
  { id: 'tcp-8905', name: 'Cisco-ISE-pxGrid', protocol: 'TCP', port: 8905, category: 'Security', description: 'Cisco ISE pxGrid', riskLevel: 'medium', encryption: 'encrypted', vendor: 'Cisco', tags: ['nac', 'integration'] },
  { id: 'tcp-443-paloalto', name: 'Palo-Alto-Mgmt', protocol: 'TCP', port: 443, category: 'Security', common: true, description: 'Palo Alto Firewall Management', riskLevel: 'medium', encryption: 'encrypted', vendor: 'Palo Alto', tags: ['firewall', 'management'], compliance: ['HIPAA'] },
  { id: 'tcp-3978', name: 'Panorama-Device', protocol: 'TCP', port: 3978, category: 'Security', description: 'Palo Alto Panorama Device Communication', riskLevel: 'medium', encryption: 'encrypted', vendor: 'Palo Alto', tags: ['firewall', 'panorama'], compliance: ['HIPAA'] },
  { id: 'tcp-28443', name: 'Panorama-API', protocol: 'TCP', port: 28443, category: 'Security', description: 'Palo Alto Panorama XML API', riskLevel: 'medium', encryption: 'encrypted', vendor: 'Palo Alto', tags: ['firewall', 'api'] },
  { id: 'tcp-443-crowdstrike', name: 'CrowdStrike', protocol: 'TCP', port: 443, category: 'Security', description: 'CrowdStrike Falcon', riskLevel: 'low', encryption: 'encrypted', vendor: 'CrowdStrike', tags: ['edr', 'endpoint'], compliance: ['HIPAA'] },
  { id: 'tcp-443-s1', name: 'SentinelOne', protocol: 'TCP', port: 443, category: 'Security', description: 'SentinelOne EDR', riskLevel: 'low', encryption: 'encrypted', vendor: 'SentinelOne', tags: ['edr', 'endpoint'], compliance: ['HIPAA'] },
  { id: 'tcp-443-cb', name: 'Carbon-Black', protocol: 'TCP', port: 443, category: 'Security', description: 'VMware Carbon Black', riskLevel: 'low', encryption: 'encrypted', vendor: 'VMware', tags: ['edr', 'endpoint'], compliance: ['HIPAA'] },
  { id: 'tcp-443-qualys', name: 'Qualys', protocol: 'TCP', port: 443, category: 'Security', description: 'Qualys Vulnerability Scanner', riskLevel: 'low', encryption: 'encrypted', vendor: 'Qualys', tags: ['vulnerability', 'scanning'], compliance: ['HIPAA', 'PCI-DSS'] },
  { id: 'tcp-443-tenable', name: 'Tenable', protocol: 'TCP', port: 443, category: 'Security', description: 'Tenable.io / Nessus', riskLevel: 'low', encryption: 'encrypted', vendor: 'Tenable', tags: ['vulnerability', 'scanning'], compliance: ['HIPAA', 'PCI-DSS'] },
  { id: 'tcp-8834', name: 'Nessus', protocol: 'TCP', port: 8834, category: 'Security', description: 'Nessus Web Interface', riskLevel: 'medium', encryption: 'encrypted', vendor: 'Tenable', tags: ['vulnerability', 'scanning'] },

  // ══════════════════════════════════════════════════════════════════════════
  // NETWORK INFRASTRUCTURE (Vendor-Specific)
  // ══════════════════════════════════════════════════════════════════════════
  { id: 'tcp-443-dnac', name: 'Catalyst-Center', protocol: 'TCP', port: 443, category: 'Vendor Specific', common: true, description: 'Cisco Catalyst Center (DNA Center)', riskLevel: 'medium', encryption: 'encrypted', vendor: 'Cisco', tags: ['sdn', 'network-management', 'cisco'], compliance: ['HIPAA'], healthcareCritical: true },
  { id: 'tcp-443-meraki', name: 'Meraki-Dashboard', protocol: 'TCP', port: 443, category: 'Vendor Specific', description: 'Cisco Meraki Cloud Dashboard', riskLevel: 'low', encryption: 'encrypted', vendor: 'Cisco', tags: ['cloud-managed', 'wireless', 'meraki'] },
  { id: 'tcp-443-mist', name: 'Juniper-Mist', protocol: 'TCP', port: 443, category: 'Vendor Specific', common: true, description: 'Juniper Mist Cloud', riskLevel: 'low', encryption: 'encrypted', vendor: 'Juniper', tags: ['ai-driven', 'wireless', 'mist'], compliance: ['HIPAA'], healthcareCritical: true },
  { id: 'tcp-2222', name: 'Juniper-Mist-Edge', protocol: 'TCP', port: 2222, category: 'Vendor Specific', description: 'Juniper Mist Edge SSH', riskLevel: 'medium', encryption: 'encrypted', vendor: 'Juniper', tags: ['wireless', 'mist', 'edge'] },
  { id: 'tcp-443-aruba', name: 'Aruba-Central', protocol: 'TCP', port: 443, category: 'Vendor Specific', description: 'HPE Aruba Central', riskLevel: 'low', encryption: 'encrypted', vendor: 'HPE Aruba', tags: ['cloud-managed', 'wireless', 'aruba'] },
  { id: 'tcp-4343', name: 'Aruba-HTTPS', protocol: 'TCP', port: 4343, category: 'Vendor Specific', description: 'Aruba Controller HTTPS', riskLevel: 'medium', encryption: 'encrypted', vendor: 'HPE Aruba', tags: ['wireless', 'controller'] },
  { id: 'udp-8211', name: 'Aruba-PAPI', protocol: 'UDP', port: 8211, category: 'Vendor Specific', description: 'Aruba AP-Controller Communication', riskLevel: 'medium', encryption: 'proprietary', vendor: 'HPE Aruba', tags: ['wireless', 'ap-controller'] },
  { id: 'tcp-443-fortinet', name: 'Fortinet-FortiGate', protocol: 'TCP', port: 443, category: 'Vendor Specific', description: 'Fortinet FortiGate Management', riskLevel: 'medium', encryption: 'encrypted', vendor: 'Fortinet', tags: ['firewall', 'management'] },
  { id: 'tcp-541', name: 'FortiGate-HA', protocol: 'TCP', port: 541, category: 'Vendor Specific', description: 'FortiGate HA Heartbeat', riskLevel: 'high', encryption: 'encrypted', vendor: 'Fortinet', tags: ['firewall', 'ha', 'cluster'] },
  { id: 'tcp-8013', name: 'FortiManager', protocol: 'TCP', port: 8013, category: 'Vendor Specific', description: 'FortiManager Device Communication', riskLevel: 'medium', encryption: 'encrypted', vendor: 'Fortinet', tags: ['firewall', 'management'] },

  // ══════════════════════════════════════════════════════════════════════════
  // VOICE/VIDEO (VoIP, UC)
  // ══════════════════════════════════════════════════════════════════════════
  { id: 'tcp-5060', name: 'SIP', protocol: 'TCP', port: 5060, category: 'Voice/Video', common: true, description: 'Session Initiation Protocol', riskLevel: 'high', encryption: 'unencrypted', ianaName: 'sip', tags: ['voip', 'signaling'], secureAlternative: 'tcp-5061' },
  { id: 'udp-5060', name: 'SIP-UDP', protocol: 'UDP', port: 5060, category: 'Voice/Video', common: true, description: 'SIP over UDP', riskLevel: 'high', encryption: 'unencrypted', tags: ['voip', 'signaling'] },
  { id: 'tcp-5061', name: 'SIPS', protocol: 'TCP', port: 5061, category: 'Voice/Video', common: true, description: 'SIP over TLS', riskLevel: 'low', encryption: 'encrypted', ianaName: 'sips', tags: ['voip', 'signaling', 'secure'], compliance: ['HIPAA'] },
  { id: 'udp-16384-32767', name: 'RTP', protocol: 'UDP', port: { start: 16384, end: 32767 }, category: 'Voice/Video', common: true, description: 'Real-time Transport Protocol Media', riskLevel: 'medium', encryption: 'optional', tags: ['voip', 'media', 'streaming'] },
  { id: 'udp-5004', name: 'RTP-Alt', protocol: 'UDP', port: 5004, category: 'Voice/Video', description: 'RTP Alternative Port', riskLevel: 'medium', encryption: 'optional', tags: ['media', 'streaming'] },
  { id: 'udp-5005', name: 'RTCP', protocol: 'UDP', port: 5005, category: 'Voice/Video', description: 'RTP Control Protocol', riskLevel: 'low', encryption: 'optional', ianaName: 'rtcp', tags: ['media', 'control'] },
  { id: 'tcp-1720', name: 'H.323', protocol: 'TCP', port: 1720, category: 'Voice/Video', description: 'H.323 Call Signaling', riskLevel: 'medium', encryption: 'optional', ianaName: 'h323q931', tags: ['voip', 'video-conferencing', 'legacy'] },
  { id: 'tcp-2000', name: 'SCCP', protocol: 'TCP', port: 2000, category: 'Voice/Video', description: 'Cisco Skinny Call Control Protocol', riskLevel: 'medium', encryption: 'optional', vendor: 'Cisco', ianaName: 'sccp', tags: ['voip', 'cisco', 'phones'] },
  { id: 'tcp-5222', name: 'XMPP-Client', protocol: 'TCP', port: 5222, category: 'Voice/Video', description: 'XMPP Client Connection', riskLevel: 'medium', encryption: 'optional', ianaName: 'xmpp-client', tags: ['messaging', 'xmpp'] },
  { id: 'tcp-5269', name: 'XMPP-Server', protocol: 'TCP', port: 5269, category: 'Voice/Video', description: 'XMPP Server-to-Server', riskLevel: 'medium', encryption: 'optional', ianaName: 'xmpp-server', tags: ['messaging', 'federation'] },

  // ══════════════════════════════════════════════════════════════════════════
  // PRINTING
  // ══════════════════════════════════════════════════════════════════════════
  { id: 'tcp-9100-print', name: 'JetDirect', protocol: 'TCP', port: 9100, category: 'Printing', common: true, description: 'HP JetDirect / Raw Printing', riskLevel: 'medium', encryption: 'unencrypted', vendor: 'HP', ianaName: 'jetdirect', tags: ['printing', 'hp'] },
  { id: 'tcp-631', name: 'IPP', protocol: 'TCP', port: 631, category: 'Printing', common: true, description: 'Internet Printing Protocol', riskLevel: 'medium', encryption: 'optional', ianaName: 'ipp', tags: ['printing', 'cups'] },
  { id: 'tcp-515', name: 'LPD', protocol: 'TCP', port: 515, category: 'Printing', description: 'Line Printer Daemon', riskLevel: 'medium', encryption: 'unencrypted', ianaName: 'printer', tags: ['printing', 'legacy'] },

  // ══════════════════════════════════════════════════════════════════════════
  // MESSAGING / QUEUING
  // ══════════════════════════════════════════════════════════════════════════
  { id: 'tcp-5672', name: 'AMQP', protocol: 'TCP', port: 5672, category: 'Messaging', common: true, description: 'Advanced Message Queuing Protocol', riskLevel: 'high', encryption: 'unencrypted', ianaName: 'amqp', tags: ['messaging', 'queue', 'rabbitmq'] },
  { id: 'tcp-5671', name: 'AMQPS', protocol: 'TCP', port: 5671, category: 'Messaging', description: 'AMQP over TLS', riskLevel: 'medium', encryption: 'encrypted', ianaName: 'amqps', tags: ['messaging', 'queue', 'secure'] },
  { id: 'tcp-15672', name: 'RabbitMQ-Management', protocol: 'TCP', port: 15672, category: 'Messaging', description: 'RabbitMQ Management Console', riskLevel: 'high', encryption: 'optional', tags: ['messaging', 'rabbitmq', 'admin'] },
  { id: 'tcp-9092', name: 'Kafka', protocol: 'TCP', port: 9092, category: 'Messaging', common: true, description: 'Apache Kafka Broker', riskLevel: 'high', encryption: 'optional', tags: ['messaging', 'streaming', 'kafka'] },
  { id: 'tcp-9093', name: 'Kafka-TLS', protocol: 'TCP', port: 9093, category: 'Messaging', description: 'Apache Kafka over TLS', riskLevel: 'medium', encryption: 'encrypted', tags: ['messaging', 'kafka', 'secure'] },
  { id: 'tcp-1883', name: 'MQTT', protocol: 'TCP', port: 1883, category: 'Messaging', common: true, description: 'MQTT Message Broker', riskLevel: 'high', encryption: 'unencrypted', ianaName: 'mqtt', tags: ['iot', 'messaging', 'mqtt'] },
  { id: 'tcp-8883', name: 'MQTTS', protocol: 'TCP', port: 8883, category: 'Messaging', description: 'MQTT over TLS', riskLevel: 'low', encryption: 'encrypted', ianaName: 'secure-mqtt', tags: ['iot', 'messaging', 'secure'] },
  { id: 'tcp-61613', name: 'STOMP', protocol: 'TCP', port: 61613, category: 'Messaging', description: 'Simple Text Oriented Messaging Protocol', riskLevel: 'high', encryption: 'unencrypted', tags: ['messaging', 'text-based'] },
  { id: 'tcp-4222', name: 'NATS', protocol: 'TCP', port: 4222, category: 'Messaging', description: 'NATS Messaging System', riskLevel: 'high', encryption: 'optional', tags: ['messaging', 'cloud-native'] },

  // ══════════════════════════════════════════════════════════════════════════
  // STORAGE (iSCSI, SAN, etc.)
  // ══════════════════════════════════════════════════════════════════════════
  { id: 'tcp-3260', name: 'iSCSI', protocol: 'TCP', port: 3260, category: 'Storage', common: true, description: 'iSCSI Target', riskLevel: 'high', encryption: 'optional', ianaName: 'iscsi-target', tags: ['storage', 'san', 'block'] },
  { id: 'tcp-860', name: 'iSNS', protocol: 'TCP', port: 860, category: 'Storage', description: 'iSNS Server', riskLevel: 'medium', encryption: 'unencrypted', ianaName: 'iscsi', tags: ['storage', 'discovery'] },
  { id: 'tcp-3225', name: 'FCIP', protocol: 'TCP', port: 3225, category: 'Storage', description: 'Fibre Channel over IP', riskLevel: 'high', encryption: 'optional', ianaName: 'fcip-port', tags: ['storage', 'san'] },

  // ══════════════════════════════════════════════════════════════════════════
  // VIRTUALIZATION
  // ══════════════════════════════════════════════════════════════════════════
  { id: 'tcp-443-vcenter', name: 'vCenter', protocol: 'TCP', port: 443, category: 'Virtualization', common: true, description: 'VMware vCenter Server', riskLevel: 'critical', encryption: 'encrypted', vendor: 'VMware', tags: ['virtualization', 'vmware', 'management'] },
  { id: 'tcp-902', name: 'ESXi-Auth', protocol: 'TCP', port: 902, category: 'Virtualization', description: 'VMware ESXi Authentication', riskLevel: 'high', encryption: 'encrypted', vendor: 'VMware', tags: ['virtualization', 'vmware'] },
  { id: 'tcp-903', name: 'vSphere-Console', protocol: 'TCP', port: 903, category: 'Virtualization', description: 'VMware vSphere Console', riskLevel: 'high', encryption: 'encrypted', vendor: 'VMware', tags: ['virtualization', 'vmware', 'console'] },
  { id: 'tcp-8000-vmotion', name: 'vMotion', protocol: 'TCP', port: 8000, category: 'Virtualization', description: 'VMware vMotion', riskLevel: 'high', encryption: 'optional', vendor: 'VMware', tags: ['virtualization', 'vmware', 'migration'] },
  { id: 'tcp-16509', name: 'libvirt', protocol: 'TCP', port: 16509, category: 'Virtualization', description: 'libvirt Remote Management', riskLevel: 'critical', encryption: 'optional', tags: ['virtualization', 'kvm', 'linux'] },
  { id: 'tcp-16514', name: 'libvirt-TLS', protocol: 'TCP', port: 16514, category: 'Virtualization', description: 'libvirt over TLS', riskLevel: 'high', encryption: 'encrypted', tags: ['virtualization', 'kvm', 'secure'] },
  { id: 'tcp-8006', name: 'Proxmox-Web', protocol: 'TCP', port: 8006, category: 'Virtualization', description: 'Proxmox VE Web Interface', riskLevel: 'high', encryption: 'encrypted', vendor: 'Proxmox', tags: ['virtualization', 'management'] },

  // ══════════════════════════════════════════════════════════════════════════
  // DEVELOPMENT
  // ══════════════════════════════════════════════════════════════════════════
  { id: 'tcp-9418-git', name: 'Git-Protocol', protocol: 'TCP', port: 9418, category: 'Development', description: 'Git Protocol', riskLevel: 'medium', encryption: 'unencrypted', ianaName: 'git', tags: ['version-control', 'git'] },
  { id: 'tcp-443-github', name: 'GitHub', protocol: 'TCP', port: 443, category: 'Development', description: 'GitHub HTTPS', riskLevel: 'low', encryption: 'encrypted', vendor: 'Microsoft', tags: ['version-control', 'git', 'saas'] },
  { id: 'tcp-443-gitlab', name: 'GitLab', protocol: 'TCP', port: 443, category: 'Development', description: 'GitLab HTTPS', riskLevel: 'low', encryption: 'encrypted', tags: ['version-control', 'git', 'devops'] },
  { id: 'tcp-8080-jenkins', name: 'Jenkins', protocol: 'TCP', port: 8080, category: 'Development', description: 'Jenkins CI/CD Server', riskLevel: 'high', encryption: 'unencrypted', tags: ['ci-cd', 'automation'] },
  { id: 'tcp-50000-jenkins', name: 'Jenkins-Agent', protocol: 'TCP', port: 50000, category: 'Development', description: 'Jenkins Agent Communication', riskLevel: 'high', encryption: 'optional', tags: ['ci-cd', 'agent'] },
  { id: 'tcp-9000-sonar', name: 'SonarQube', protocol: 'TCP', port: 9000, category: 'Development', description: 'SonarQube Code Quality', riskLevel: 'medium', encryption: 'optional', tags: ['code-quality', 'static-analysis'] },
  { id: 'tcp-443-jira', name: 'Jira', protocol: 'TCP', port: 443, category: 'Development', description: 'Atlassian Jira', riskLevel: 'low', encryption: 'encrypted', vendor: 'Atlassian', tags: ['project-management', 'issue-tracking'] },
  { id: 'tcp-8081-nexus', name: 'Nexus', protocol: 'TCP', port: 8081, category: 'Development', description: 'Sonatype Nexus Repository', riskLevel: 'medium', encryption: 'optional', tags: ['artifact-repository', 'maven'] },

  // ══════════════════════════════════════════════════════════════════════════
  // IOT / INDUSTRIAL
  // ══════════════════════════════════════════════════════════════════════════
  { id: 'udp-5683', name: 'CoAP', protocol: 'UDP', port: 5683, category: 'IoT', description: 'Constrained Application Protocol', riskLevel: 'medium', encryption: 'unencrypted', ianaName: 'coap', tags: ['iot', 'constrained'] },
  { id: 'udp-5684', name: 'CoAPs', protocol: 'UDP', port: 5684, category: 'IoT', description: 'CoAP over DTLS', riskLevel: 'low', encryption: 'encrypted', ianaName: 'coaps', tags: ['iot', 'constrained', 'secure'] },
  { id: 'tcp-502-modbus', name: 'Modbus', protocol: 'TCP', port: 502, category: 'Industrial', common: true, description: 'Modbus TCP', riskLevel: 'critical', encryption: 'unencrypted', ianaName: 'mbap', tags: ['scada', 'industrial', 'ics'] },
  { id: 'tcp-102', name: 'S7comm', protocol: 'TCP', port: 102, category: 'Industrial', description: 'Siemens S7 Communication', riskLevel: 'critical', encryption: 'unencrypted', vendor: 'Siemens', tags: ['scada', 'plc', 'siemens'] },
  { id: 'udp-44818', name: 'EtherNet-IP', protocol: 'UDP', port: 44818, category: 'Industrial', description: 'EtherNet/IP (CIP)', riskLevel: 'critical', encryption: 'unencrypted', tags: ['scada', 'industrial', 'ethernet-ip'] },
  { id: 'tcp-44818', name: 'EtherNet-IP-TCP', protocol: 'TCP', port: 44818, category: 'Industrial', description: 'EtherNet/IP over TCP', riskLevel: 'critical', encryption: 'unencrypted', tags: ['scada', 'industrial'] },
  { id: 'udp-47808-bacnet', name: 'BACnet-IP', protocol: 'UDP', port: 47808, category: 'Industrial', description: 'BACnet/IP Building Automation', riskLevel: 'high', encryption: 'unencrypted', ianaName: 'bacnet', tags: ['building-automation', 'hvac'] },
  { id: 'tcp-20000-dnp3', name: 'DNP3', protocol: 'TCP', port: 20000, category: 'Industrial', description: 'Distributed Network Protocol 3', riskLevel: 'critical', encryption: 'optional', tags: ['scada', 'utilities', 'dnp3'] },
  { id: 'tcp-4840', name: 'OPC-UA', protocol: 'TCP', port: 4840, category: 'Industrial', description: 'OPC Unified Architecture', riskLevel: 'high', encryption: 'optional', ianaName: 'opcua-tcp', tags: ['industrial', 'opc', 'automation'] },
  { id: 'tcp-4843', name: 'OPC-UA-TLS', protocol: 'TCP', port: 4843, category: 'Industrial', description: 'OPC UA over TLS', riskLevel: 'medium', encryption: 'encrypted', tags: ['industrial', 'opc', 'secure'] },

  // ══════════════════════════════════════════════════════════════════════════
  // LEGACY SERVICES (for detection/audit)
  // ══════════════════════════════════════════════════════════════════════════
  { id: 'tcp-23-legacy', name: 'Telnet-Legacy', protocol: 'TCP', port: 23, category: 'Legacy', description: 'Telnet (Insecure - Audit Target)', riskLevel: 'critical', encryption: 'unencrypted', deprecated: true, secureAlternative: 'tcp-22', tags: ['legacy', 'audit', 'insecure'], compliance: ['PCI-DSS', 'HIPAA'] },
  { id: 'tcp-21-legacy', name: 'FTP-Legacy', protocol: 'TCP', port: 21, category: 'Legacy', description: 'FTP (Insecure - Audit Target)', riskLevel: 'critical', encryption: 'unencrypted', deprecated: true, secureAlternative: 'tcp-22', tags: ['legacy', 'audit', 'insecure'], compliance: ['PCI-DSS', 'HIPAA'] },
  { id: 'tcp-79', name: 'Finger', protocol: 'TCP', port: 79, category: 'Legacy', description: 'Finger Protocol', riskLevel: 'critical', encryption: 'unencrypted', deprecated: true, ianaName: 'finger', tags: ['legacy', 'information-disclosure'] },
  { id: 'tcp-70', name: 'Gopher', protocol: 'TCP', port: 70, category: 'Legacy', description: 'Gopher Protocol', riskLevel: 'high', encryption: 'unencrypted', deprecated: true, ianaName: 'gopher', tags: ['legacy', 'historical'] },
  { id: 'tcp-540', name: 'UUCP', protocol: 'TCP', port: 540, category: 'Legacy', description: 'Unix-to-Unix Copy', riskLevel: 'critical', encryption: 'unencrypted', deprecated: true, ianaName: 'uucp', tags: ['legacy', 'unix'] },
];

// ============================================================================
// Service Groups (Common Policy Templates)
// ============================================================================

export const SERVICE_GROUPS: ServiceGroup[] = [
  {
    id: 'web-standard',
    name: 'Web Services (Standard)',
    description: 'Standard HTTP/HTTPS web traffic',
    services: ['tcp-80', 'tcp-443'],
    category: 'Web Services',
  },
  {
    id: 'web-extended',
    name: 'Web Services (Extended)',
    description: 'Web traffic including common alternative ports',
    services: ['tcp-80', 'tcp-443', 'tcp-8080', 'tcp-8443'],
    category: 'Web Services',
  },
  {
    id: 'email-standard',
    name: 'Email (Standard)',
    description: 'Standard email protocols (secure)',
    services: ['tcp-587', 'tcp-465', 'tcp-993', 'tcp-995'],
    category: 'Email',
  },
  {
    id: 'email-legacy',
    name: 'Email (Including Legacy)',
    description: 'All email protocols including unencrypted',
    services: ['tcp-25', 'tcp-587', 'tcp-465', 'tcp-110', 'tcp-995', 'tcp-143', 'tcp-993'],
    category: 'Email',
  },
  {
    id: 'dns-standard',
    name: 'DNS Services',
    description: 'DNS resolution services',
    services: ['udp-53', 'tcp-53'],
    category: 'Network Services',
  },
  {
    id: 'dns-secure',
    name: 'DNS Services (Secure)',
    description: 'DNS with encrypted options',
    services: ['udp-53', 'tcp-53', 'tcp-853'],
    category: 'Network Services',
  },
  {
    id: 'remote-access-secure',
    name: 'Remote Access (Secure)',
    description: 'Secure remote access protocols',
    services: ['tcp-22', 'tcp-3389'],
    category: 'Remote Access',
  },
  {
    id: 'active-directory',
    name: 'Active Directory',
    description: 'Microsoft Active Directory services',
    services: ['tcp-389', 'tcp-636', 'tcp-3268', 'tcp-3269', 'tcp-88', 'udp-88', 'tcp-464', 'udp-464', 'tcp-135', 'udp-137', 'udp-138', 'tcp-139', 'tcp-445'],
    category: 'Authentication',
  },
  {
    id: 'ldap-services',
    name: 'LDAP/Directory Services',
    description: 'LDAP directory access',
    services: ['tcp-389', 'tcp-636', 'tcp-3268', 'tcp-3269'],
    category: 'Authentication',
  },
  {
    id: 'radius-services',
    name: 'RADIUS Services',
    description: 'RADIUS authentication and accounting',
    services: ['udp-1812', 'udp-1813', 'tcp-2083'],
    category: 'Authentication',
  },
  {
    id: 'network-management',
    name: 'Network Management',
    description: 'SNMP and network monitoring',
    services: ['udp-161', 'udp-162', 'udp-514', 'tcp-514', 'tcp-6514'],
    category: 'Troubleshooting',
  },
  {
    id: 'healthcare-hl7',
    name: 'Healthcare HL7',
    description: 'HL7 integration services',
    services: ['tcp-2575', 'tcp-6661', 'tcp-6662'],
    category: 'Healthcare',
  },
  {
    id: 'healthcare-imaging',
    name: 'Healthcare Imaging',
    description: 'DICOM and medical imaging',
    services: ['tcp-104', 'tcp-2761', 'tcp-11112'],
    category: 'Healthcare',
  },
  {
    id: 'healthcare-interop',
    name: 'Healthcare Interoperability',
    description: 'Full healthcare integration suite',
    services: ['tcp-104', 'tcp-2575', 'tcp-443', 'tcp-8443'],
    category: 'Healthcare',
  },
  {
    id: 'database-common',
    name: 'Common Databases',
    description: 'Commonly used database ports',
    services: ['tcp-1433', 'tcp-3306', 'tcp-5432', 'tcp-1521', 'tcp-27017'],
    category: 'Database',
  },
  {
    id: 'database-nosql',
    name: 'NoSQL Databases',
    description: 'NoSQL and document databases',
    services: ['tcp-27017', 'tcp-6379', 'tcp-9042', 'tcp-9200', 'tcp-7474'],
    category: 'Database',
  },
  {
    id: 'vpn-ipsec',
    name: 'VPN (IPSec)',
    description: 'IPSec VPN services',
    services: ['udp-500', 'udp-4500', 'udp-1701'],
    category: 'VPN',
  },
  {
    id: 'vpn-ssl',
    name: 'VPN (SSL)',
    description: 'SSL/TLS VPN services',
    services: ['tcp-443', 'tcp-1194', 'udp-1194'],
    category: 'VPN',
  },
  {
    id: 'vpn-modern',
    name: 'VPN (Modern)',
    description: 'Modern VPN protocols',
    services: ['udp-51820', 'tcp-1194', 'udp-1194'],
    category: 'VPN',
  },
  {
    id: 'voip-sip',
    name: 'VoIP (SIP)',
    description: 'SIP-based voice services',
    services: ['tcp-5060', 'udp-5060', 'tcp-5061'],
    category: 'Voice/Video',
  },
  {
    id: 'kubernetes',
    name: 'Kubernetes Cluster',
    description: 'Kubernetes control plane and services',
    services: ['tcp-6443', 'tcp-2379', 'tcp-2380', 'tcp-10250', 'tcp-10251', 'tcp-10252'],
    category: 'Container',
  },
  {
    id: 'docker',
    name: 'Docker Services',
    description: 'Docker daemon and registry',
    services: ['tcp-2375', 'tcp-2376', 'tcp-5000-registry'],
    category: 'Container',
  },
  {
    id: 'file-sharing-windows',
    name: 'Windows File Sharing',
    description: 'SMB/CIFS file sharing',
    services: ['tcp-445', 'tcp-139', 'udp-137', 'udp-138'],
    category: 'File Transfer',
  },
  {
    id: 'file-sharing-nfs',
    name: 'NFS File Sharing',
    description: 'NFS network file system',
    services: ['tcp-2049', 'udp-2049', 'tcp-111', 'udp-111'],
    category: 'File Transfer',
  },
  {
    id: 'monitoring-elk',
    name: 'ELK Stack',
    description: 'Elasticsearch, Logstash, Kibana',
    services: ['tcp-9200', 'tcp-9300', 'tcp-5601', 'tcp-9600', 'tcp-5044'],
    category: 'Monitoring',
  },
  {
    id: 'monitoring-prometheus',
    name: 'Prometheus Stack',
    description: 'Prometheus and related exporters',
    services: ['tcp-9090', 'tcp-9091', 'tcp-9093', 'tcp-9100', 'tcp-3000-grafana'],
    category: 'Monitoring',
  },
  {
    id: 'cisco-infrastructure',
    name: 'Cisco Infrastructure',
    description: 'Cisco network management services',
    services: ['tcp-443-dnac', 'tcp-443-ise', 'tcp-8443-ise', 'tcp-8905'],
    category: 'Vendor Specific',
  },
  {
    id: 'legacy-insecure',
    name: 'Legacy/Insecure (Audit)',
    description: 'Legacy protocols to audit and eliminate',
    services: ['tcp-23-legacy', 'tcp-21-legacy', 'tcp-79', 'tcp-512', 'tcp-513', 'tcp-514-rsh'],
    category: 'Legacy',
  },
  {
    id: 'industrial-scada',
    name: 'Industrial/SCADA',
    description: 'Industrial control system protocols',
    services: ['tcp-502-modbus', 'tcp-102', 'udp-44818', 'tcp-44818', 'tcp-4840'],
    category: 'Industrial',
  },
];

// ============================================================================
// Risk Level Definitions
// ============================================================================

export const RISK_LEVELS: Record<RiskLevel, { label: string; description: string; color: string; priority: number }> = {
  critical: {
    label: 'Critical',
    description: 'Immediate security risk - should be blocked or replaced',
    color: '#ef4444',
    priority: 1,
  },
  high: {
    label: 'High',
    description: 'Significant security concerns - requires mitigation',
    color: '#f97316',
    priority: 2,
  },
  medium: {
    label: 'Medium',
    description: 'Moderate risk - monitor and consider alternatives',
    color: '#eab308',
    priority: 3,
  },
  low: {
    label: 'Low',
    description: 'Low risk when properly configured',
    color: '#22c55e',
    priority: 4,
  },
  info: {
    label: 'Informational',
    description: 'No inherent security risk',
    color: '#3b82f6',
    priority: 5,
  },
};

// ============================================================================
// Category Metadata
// ============================================================================

export const CATEGORY_METADATA: Record<ServiceCategory, { icon: string; description: string; order: number }> = {
  'Web Services': { icon: 'globe', description: 'HTTP, HTTPS, and web application services', order: 1 },
  'Network Services': { icon: 'network', description: 'Core network infrastructure services', order: 2 },
  'Email': { icon: 'mail', description: 'Email transfer and retrieval protocols', order: 3 },
  'Remote Access': { icon: 'terminal', description: 'Remote administration and access protocols', order: 4 },
  'Database': { icon: 'database', description: 'Database management systems', order: 5 },
  'File Transfer': { icon: 'folder', description: 'File sharing and transfer protocols', order: 6 },
  'Authentication': { icon: 'shield', description: 'Identity and authentication services', order: 7 },
  'Directory Services': { icon: 'users', description: 'Directory and identity management', order: 8 },
  'Troubleshooting': { icon: 'wrench', description: 'Network diagnostics and management', order: 9 },
  'Healthcare': { icon: 'heart', description: 'Healthcare-specific protocols (HL7, FHIR, etc.)', order: 10 },
  'Biomed': { icon: 'activity', description: 'Biomedical device protocols', order: 11 },
  'Medical Imaging': { icon: 'image', description: 'DICOM and medical imaging services', order: 12 },
  'Cloud Services': { icon: 'cloud', description: 'Cloud platform and SaaS services', order: 13 },
  'Collaboration': { icon: 'message-circle', description: 'Team communication and conferencing', order: 14 },
  'VPN': { icon: 'lock', description: 'Virtual Private Network protocols', order: 15 },
  'Monitoring': { icon: 'bar-chart', description: 'System and network monitoring', order: 16 },
  'Container': { icon: 'box', description: 'Container orchestration and management', order: 17 },
  'Security': { icon: 'shield-check', description: 'Security infrastructure services', order: 18 },
  'Messaging': { icon: 'send', description: 'Message queuing and streaming', order: 19 },
  'Streaming': { icon: 'play', description: 'Media streaming protocols', order: 20 },
  'Gaming': { icon: 'gamepad', description: 'Gaming and entertainment services', order: 21 },
  'IoT': { icon: 'cpu', description: 'Internet of Things protocols', order: 22 },
  'Industrial': { icon: 'factory', description: 'Industrial control systems (ICS/SCADA)', order: 23 },
  'Voice/Video': { icon: 'phone', description: 'VoIP and video conferencing', order: 24 },
  'Printing': { icon: 'printer', description: 'Print services and protocols', order: 25 },
  'Time Services': { icon: 'clock', description: 'Time synchronization services', order: 26 },
  'Name Services': { icon: 'tag', description: 'Name resolution services', order: 27 },
  'Routing': { icon: 'git-branch', description: 'Routing protocols', order: 28 },
  'Storage': { icon: 'hard-drive', description: 'Storage area network protocols', order: 29 },
  'Virtualization': { icon: 'server', description: 'Virtualization management', order: 30 },
  'Development': { icon: 'code', description: 'Development and CI/CD tools', order: 31 },
  'Legacy': { icon: 'alert-triangle', description: 'Deprecated/legacy protocols', order: 32 },
  'Vendor Specific': { icon: 'package', description: 'Vendor-specific management protocols', order: 33 },
  'Other': { icon: 'more-horizontal', description: 'Miscellaneous services', order: 99 },
};

// ============================================================================
// Utility Functions
// ============================================================================

/**
 * Format service as protocol-port string (e.g., "TCP-80", "UDP-53")
 */
export function formatService(service: Service): string {
  if (typeof service.port === 'object') {
    return `${service.protocol}-${service.port.start}-${service.port.end}`;
  }
  return `${service.protocol}-${service.port}`;
}

/**
 * Format service for display with name
 */
export function formatServiceDisplay(service: Service): string {
  const portStr = typeof service.port === 'object' 
    ? `${service.port.start}-${service.port.end}`
    : service.port.toString();
  return `${service.name} (${service.protocol}/${portStr})`;
}

/**
 * Parse service string (e.g., "TCP-80") into Service object
 */
export function parseService(serviceStr: string): Service | null {
  // Handle range format: TCP-30000-32767
  const rangeMatch = serviceStr.match(/^(TCP|UDP|TCP\/UDP|SCTP)-(\d+)-(\d+)$/i);
  if (rangeMatch) {
    const protocol = rangeMatch[1].toUpperCase() as Protocol;
    const start = parseInt(rangeMatch[2], 10);
    const end = parseInt(rangeMatch[3], 10);
    
    const found = SERVICES.find(s => 
      s.protocol === protocol && 
      typeof s.port === 'object' &&
      s.port.start === start &&
      s.port.end === end
    );
    
    return found || {
      id: serviceStr.toLowerCase(),
      name: `Custom Range ${protocol}/${start}-${end}`,
      protocol: protocol === 'TCP/UDP' ? 'TCP' : protocol,
      port: { start, end },
      category: 'Other',
      description: `Custom ${protocol} port range ${start}-${end}`,
    };
  }
  
  // Handle single port format: TCP-80
  const match = serviceStr.match(/^(TCP|UDP|TCP\/UDP|SCTP)-(\d+)$/i);
  if (!match) return null;
  
  const protocol = match[1].toUpperCase() as Protocol;
  const port = parseInt(match[2], 10);
  
  // Find exact match first
  const exactMatch = SERVICES.find(s => 
    s.protocol === protocol && s.port === port
  );
  if (exactMatch) return exactMatch;
  
  // Check if port falls within any range
  const rangeService = SERVICES.find(s => 
    s.protocol === protocol &&
    typeof s.port === 'object' &&
    port >= s.port.start &&
    port <= s.port.end
  );
  if (rangeService) return rangeService;
  
  // Return custom service
  return {
    id: serviceStr.toLowerCase(),
    name: `Custom ${protocol}-${port}`,
    protocol: protocol === 'TCP/UDP' ? 'TCP' : protocol,
    port: port,
    category: 'Other',
    description: `Custom ${protocol} service on port ${port}`,
  };
}

/**
 * Parse a port number to find matching services
 */
export function parsePort(port: number, protocol?: Protocol): Service[] {
  return SERVICES.filter(s => {
    const protocolMatch = !protocol || s.protocol === protocol || s.protocol === 'TCP/UDP';
    if (!protocolMatch) return false;
    
    if (typeof s.port === 'number') {
      return s.port === port;
    }
    return port >= s.port.start && port <= s.port.end;
  });
}

/**
 * Search services by query string with advanced matching
 */
export function searchServices(query: string, options?: {
  categories?: ServiceCategory[];
  protocols?: Protocol[];
  riskLevels?: RiskLevel[];
  healthcareOnly?: boolean;
  deprecatedOnly?: boolean;
  commonOnly?: boolean;
  limit?: number;
}): Service[] {
  let results = [...SERVICES];
  
  // Apply filters
  if (options?.categories?.length) {
    results = results.filter(s => options.categories!.includes(s.category));
  }
  
  if (options?.protocols?.length) {
    results = results.filter(s => options.protocols!.includes(s.protocol as Protocol));
  }
  
  if (options?.riskLevels?.length) {
    results = results.filter(s => s.riskLevel && options.riskLevels!.includes(s.riskLevel));
  }
  
  if (options?.healthcareOnly) {
    results = results.filter(s => s.healthcareCritical === true);
  }
  
  if (options?.deprecatedOnly) {
    results = results.filter(s => s.deprecated === true);
  }
  
  if (options?.commonOnly) {
    results = results.filter(s => s.common === true);
  }
  
  // Apply text search
  if (query && query.trim().length > 0) {
    const lowerQuery = query.toLowerCase().trim();
    const queryTerms = lowerQuery.split(/\s+/);
    
    results = results.filter(service => {
      const searchableText = [
        service.id,
        service.name,
        service.category,
        service.subcategory,
        service.description,
        service.vendor,
        service.ianaName,
        typeof service.port === 'number' ? service.port.toString() : `${service.port.start}-${service.port.end}`,
        formatService(service),
        ...(service.tags || []),
      ].filter(Boolean).join(' ').toLowerCase();
      
      return queryTerms.every(term => searchableText.includes(term));
    });
  }
  
  // Apply limit
  if (options?.limit && options.limit > 0) {
    results = results.slice(0, options.limit);
  }
  
  return results;
}

/**
 * Get services by category
 */
export function getServicesByCategory(category: ServiceCategory): Service[] {
  return SERVICES.filter(service => service.category === category);
}

/**
 * Get all unique categories with counts
 */
export function getServiceCategories(): Array<{ category: ServiceCategory; count: number; metadata: typeof CATEGORY_METADATA[ServiceCategory] }> {
  const categories = new Map<ServiceCategory, number>();
  
  SERVICES.forEach(service => {
    categories.set(service.category, (categories.get(service.category) || 0) + 1);
  });
  
  return Array.from(categories.entries())
    .map(([category, count]) => ({
      category,
      count,
      metadata: CATEGORY_METADATA[category],
    }))
    .sort((a, b) => a.metadata.order - b.metadata.order);
}

/**
 * Get common/frequently used services
 */
export function getCommonServices(): Service[] {
  return SERVICES.filter(service => service.common === true);
}

/**
 * Get healthcare-critical services
 */
export function getHealthcareServices(): Service[] {
  return SERVICES.filter(service => 
    service.healthcareCritical === true || 
    service.category === 'Healthcare' || 
    service.category === 'Biomed' ||
    service.category === 'Medical Imaging'
  );
}

/**
 * Get deprecated/legacy services for audit
 */
export function getDeprecatedServices(): Service[] {
  return SERVICES.filter(service => service.deprecated === true);
}

/**
 * Get services by risk level
 */
export function getServicesByRiskLevel(riskLevel: RiskLevel): Service[] {
  return SERVICES.filter(service => service.riskLevel === riskLevel);
}

/**
 * Get services by compliance framework
 */
export function getServicesByCompliance(framework: ComplianceFramework): Service[] {
  return SERVICES.filter(service => 
    service.compliance?.includes(framework)
  );
}

/**
 * Get service group by ID
 */
export function getServiceGroup(groupId: string): ServiceGroup | undefined {
  return SERVICE_GROUPS.find(g => g.id === groupId);
}

/**
 * Expand a service group to its constituent services
 */
export function expandServiceGroup(groupId: string): Service[] {
  const group = getServiceGroup(groupId);
  if (!group) return [];
  
  return group.services
    .map(serviceId => SERVICES.find(s => s.id === serviceId))
    .filter((s): s is Service => s !== undefined);
}

/**
 * Get all service groups with their expanded services
 */
export function getAllServiceGroups(): Array<ServiceGroup & { expandedServices: Service[] }> {
  return SERVICE_GROUPS.map(group => ({
    ...group,
    expandedServices: expandServiceGroup(group.id),
  }));
}

/**
 * Find the best matching service for a port
 */
export function findBestMatch(port: number, protocol: Protocol, name?: string): Service | null {
  const candidates = parsePort(port, protocol);
  
  if (candidates.length === 0) return null;
  if (candidates.length === 1) return candidates[0];
  
  // If name provided, try to match
  if (name) {
    const nameMatch = candidates.find(c => 
      c.name.toLowerCase() === name.toLowerCase() ||
      c.ianaName?.toLowerCase() === name.toLowerCase()
    );
    if (nameMatch) return nameMatch;
  }
  
  // Prefer common services
  const common = candidates.find(c => c.common);
  if (common) return common;
  
  // Return first match
  return candidates[0];
}

/**
 * Validate if a port number is valid
 */
export function isValidPort(port: number): boolean {
  return Number.isInteger(port) && port >= 0 && port <= 65535;
}

/**
 * Check if a service is considered secure
 */
export function isSecureService(service: Service): boolean {
  return service.encryption === 'encrypted' && 
         !service.deprecated &&
         (service.riskLevel === 'low' || service.riskLevel === 'info');
}

/**
 * Get security recommendations for a service
 */
export function getSecurityRecommendations(service: Service): string[] {
  const recommendations: string[] = [];
  
  if (service.deprecated) {
    recommendations.push(`This service is deprecated. ${service.secureAlternative ? `Consider using ${service.secureAlternative} instead.` : 'Consider using a modern alternative.'}`);
  }
  
  if (service.encryption === 'unencrypted') {
    recommendations.push('Traffic is unencrypted. Ensure this service is only used on trusted networks or implement TLS termination.');
  }
  
  if (service.riskLevel === 'critical') {
    recommendations.push('Critical security risk. This service should be disabled or strictly controlled with compensating controls.');
  } else if (service.riskLevel === 'high') {
    recommendations.push('High security risk. Implement strict access controls and monitoring.');
  }
  
  if (service.secureAlternative) {
    const altService = SERVICES.find(s => s.id === service.secureAlternative);
    if (altService) {
      recommendations.push(`Secure alternative available: ${altService.name} (${formatService(altService)})`);
    }
  }
  
  if (service.compliance?.length) {
    recommendations.push(`Relevant compliance frameworks: ${service.compliance.join(', ')}`);
  }
  
  return recommendations;
}

/**
 * Group services by a specified field
 */
export function groupServicesBy<K extends keyof Service>(
  services: Service[],
  field: K
): Map<Service[K], Service[]> {
  const grouped = new Map<Service[K], Service[]>();
  
  services.forEach(service => {
    const key = service[field];
    if (key !== undefined) {
      const existing = grouped.get(key) || [];
      existing.push(service);
      grouped.set(key, existing);
    }
  });
  
  return grouped;
}

/**
 * Generate a summary report of services
 */
export function generateServiceSummary(services: Service[]): {
  total: number;
  byCategory: Record<string, number>;
  byRiskLevel: Record<string, number>;
  byEncryption: Record<string, number>;
  deprecated: number;
  healthcareCritical: number;
} {
  const summary = {
    total: services.length,
    byCategory: {} as Record<string, number>,
    byRiskLevel: {} as Record<string, number>,
    byEncryption: {} as Record<string, number>,
    deprecated: 0,
    healthcareCritical: 0,
  };
  
  services.forEach(service => {
    // Category
    summary.byCategory[service.category] = (summary.byCategory[service.category] || 0) + 1;
    
    // Risk level
    if (service.riskLevel) {
      summary.byRiskLevel[service.riskLevel] = (summary.byRiskLevel[service.riskLevel] || 0) + 1;
    }
    
    // Encryption
    if (service.encryption) {
      summary.byEncryption[service.encryption] = (summary.byEncryption[service.encryption] || 0) + 1;
    }
    
    // Deprecated
    if (service.deprecated) {
      summary.deprecated++;
    }
    
    // Healthcare critical
    if (service.healthcareCritical) {
      summary.healthcareCritical++;
    }
  });
  
  return summary;
}

/**
 * Export services to CSV format
 */
export function exportServicesToCSV(services: Service[]): string {
  const headers = [
    'ID',
    'Name',
    'Protocol',
    'Port',
    'Category',
    'Subcategory',
    'Description',
    'Risk Level',
    'Encryption',
    'Deprecated',
    'Secure Alternative',
    'Vendor',
    'IANA Name',
    'Healthcare Critical',
    'Compliance',
    'Tags',
  ];
  
  const rows = services.map(s => [
    s.id,
    s.name,
    s.protocol,
    typeof s.port === 'object' ? `${s.port.start}-${s.port.end}` : s.port.toString(),
    s.category,
    s.subcategory || '',
    s.description || '',
    s.riskLevel || '',
    s.encryption || '',
    s.deprecated ? 'Yes' : 'No',
    s.secureAlternative || '',
    s.vendor || '',
    s.ianaName || '',
    s.healthcareCritical ? 'Yes' : 'No',
    s.compliance?.join('; ') || '',
    s.tags?.join('; ') || '',
  ]);
  
  const escapeCSV = (value: string | number): string => {
    const str = String(value);
    if (str.includes(',') || str.includes('"') || str.includes('\n')) {
      return `"${str.replace(/"/g, '""')}"`;
    }
    return str;
  };
  
  return [
    headers.join(','),
    ...rows.map(row => row.map(escapeCSV).join(',')),
  ].join('\n');
}

/**
 * Import services from CSV format
 */
export function importServicesFromCSV(csv: string): Service[] {
  const lines = csv.split('\n').filter(line => line.trim());
  if (lines.length < 2) return [];
  
  const services: Service[] = [];
  
  // Skip header row
  for (let i = 1; i < lines.length; i++) {
    const values = parseCSVLine(lines[i]);
    if (values.length < 4) continue;
    
    const portStr = values[3];
    let port: number | PortRange;
    if (portStr.includes('-')) {
      const [start, end] = portStr.split('-').map(p => parseInt(p, 10));
      port = { start, end };
    } else {
      port = parseInt(portStr, 10);
    }
    
    services.push({
      id: values[0] || `custom-${Date.now()}-${i}`,
      name: values[1] || 'Unknown',
      protocol: (values[2] as Protocol) || 'TCP',
      port,
      category: (values[4] as ServiceCategory) || 'Other',
      subcategory: values[5] || undefined,
      description: values[6] || undefined,
      riskLevel: (values[7] as RiskLevel) || undefined,
      encryption: (values[8] as EncryptionStatus) || undefined,
      deprecated: values[9]?.toLowerCase() === 'yes',
      secureAlternative: values[10] || undefined,
      vendor: values[11] || undefined,
      ianaName: values[12] || undefined,
      healthcareCritical: values[13]?.toLowerCase() === 'yes',
      compliance: values[14] ? values[14].split(';').map(c => c.trim() as ComplianceFramework) : undefined,
      tags: values[15] ? values[15].split(';').map(t => t.trim()) : undefined,
    });
  }
  
  return services;
}

/**
 * Helper function to parse CSV line handling quoted values
 */
function parseCSVLine(line: string): string[] {
  const values: string[] = [];
  let current = '';
  let inQuotes = false;
  
  for (let i = 0; i < line.length; i++) {
    const char = line[i];
    const nextChar = line[i + 1];
    
    if (inQuotes) {
      if (char === '"' && nextChar === '"') {
        current += '"';
        i++; // Skip next quote
      } else if (char === '"') {
        inQuotes = false;
      } else {
        current += char;
      }
    } else {
      if (char === '"') {
        inQuotes = true;
      } else if (char === ',') {
        values.push(current.trim());
        current = '';
      } else {
        current += char;
      }
    }
  }
  
  values.push(current.trim());
  return values;
}

/**
 * Create a custom service
 */
export function createCustomService(
  name: string,
  protocol: Protocol,
  port: number | PortRange,
  category: ServiceCategory = 'Other',
  options?: Partial<Omit<Service, 'id' | 'name' | 'protocol' | 'port' | 'category'>>
): Service {
  const portStr = typeof port === 'object' ? `${port.start}-${port.end}` : port.toString();
  const id = `custom-${protocol.toLowerCase()}-${portStr}`;
  
  return {
    id,
    name,
    protocol,
    port,
    category,
    ...options,
  };
}

/**
 * Merge custom services with the default database
 */
export function mergeServices(customServices: Service[]): Service[] {
  const merged = new Map<string, Service>();
  
  // Add default services
  SERVICES.forEach(s => merged.set(s.id, s));
  
  // Override with custom services
  customServices.forEach(s => merged.set(s.id, s));
  
  return Array.from(merged.values());
}

/**
 * Get services count statistics
 */
export function getServiceStats(): {
  total: number;
  byProtocol: Record<Protocol, number>;
  categories: number;
  common: number;
  deprecated: number;
  healthcareCritical: number;
  encrypted: number;
  unencrypted: number;
} {
  const stats = {
    total: SERVICES.length,
    byProtocol: { TCP: 0, UDP: 0, 'TCP/UDP': 0, SCTP: 0, ICMP: 0 } as Record<Protocol, number>,
    categories: 0,
    common: 0,
    deprecated: 0,
    healthcareCritical: 0,
    encrypted: 0,
    unencrypted: 0,
  };
  
  const categories = new Set<string>();
  
  SERVICES.forEach(s => {
    stats.byProtocol[s.protocol] = (stats.byProtocol[s.protocol] || 0) + 1;
    categories.add(s.category);
    if (s.common) stats.common++;
    if (s.deprecated) stats.deprecated++;
    if (s.healthcareCritical) stats.healthcareCritical++;
    if (s.encryption === 'encrypted') stats.encrypted++;
    if (s.encryption === 'unencrypted') stats.unencrypted++;
  });
  
  stats.categories = categories.size;
  
  return stats;
}

/**
 * Filter services by multiple criteria
 */
export function filterServices(criteria: {
  query?: string;
  categories?: ServiceCategory[];
  protocols?: Protocol[];
  riskLevels?: RiskLevel[];
  encryption?: EncryptionStatus[];
  compliance?: ComplianceFramework[];
  vendors?: string[];
  healthcareOnly?: boolean;
  deprecatedOnly?: boolean;
  commonOnly?: boolean;
  portMin?: number;
  portMax?: number;
}): Service[] {
  return SERVICES.filter(service => {
    // Text search
    if (criteria.query) {
      const q = criteria.query.toLowerCase();
      const searchable = [
        service.id, service.name, service.description,
        service.vendor, service.ianaName, ...(service.tags || [])
      ].filter(Boolean).join(' ').toLowerCase();
      if (!searchable.includes(q)) return false;
    }
    
    // Category filter
    if (criteria.categories?.length && !criteria.categories.includes(service.category)) {
      return false;
    }
    
    // Protocol filter
    if (criteria.protocols?.length && !criteria.protocols.includes(service.protocol as Protocol)) {
      return false;
    }
    
    // Risk level filter
    if (criteria.riskLevels?.length && service.riskLevel && !criteria.riskLevels.includes(service.riskLevel)) {
      return false;
    }
    
    // Encryption filter
    if (criteria.encryption?.length && service.encryption && !criteria.encryption.includes(service.encryption)) {
      return false;
    }
    
    // Compliance filter
    if (criteria.compliance?.length) {
      const hasCompliance = criteria.compliance.some(c => service.compliance?.includes(c));
      if (!hasCompliance) return false;
    }
    
    // Vendor filter
    if (criteria.vendors?.length && service.vendor && !criteria.vendors.includes(service.vendor)) {
      return false;
    }
    
    // Boolean filters
    if (criteria.healthcareOnly && !service.healthcareCritical) return false;
    if (criteria.deprecatedOnly && !service.deprecated) return false;
    if (criteria.commonOnly && !service.common) return false;
    
    // Port range filter
    if (criteria.portMin !== undefined || criteria.portMax !== undefined) {
      const port = typeof service.port === 'number' ? service.port : service.port.start;
      if (criteria.portMin !== undefined && port < criteria.portMin) return false;
      if (criteria.portMax !== undefined && port > criteria.portMax) return false;
    }
    
    return true;
  });
}

/**
 * Get all unique vendors
 */
export function getVendors(): string[] {
  const vendors = new Set<string>();
  SERVICES.forEach(s => {
    if (s.vendor) vendors.add(s.vendor);
  });
  return Array.from(vendors).sort();
}

/**
 * Get all unique tags
 */
export function getTags(): string[] {
  const tags = new Set<string>();
  SERVICES.forEach(s => {
    s.tags?.forEach(t => tags.add(t));
  });
  return Array.from(tags).sort();
}

/**
 * Get services by tag
 */
export function getServicesByTag(tag: string): Service[] {
  const lowerTag = tag.toLowerCase();
  return SERVICES.filter(s => s.tags?.some(t => t.toLowerCase() === lowerTag));
}

/**
 * Check if a port/protocol combination is healthcare-related
 */
export function isHealthcarePort(port: number, protocol: Protocol = 'TCP'): boolean {
  const services = parsePort(port, protocol);
  return services.some(s => 
    s.healthcareCritical || 
    s.category === 'Healthcare' || 
    s.category === 'Biomed' || 
    s.category === 'Medical Imaging'
  );
}

/**
 * Get HIPAA-relevant services
 */
export function getHIPAAServices(): Service[] {
  return SERVICES.filter(s => s.compliance?.includes('HIPAA'));
}

/**
 * Get PCI-DSS relevant services
 */
export function getPCIDSSServices(): Service[] {
  return SERVICES.filter(s => s.compliance?.includes('PCI-DSS'));
}

/**
 * Sort services by various criteria
 */
export function sortServices(
  services: Service[],
  sortBy: 'name' | 'port' | 'category' | 'risk' = 'name',
  direction: 'asc' | 'desc' = 'asc'
): Service[] {
  const sorted = [...services].sort((a, b) => {
    let comparison = 0;
    
    switch (sortBy) {
      case 'name':
        comparison = a.name.localeCompare(b.name);
        break;
      case 'port':
        const portA = typeof a.port === 'number' ? a.port : a.port.start;
        const portB = typeof b.port === 'number' ? b.port : b.port.start;
        comparison = portA - portB;
        break;
      case 'category':
        comparison = a.category.localeCompare(b.category);
        break;
      case 'risk':
        const riskOrder = { critical: 1, high: 2, medium: 3, low: 4, info: 5 };
        const riskA = a.riskLevel ? riskOrder[a.riskLevel] : 99;
        const riskB = b.riskLevel ? riskOrder[b.riskLevel] : 99;
        comparison = riskA - riskB;
        break;
    }
    
    return direction === 'desc' ? -comparison : comparison;
  });
  
  return sorted;
}

// ============================================================================
// Default Export
// ============================================================================

export default {
  SERVICES,
  SERVICE_GROUPS,
  RISK_LEVELS,
  CATEGORY_METADATA,
  formatService,
  formatServiceDisplay,
  parseService,
  parsePort,
  searchServices,
  getServicesByCategory,
  getServiceCategories,
  getCommonServices,
  getHealthcareServices,
  getDeprecatedServices,
  getServicesByRiskLevel,
  getServicesByCompliance,
  getServiceGroup,
  expandServiceGroup,
  getAllServiceGroups,
  findBestMatch,
  isValidPort,
  isSecureService,
  getSecurityRecommendations,
  groupServicesBy,
  generateServiceSummary,
  exportServicesToCSV,
  importServicesFromCSV,
  createCustomService,
  mergeServices,
  getServiceStats,
  filterServices,
  getVendors,
  getTags,
  getServicesByTag,
  isHealthcarePort,
  getHIPAAServices,
  getPCIDSSServices,
  sortServices,
};