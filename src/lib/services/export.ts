// ═══════════════════════════════════════════════════════════════════════════════
// CNTRL Export Service - Enterprise-Grade Network Report Generator
// Modern, Glamorous, Sleek Export Functionality for ISE & Catalyst Center
// ═══════════════════════════════════════════════════════════════════════════════

interface ExportData {
  // ISE format
  endpoints?: any[];
  policies?: any[];
  policySets?: any[];
  alarms?: any[];
  identityGroups?: any[];
  networkDevices?: any[];
  guestUsers?: any[];
  certificates?: any[];
  sgtPolicies?: any[];
  // Catalyst Center format
  exceptions?: any[];
  total_devices?: number;
  total_interfaces?: number;
  findings?: any[];
  recommendations?: any[];
  summary?: {
    endpoints?: number;
    authorization_policies?: number;
    policy_sets?: number;
    system_alarms?: number;
    identity_groups?: number;
    network_devices?: number;
    guest_users?: number;
    certificates?: number;
    sgt_policies?: number;
    total?: number;
    // Catalyst Center specific
    interfaces_with_exceptions?: number;
    devices_with_exceptions?: number;
    command_distribution?: any;
    building_distribution?: any[];
  };
  metadata?: {
    generated_at?: string;
    collection_duration_ms?: number;
    ise_version?: string;
    catalyst_center_version?: string;
    connection_host?: string;
    warnings?: string[];
  };
}

// ═══════════════════════════════════════════════════════════════════════════════
// Design System Constants - Unified Brand Identity
// ═══════════════════════════════════════════════════════════════════════════════

const DESIGN_SYSTEM = {
  colors: {
    // Primary Brand Colors
    primaryCyan: { hex: '00E5FF', rgb: [0, 229, 255] as [number, number, number] },
    primaryViolet: { hex: '8B5CF6', rgb: [139, 92, 246] as [number, number, number] },
    primaryIndigo: { hex: '6366F1', rgb: [99, 102, 241] as [number, number, number] },
    
    // Status Colors
    success: { hex: '22C55E', rgb: [34, 197, 94] as [number, number, number] },
    warning: { hex: 'F59E0B', rgb: [245, 158, 11] as [number, number, number] },
    danger: { hex: 'EF4444', rgb: [239, 68, 68] as [number, number, number] },
    info: { hex: '3B82F6', rgb: [59, 130, 246] as [number, number, number] },
    
    // Neutrals
    dark: { hex: '0F172A', rgb: [15, 23, 42] as [number, number, number] },
    darkAlt: { hex: '1E293B', rgb: [30, 41, 59] as [number, number, number] },
    medium: { hex: '64748B', rgb: [100, 116, 139] as [number, number, number] },
    light: { hex: 'F1F5F9', rgb: [241, 245, 249] as [number, number, number] },
    white: { hex: 'FFFFFF', rgb: [255, 255, 255] as [number, number, number] },
    
    // Excel Accent Colors (Hex without #)
    excelPrimary: '00E5FF',
    excelSecondary: '8B5CF6',
    excelHeader: '0F172A',
    excelHeaderAlt: '1E293B',
    excelSuccess: '22C55E',
    excelWarning: 'F59E0B',
    excelDanger: 'EF4444',
    excelInfo: '3B82F6',
    excelAltRow: 'F8FAFC',
    excelBorder: 'E2E8F0',
  },
  fonts: {
    title: 'helvetica',
    body: 'helvetica',
  },
  spacing: {
    margin: 15,
    padding: 10,
    cardGap: 4,
  },
} as const;

// ═══════════════════════════════════════════════════════════════════════════════
// Export Service Class
// ═══════════════════════════════════════════════════════════════════════════════

class ExportService {
  private showNotification(message: string, type: 'info' | 'success' | 'error' | 'warning' = 'info') {
    console.log(`[${type.toUpperCase()}] ${message}`);
  }

  private flattenValue(value: any): string {
    if (value === null || value === undefined) return '';
    if (Array.isArray(value)) return value.map((v: any) => String(v)).join('; ');
    if (typeof value === 'object') return JSON.stringify(value);
    return String(value).replace(/"/g, '""');
  }

  private createCsv(dataArray: any[]): string {
    if (dataArray.length === 0) return '';

    const headers: string[] = [];
    const seenHeaders = new Set<string>();
    
    dataArray.forEach(row => {
      Object.keys(row).forEach(key => {
        if (!seenHeaders.has(key)) {
          seenHeaders.add(key);
          headers.push(key);
        }
      });
    });

    const csvRows = [
      headers.map(h => `"${h.replace(/"/g, '""')}"`).join(','),
      ...dataArray.map(row => 
        headers.map(header => {
          const value = row[header];
          const flattened = this.flattenValue(value);
          return `"${flattened}"`;
        }).join(',')
      )
    ];
    
    return csvRows.join('\n');
  }

  private formatHeaderText(key: string): string {
    return key
      .replace(/_/g, ' ')
      .replace(/([a-z])([A-Z])/g, '$1 $2')
      .split(' ')
      .map(word => word.charAt(0).toUpperCase() + word.slice(1).toLowerCase())
      .join(' ');
  }

  private getComplianceStatus(exceptions: any[]): { compliant: number; partial: number; nonCompliant: number } {
    let compliant = 0, partial = 0, nonCompliant = 0;
    
    exceptions?.forEach((exception: any) => {
      const status = String(exception.compliance_status || exception.status || '').toLowerCase();
      if (status === 'compliant') compliant++;
      else if (['partialcompliant', 'partial-compliant', 'partial_compliant', 'partial'].includes(status)) partial++;
      else if (['noncompliant', 'non-compliant', 'non_compliant'].includes(status)) nonCompliant++;
    });
    
    return { compliant, partial, nonCompliant };
  }

  // ═══════════════════════════════════════════════════════════════════════════
  // CSV Export
  // ═══════════════════════════════════════════════════════════════════════════

  exportAsCsv(filename: string, data: ExportData, multiTab: boolean = false): void {
    const baseFilename = filename || `port-configuration-exceptions-${new Date().toISOString().split('T')[0]}`;
    let exportedCount = 0;
    const isCatalystFormat = data.exceptions !== undefined;

    if (isCatalystFormat) {
      if (data.exceptions && data.exceptions.length > 0) {
        const csvContent = this.createCsv(data.exceptions);
        if (csvContent) {
          this.downloadFile(csvContent, `${baseFilename}.csv`, 'text/csv;charset=utf-8;');
          exportedCount++;
        }
      }
      if (exportedCount > 0) {
        this.showNotification(`Exported ${exportedCount} CSV file(s)`, 'success');
      } else {
        this.showNotification('No data to export', 'warning');
      }
      return;
    }

    if (multiTab) {
      const datasets: { data: any[]; suffix: string }[] = [
        { data: data.endpoints || [], suffix: 'endpoints' },
        { data: data.policies || [], suffix: 'authorization-policies' },
        { data: data.policySets || [], suffix: 'policy-sets' },
        { data: data.alarms || [], suffix: 'system-alarms' },
        { data: data.identityGroups || [], suffix: 'identity-groups' },
        { data: data.networkDevices || [], suffix: 'network-devices' },
        { data: data.guestUsers || [], suffix: 'guest-users' },
        { data: data.certificates || [], suffix: 'certificates' },
        { data: data.sgtPolicies || [], suffix: 'sgt-policies' },
      ];

      datasets.forEach(({ data: arr, suffix }) => {
        if (arr.length > 0) {
          const csvContent = this.createCsv(arr);
          if (csvContent) {
            this.downloadFile(csvContent, `${baseFilename}-${suffix}.csv`, 'text/csv;charset=utf-8;');
            exportedCount++;
          }
        }
      });

      if (exportedCount > 0) {
        this.showNotification(`Exported ${exportedCount} CSV file(s)`, 'success');
      } else {
        this.showNotification('No data to export', 'warning');
      }
    } else {
      const currentData = data.endpoints?.length ? data.endpoints :
                         data.policies?.length ? data.policies :
                         data.policySets?.length ? data.policySets :
                         data.alarms?.length ? data.alarms : [];
      
      if (currentData.length === 0) {
        this.showNotification('No data to export', 'warning');
        return;
      }

      const csvContent = this.createCsv(currentData);
      this.downloadFile(csvContent, `${baseFilename}.csv`, 'text/csv;charset=utf-8;');
      this.showNotification(`Exported ${currentData.length} records to ${baseFilename}.csv`, 'success');
    }
  }

  // ═══════════════════════════════════════════════════════════════════════════
  // XLSX Export - Enterprise-Grade Glamorous Styling
  // ═══════════════════════════════════════════════════════════════════════════

  exportAsXlsx(filename: string, data: ExportData): void {
    import('xlsx').then((XLSX: any) => {
      try {
      const workbook = XLSX.utils.book_new();
      let hasData = false;
      const isCatalystFormat = data.exceptions !== undefined;
      const baseFilename = filename || (isCatalystFormat 
        ? `port-configuration-exceptions-${new Date().toISOString().split('T')[0]}` 
        : `ise-exceptions-${new Date().toISOString().split('T')[0]}`);

      // ─────────────────────────────────────────────────────────────────────
      // Excel Style Definitions - Modern Glassmorphism Theme
      // ─────────────────────────────────────────────────────────────────────

      const styles = {
        // Title Row Style
        titleStyle: {
          font: { bold: true, sz: 18, color: { rgb: 'FFFFFF' } },
          fill: { fgColor: { rgb: DESIGN_SYSTEM.colors.excelHeader } },
          alignment: { horizontal: 'center', vertical: 'center' },
          border: {
            bottom: { style: 'medium', color: { rgb: DESIGN_SYSTEM.colors.excelPrimary } }
          }
        },
        // Subtitle Style
        subtitleStyle: {
          font: { bold: false, sz: 11, color: { rgb: DESIGN_SYSTEM.colors.excelPrimary } },
          fill: { fgColor: { rgb: DESIGN_SYSTEM.colors.excelHeaderAlt } },
          alignment: { horizontal: 'center', vertical: 'center' }
        },
        // Header Style
        headerStyle: {
          font: { bold: true, sz: 11, color: { rgb: 'FFFFFF' } },
          fill: { fgColor: { rgb: DESIGN_SYSTEM.colors.excelHeader } },
          alignment: { horizontal: 'center', vertical: 'center', wrapText: true },
          border: {
            top: { style: 'thin', color: { rgb: DESIGN_SYSTEM.colors.excelPrimary } },
            bottom: { style: 'medium', color: { rgb: DESIGN_SYSTEM.colors.excelPrimary } },
            left: { style: 'thin', color: { rgb: DESIGN_SYSTEM.colors.excelBorder } },
            right: { style: 'thin', color: { rgb: DESIGN_SYSTEM.colors.excelBorder } }
          }
        },
        // Data Row Style
        dataStyle: {
          font: { sz: 10, color: { rgb: '1E293B' } },
          alignment: { vertical: 'center', wrapText: true },
          border: {
            top: { style: 'thin', color: { rgb: DESIGN_SYSTEM.colors.excelBorder } },
            bottom: { style: 'thin', color: { rgb: DESIGN_SYSTEM.colors.excelBorder } },
            left: { style: 'thin', color: { rgb: DESIGN_SYSTEM.colors.excelBorder } },
            right: { style: 'thin', color: { rgb: DESIGN_SYSTEM.colors.excelBorder } }
          }
        },
        // Alternating Row Style
        altRowStyle: {
          font: { sz: 10, color: { rgb: '1E293B' } },
          fill: { fgColor: { rgb: DESIGN_SYSTEM.colors.excelAltRow } },
          alignment: { vertical: 'center', wrapText: true },
          border: {
            top: { style: 'thin', color: { rgb: DESIGN_SYSTEM.colors.excelBorder } },
            bottom: { style: 'thin', color: { rgb: DESIGN_SYSTEM.colors.excelBorder } },
            left: { style: 'thin', color: { rgb: DESIGN_SYSTEM.colors.excelBorder } },
            right: { style: 'thin', color: { rgb: DESIGN_SYSTEM.colors.excelBorder } }
          }
        },
        // Metric Card Styles
        metricLabel: {
          font: { bold: true, sz: 10, color: { rgb: '64748B' } },
          alignment: { horizontal: 'left', vertical: 'center' }
        },
        metricValue: {
          font: { bold: true, sz: 14, color: { rgb: DESIGN_SYSTEM.colors.excelHeader } },
          alignment: { horizontal: 'right', vertical: 'center' }
        },
        // Status Colors
        statusCompliant: {
          font: { bold: true, sz: 10, color: { rgb: DESIGN_SYSTEM.colors.excelSuccess } },
          fill: { fgColor: { rgb: 'DCFCE7' } },
          alignment: { horizontal: 'center', vertical: 'center' },
          border: {
            top: { style: 'thin', color: { rgb: DESIGN_SYSTEM.colors.excelSuccess } },
            bottom: { style: 'thin', color: { rgb: DESIGN_SYSTEM.colors.excelSuccess } },
            left: { style: 'thin', color: { rgb: DESIGN_SYSTEM.colors.excelSuccess } },
            right: { style: 'thin', color: { rgb: DESIGN_SYSTEM.colors.excelSuccess } }
          }
        },
        statusWarning: {
          font: { bold: true, sz: 10, color: { rgb: DESIGN_SYSTEM.colors.excelWarning } },
          fill: { fgColor: { rgb: 'FEF3C7' } },
          alignment: { horizontal: 'center', vertical: 'center' },
          border: {
            top: { style: 'thin', color: { rgb: DESIGN_SYSTEM.colors.excelWarning } },
            bottom: { style: 'thin', color: { rgb: DESIGN_SYSTEM.colors.excelWarning } },
            left: { style: 'thin', color: { rgb: DESIGN_SYSTEM.colors.excelWarning } },
            right: { style: 'thin', color: { rgb: DESIGN_SYSTEM.colors.excelWarning } }
          }
        },
        statusDanger: {
          font: { bold: true, sz: 10, color: { rgb: DESIGN_SYSTEM.colors.excelDanger } },
          fill: { fgColor: { rgb: 'FEE2E2' } },
          alignment: { horizontal: 'center', vertical: 'center' },
          border: {
            top: { style: 'thin', color: { rgb: DESIGN_SYSTEM.colors.excelDanger } },
            bottom: { style: 'thin', color: { rgb: DESIGN_SYSTEM.colors.excelDanger } },
            left: { style: 'thin', color: { rgb: DESIGN_SYSTEM.colors.excelDanger } },
            right: { style: 'thin', color: { rgb: DESIGN_SYSTEM.colors.excelDanger } }
          }
        },
        // Section Header
        sectionHeader: {
          font: { bold: true, sz: 12, color: { rgb: DESIGN_SYSTEM.colors.excelPrimary } },
          fill: { fgColor: { rgb: DESIGN_SYSTEM.colors.excelHeaderAlt } },
          alignment: { horizontal: 'left', vertical: 'center' },
          border: {
            bottom: { style: 'medium', color: { rgb: DESIGN_SYSTEM.colors.excelPrimary } }
          }
        }
      };

      // ─────────────────────────────────────────────────────────────────────
      // Helper: Create Glamorous Styled Worksheet
      // ─────────────────────────────────────────────────────────────────────

      const createGlamorousWorksheet = (
        dataArray: any[], 
        sheetTitle: string, 
        accentColor: string = DESIGN_SYSTEM.colors.excelPrimary
      ): any => {
        if (dataArray.length === 0) return null;

        // Flatten nested objects
        const flattenRow = (row: any): any => {
          const flattened: any = {};
          Object.keys(row).forEach(key => {
            const value = row[key];
            if (value === null || value === undefined) {
              flattened[key] = '';
            } else if (Array.isArray(value)) {
              flattened[key] = value.map((v: any) => String(v)).join('; ');
            } else if (typeof value === 'object') {
              flattened[key] = JSON.stringify(value);
            } else {
              flattened[key] = value;
            }
          });
          return flattened;
        };

        const flattenedData = dataArray.map(flattenRow);
        const headers = Object.keys(flattenedData[0] || {});
        
        // Build worksheet data with title rows
        const wsData: any[][] = [];
        
        // Row 0: Main Title
        wsData.push([sheetTitle]);
        
        // Row 1: Subtitle with timestamp
        const timestamp = new Date().toLocaleString('en-US', {
          year: 'numeric', month: 'long', day: 'numeric',
          hour: '2-digit', minute: '2-digit'
        });
        wsData.push([`Generated: ${timestamp} | Records: ${dataArray.length}`]);
        
        // Row 2: Empty spacer
        wsData.push([]);
        
        // Row 3: Headers
        wsData.push(headers.map(h => this.formatHeaderText(h)));
        
        // Data rows
        flattenedData.forEach(row => {
          wsData.push(headers.map(h => row[h] ?? ''));
        });

        const worksheet = XLSX.utils.aoa_to_sheet(wsData);
        
        // Calculate column widths
        const colWidths = headers.map((header, idx) => {
          let maxLen = Math.max(this.formatHeaderText(header).length, 12);
          flattenedData.forEach(row => {
            const val = String(row[header] || '');
            maxLen = Math.max(maxLen, Math.min(val.length, 50));
          });
          return { wch: maxLen + 2 };
        });
        worksheet['!cols'] = colWidths;
        
        // Merge title cells
        const lastCol = headers.length - 1;
        worksheet['!merges'] = [
          { s: { r: 0, c: 0 }, e: { r: 0, c: lastCol } }, // Title row
          { s: { r: 1, c: 0 }, e: { r: 1, c: lastCol } }, // Subtitle row
        ];
        
        // Row heights
        worksheet['!rows'] = [
          { hpt: 32 }, // Title
          { hpt: 22 }, // Subtitle
          { hpt: 8 },  // Spacer
          { hpt: 28 }, // Headers
        ];
        
        // Apply styles to cells
        const range = XLSX.utils.decode_range(worksheet['!ref'] || 'A1');
        
        for (let R = range.s.r; R <= range.e.r; ++R) {
          for (let C = range.s.c; C <= range.e.c; ++C) {
            const cellAddress = XLSX.utils.encode_cell({ r: R, c: C });
            if (!worksheet[cellAddress]) {
              worksheet[cellAddress] = { v: '', t: 's' };
            }
            
            const cell = worksheet[cellAddress];
            
            if (R === 0) {
              // Title row
              cell.s = {
                font: { bold: true, sz: 16, color: { rgb: 'FFFFFF' } },
                fill: { fgColor: { rgb: DESIGN_SYSTEM.colors.excelHeader } },
                alignment: { horizontal: 'center', vertical: 'center' },
                border: { bottom: { style: 'medium', color: { rgb: accentColor } } }
              };
            } else if (R === 1) {
              // Subtitle row
              cell.s = {
                font: { sz: 10, color: { rgb: accentColor } },
                fill: { fgColor: { rgb: DESIGN_SYSTEM.colors.excelHeaderAlt } },
                alignment: { horizontal: 'center', vertical: 'center' }
              };
            } else if (R === 3) {
              // Header row
              cell.s = {
                font: { bold: true, sz: 10, color: { rgb: 'FFFFFF' } },
                fill: { fgColor: { rgb: DESIGN_SYSTEM.colors.excelHeader } },
                alignment: { horizontal: 'center', vertical: 'center', wrapText: true },
                border: {
                  top: { style: 'thin', color: { rgb: accentColor } },
                  bottom: { style: 'medium', color: { rgb: accentColor } },
                  left: { style: 'thin', color: { rgb: DESIGN_SYSTEM.colors.excelBorder } },
                  right: { style: 'thin', color: { rgb: DESIGN_SYSTEM.colors.excelBorder } }
                }
              };
            } else if (R > 3) {
              // Data rows with alternating colors
              const isAlt = (R - 4) % 2 === 1;
              cell.s = {
                font: { sz: 10, color: { rgb: '1E293B' } },
                fill: isAlt ? { fgColor: { rgb: 'F8FAFC' } } : undefined,
                alignment: { vertical: 'center', wrapText: true },
                border: {
                  top: { style: 'thin', color: { rgb: DESIGN_SYSTEM.colors.excelBorder } },
                  bottom: { style: 'thin', color: { rgb: DESIGN_SYSTEM.colors.excelBorder } },
                  left: { style: 'thin', color: { rgb: DESIGN_SYSTEM.colors.excelBorder } },
                  right: { style: 'thin', color: { rgb: DESIGN_SYSTEM.colors.excelBorder } }
                }
              };
              
              // Apply status-specific styling
              const cellValue = String(cell.v || '').toLowerCase();
              if (cellValue === 'compliant' || cellValue === 'enabled' || cellValue === 'active' || cellValue === 'success') {
                cell.s = {
                  ...cell.s,
                  font: { bold: true, sz: 10, color: { rgb: '166534' } },
                  fill: { fgColor: { rgb: 'DCFCE7' } }
                };
              } else if (cellValue === 'partial' || cellValue === 'partialcompliant' || cellValue === 'warning' || cellValue === 'pending') {
                cell.s = {
                  ...cell.s,
                  font: { bold: true, sz: 10, color: { rgb: '92400E' } },
                  fill: { fgColor: { rgb: 'FEF3C7' } }
                };
              } else if (cellValue === 'noncompliant' || cellValue === 'non-compliant' || cellValue === 'disabled' || cellValue === 'error' || cellValue === 'critical') {
                cell.s = {
                  ...cell.s,
                  font: { bold: true, sz: 10, color: { rgb: '991B1B' } },
                  fill: { fgColor: { rgb: 'FEE2E2' } }
                };
              }
            }
          }
        }
        
        // Freeze panes (freeze below headers)
        worksheet['!freeze'] = { xSplit: 0, ySplit: 4, topLeftCell: 'A5' };
        
        return worksheet;
      };

      // ─────────────────────────────────────────────────────────────────────
      // Helper: Create Executive Summary Dashboard Sheet
      // ─────────────────────────────────────────────────────────────────────

      const createDashboardSheet = (summaryData: { label: string; value: number | string; color?: string }[], title: string): any => {
        const wsData: any[][] = [];
        
        // Title Section
        wsData.push(['', '', title, '', '']);
        wsData.push(['', '', isCatalystFormat ? 'Catalyst Center Network Analysis Dashboard' : 'Cisco ISE Infrastructure Analysis Dashboard', '', '']);
        wsData.push([]);
        
        // Timestamp and metadata
        const timestamp = new Date().toLocaleString('en-US', {
          weekday: 'long', year: 'numeric', month: 'long', day: 'numeric',
          hour: '2-digit', minute: '2-digit', timeZoneName: 'short'
        });
        wsData.push(['', 'Report Generated:', timestamp, '', '']);
        wsData.push([]);
        
        // Metrics Section Header
        wsData.push(['', '═══════════════════════════════════════════════════════════════════', '', '', '']);
        wsData.push(['', '  EXECUTIVE METRICS OVERVIEW', '', '', '']);
        wsData.push(['', '═══════════════════════════════════════════════════════════════════', '', '', '']);
        wsData.push([]);
        
        // Metrics in card-like layout (2 columns)
        for (let i = 0; i < summaryData.length; i += 2) {
          const item1 = summaryData[i];
          const item2 = summaryData[i + 1];
          
          wsData.push([
            '',
            `▸ ${item1.label}`,
            item1.value,
            item2 ? `▸ ${item2.label}` : '',
            item2 ? item2.value : ''
          ]);
        }
        
        wsData.push([]);
        wsData.push(['', '───────────────────────────────────────────────────────────────────', '', '', '']);
        
        // Add metadata if available
        if (data.metadata) {
          wsData.push([]);
          wsData.push(['', '  COLLECTION METADATA', '', '', '']);
          wsData.push(['', '───────────────────────────────────────────────────────────────────', '', '', '']);
          wsData.push(['', 'Connection Host:', data.metadata.connection_host || 'N/A', '', '']);
          if (data.metadata.ise_version) wsData.push(['', 'ISE Version:', data.metadata.ise_version, '', '']);
          if (data.metadata.catalyst_center_version) wsData.push(['', 'Catalyst Center Version:', data.metadata.catalyst_center_version, '', '']);
          wsData.push(['', 'Collection Duration:', data.metadata.collection_duration_ms ? `${(data.metadata.collection_duration_ms / 1000).toFixed(2)} seconds` : 'N/A', '', '']);
          if (data.metadata.warnings && data.metadata.warnings.length > 0) {
            wsData.push(['', 'Warnings:', data.metadata.warnings.join('; '), '', '']);
          }
        }
        
        const worksheet = XLSX.utils.aoa_to_sheet(wsData);
        
        // Column widths for dashboard
        worksheet['!cols'] = [
          { wch: 3 },   // Spacer
          { wch: 35 },  // Labels
          { wch: 25 },  // Values
          { wch: 35 },  // Labels 2
          { wch: 25 },  // Values 2
        ];
        
        // Merge title cells
        worksheet['!merges'] = [
          { s: { r: 0, c: 1 }, e: { r: 0, c: 3 } },
          { s: { r: 1, c: 1 }, e: { r: 1, c: 3 } },
        ];
        
        // Row heights
        worksheet['!rows'] = [
          { hpt: 36 }, // Main title
          { hpt: 20 }, // Subtitle
          { hpt: 12 }, // Spacer
          { hpt: 18 }, // Timestamp
        ];
        
        // Apply styling
        const range = XLSX.utils.decode_range(worksheet['!ref'] || 'A1');
        for (let R = range.s.r; R <= range.e.r; ++R) {
          for (let C = range.s.c; C <= range.e.c; ++C) {
            const cellAddress = XLSX.utils.encode_cell({ r: R, c: C });
            if (!worksheet[cellAddress]) continue;
            
            const cell = worksheet[cellAddress];
            
            if (R === 0) {
              cell.s = {
                font: { bold: true, sz: 20, color: { rgb: 'FFFFFF' } },
                fill: { fgColor: { rgb: DESIGN_SYSTEM.colors.excelHeader } },
                alignment: { horizontal: 'center', vertical: 'center' }
              };
            } else if (R === 1) {
              cell.s = {
                font: { sz: 11, color: { rgb: DESIGN_SYSTEM.colors.excelPrimary } },
                fill: { fgColor: { rgb: DESIGN_SYSTEM.colors.excelHeaderAlt } },
                alignment: { horizontal: 'center', vertical: 'center' }
              };
            } else if (String(cell.v).includes('═══') || String(cell.v).includes('───')) {
              cell.s = {
                font: { sz: 9, color: { rgb: DESIGN_SYSTEM.colors.excelPrimary } }
              };
            } else if (String(cell.v).includes('EXECUTIVE') || String(cell.v).includes('COLLECTION')) {
              cell.s = {
                font: { bold: true, sz: 12, color: { rgb: DESIGN_SYSTEM.colors.excelHeader } }
              };
            } else if (String(cell.v).startsWith('▸')) {
              cell.s = {
                font: { bold: true, sz: 11, color: { rgb: '475569' } },
                alignment: { horizontal: 'left', vertical: 'center' }
              };
            } else if (C === 2 || C === 4) {
              // Value columns
              const val = String(cell.v).toLowerCase();
              let valueColor: string = DESIGN_SYSTEM.colors.excelHeader;
              let bgColor: string | undefined = undefined;
              
              // Color-code based on value type
              if (!isNaN(Number(cell.v)) && Number(cell.v) > 0) {
                valueColor = DESIGN_SYSTEM.colors.excelInfo;
              }
              
              cell.s = {
                font: { bold: true, sz: 13, color: { rgb: valueColor } },
                alignment: { horizontal: 'left', vertical: 'center' },
                fill: bgColor ? { fgColor: { rgb: bgColor } } : undefined
              };
            }
          }
        }
        
        return worksheet;
      };

      // ─────────────────────────────────────────────────────────────────────
      // Build Workbook Based on Data Format
      // ─────────────────────────────────────────────────────────────────────

      if (isCatalystFormat) {
        // Catalyst Center Format
        const { compliant, partial, nonCompliant } = this.getComplianceStatus(data.exceptions || []);
        
        // Dashboard Summary Sheet
        // Exceptions = non-compliant + partial (ports that need attention)
        const totalExceptions = partial + nonCompliant;
        const dashboardData = [
          { label: 'Total Devices Analyzed', value: data.total_devices || 0 },
          { label: 'Total Interfaces Scanned', value: data.total_interfaces || 0 },
          { label: 'Compliant Ports', value: compliant },
          { label: 'Partially Compliant', value: partial },
          { label: 'Non-Compliant Ports', value: nonCompliant },
          { label: 'Total Exceptions', value: totalExceptions },
        ];
        
        const dashboardSheet = createDashboardSheet(dashboardData, '📊 CNTRL Exception Report');
        XLSX.utils.book_append_sheet(workbook, dashboardSheet, '📊 Dashboard');
        hasData = true;
        
        // Port Configurations Sheet
        if (data.exceptions && data.exceptions.length > 0) {
          const exceptionsSheet = createGlamorousWorksheet(
            data.exceptions, 
            '🔌 Port Configuration Exceptions',
            DESIGN_SYSTEM.colors.excelPrimary
          );
          if (exceptionsSheet) {
            XLSX.utils.book_append_sheet(workbook, exceptionsSheet, '🔌 Port Configs');
            hasData = true;
          }
        }
        
        // Findings Sheet
        if (data.findings && data.findings.length > 0) {
          const findingsSheet = createGlamorousWorksheet(
            data.findings, 
            '🔍 Analysis Findings',
            DESIGN_SYSTEM.colors.excelSecondary
          );
          if (findingsSheet) {
            XLSX.utils.book_append_sheet(workbook, findingsSheet, '🔍 Findings');
            hasData = true;
          }
        }
        
        // Recommendations Sheet
        if (data.recommendations && data.recommendations.length > 0) {
          const recommendationsSheet = createGlamorousWorksheet(
            data.recommendations, 
            '💡 Recommendations',
            DESIGN_SYSTEM.colors.excelSuccess
          );
          if (recommendationsSheet) {
            XLSX.utils.book_append_sheet(workbook, recommendationsSheet, '💡 Recommendations');
            hasData = true;
          }
        }
        
      } else {
        // ISE Format
        const dashboardData = [
          { label: 'Total Endpoints', value: data.summary?.endpoints || 0 },
          { label: 'Authorization Policies', value: data.summary?.authorization_policies || 0 },
          { label: 'Policy Sets', value: data.summary?.policy_sets || 0 },
          { label: 'System Alarms', value: data.summary?.system_alarms || 0 },
          { label: 'Identity Groups', value: data.summary?.identity_groups || 0 },
          { label: 'Network Devices', value: data.summary?.network_devices || 0 },
          { label: 'Guest Users', value: data.summary?.guest_users || 0 },
          { label: 'Certificates', value: data.summary?.certificates || 0 },
          { label: 'SGT Policies', value: data.summary?.sgt_policies || 0 },
          { label: 'Total Exceptions', value: data.summary?.total || 0 },
        ];
        
        const dashboardSheet = createDashboardSheet(dashboardData, '📊 ISE Analysis Report');
        XLSX.utils.book_append_sheet(workbook, dashboardSheet, '📊 Dashboard');
        hasData = true;
        
        // Data sheets with glamorous styling
        const dataSheets: { data: any[]; name: string; emoji: string; color: string }[] = [
          { data: data.endpoints || [], name: 'Endpoints', emoji: '💻', color: DESIGN_SYSTEM.colors.excelInfo },
          { data: data.policies || [], name: 'Auth Policies', emoji: '🔐', color: DESIGN_SYSTEM.colors.excelSecondary },
          { data: data.policySets || [], name: 'Policy Sets', emoji: '📋', color: DESIGN_SYSTEM.colors.excelWarning },
          { data: data.alarms || [], name: 'System Alarms', emoji: '🚨', color: DESIGN_SYSTEM.colors.excelDanger },
          { data: data.identityGroups || [], name: 'Identity Groups', emoji: '👥', color: DESIGN_SYSTEM.colors.excelInfo },
          { data: data.networkDevices || [], name: 'Network Devices', emoji: '🌐', color: DESIGN_SYSTEM.colors.excelSecondary },
          { data: data.guestUsers || [], name: 'Guest Users', emoji: '🎫', color: DESIGN_SYSTEM.colors.excelWarning },
          { data: data.certificates || [], name: 'Certificates', emoji: '📜', color: DESIGN_SYSTEM.colors.excelSuccess },
          { data: data.sgtPolicies || [], name: 'SGT Policies', emoji: '🏷️', color: DESIGN_SYSTEM.colors.excelPrimary },
        ];
        
        dataSheets.forEach(({ data: arr, name, emoji, color }) => {
          if (arr.length > 0) {
            const sheet = createGlamorousWorksheet(arr, `${emoji} ${name}`, color);
            if (sheet) {
              XLSX.utils.book_append_sheet(workbook, sheet, `${emoji} ${name}`.substring(0, 31));
              hasData = true;
            }
          }
        });
      }

      if (!hasData) {
        this.showNotification('No data to export', 'warning');
        return;
      }

      // Write file with modern naming
      XLSX.writeFile(workbook, `${baseFilename}.xlsx`);
      this.showNotification(
        `✨ Exported glamorous report: ${baseFilename}.xlsx (${workbook.SheetNames.length} sheets)`, 
        'success'
      );
      } catch (error: any) {
        console.error('Excel export error:', error);
        this.showNotification(`Failed to export Excel: ${error?.message || 'Unknown error'}`, 'error');
      }
    }).catch((error) => {
      console.error('Failed to load xlsx library:', error);
      this.showNotification('Failed to load Excel export library', 'error');
    });
  }

  // ═══════════════════════════════════════════════════════════════════════════
  // PDF Export - Glamorous Modern Design with Glassmorphism Theme
  // ═══════════════════════════════════════════════════════════════════════════

  exportAsPdf(filename: string, data: ExportData): void {
    Promise.all([
      import('jspdf'),
      import('jspdf-autotable')
    ]).then(([jsPDFModule]) => {
      const { jsPDF } = jsPDFModule;
      const doc = new jsPDF({
        orientation: 'landscape',
        unit: 'mm',
        format: 'a4'
      });

      const isCatalystFormat = data.exceptions !== undefined;
      const baseFilename = filename || (isCatalystFormat 
        ? `port-configuration-exceptions-${new Date().toISOString().split('T')[0]}` 
        : `ise-exceptions-${new Date().toISOString().split('T')[0]}`);
      
      const pageWidth = doc.internal.pageSize.getWidth();
      const pageHeight = doc.internal.pageSize.getHeight();
      const margin: number = 15;
      const contentWidth = pageWidth - (margin * 2);
      let yPos = margin;

      // Color definitions
      const colors = {
        dark: [15, 23, 42] as [number, number, number],
        darkAlt: [30, 41, 59] as [number, number, number],
        cyan: [0, 229, 255] as [number, number, number],
        violet: [139, 92, 246] as [number, number, number],
        success: [34, 197, 94] as [number, number, number],
        warning: [245, 158, 11] as [number, number, number],
        danger: [239, 68, 68] as [number, number, number],
        info: [59, 130, 246] as [number, number, number],
        gray: [100, 116, 139] as [number, number, number],
        lightGray: [248, 250, 252] as [number, number, number],
      };

      // ─────────────────────────────────────────────────────────────────────
      // Helper: Draw Header
      // ─────────────────────────────────────────────────────────────────────

      const drawHeader = (isFirstPage: boolean = false): number => {
        // Dark background
        doc.setFillColor(15, 23, 42);
        doc.rect(0, 0, pageWidth, 38, 'F');
        
        // Cyan accent line
        doc.setFillColor(0, 229, 255);
        doc.rect(0, 36, pageWidth, 2, 'F');
        
        // Violet corner accent
        doc.setFillColor(139, 92, 246);
        doc.rect(pageWidth - 60, 0, 60, 3, 'F');
        
        // CNTRL branding
        doc.setFont('helvetica', 'bold');
        doc.setFontSize(16);
        doc.setTextColor(0, 229, 255);
        doc.text('CNTRL', margin, 16);
        
        doc.setFontSize(7);
        doc.setFont('helvetica', 'normal');
        doc.setTextColor(150, 150, 150);
        doc.text('NETWORK INTELLIGENCE', margin, 22);
        
        // Title
        const title = isCatalystFormat ? 'Port Configuration Exception Report' : 'ISE Exception Report';
        doc.setFont('helvetica', 'bold');
        doc.setFontSize(20);
        doc.setTextColor(255, 255, 255);
        doc.text(title, margin + 55, 16);
        
        // Subtitle
        doc.setFontSize(10);
        doc.setFont('helvetica', 'normal');
        doc.setTextColor(0, 229, 255);
        doc.text('Network Infrastructure', margin + 55, 24);
        
        // Timestamp on first page
        if (isFirstPage) {
          const dateStr = new Date().toLocaleString('en-US', { 
            year: 'numeric', month: 'short', day: 'numeric',
            hour: '2-digit', minute: '2-digit'
          });
          doc.setFontSize(8);
          doc.setTextColor(180, 180, 180);
          doc.text(`Generated: ${dateStr}`, pageWidth - margin, 14, { align: 'right' });
          
          if (data.metadata?.connection_host) {
            doc.text(`Host: ${data.metadata.connection_host}`, pageWidth - margin, 22, { align: 'right' });
          }
        }
        
        return 46;
      };

      // ─────────────────────────────────────────────────────────────────────
      // Helper: Draw Metric Card (simplified - no roundedRect)
      // ─────────────────────────────────────────────────────────────────────

      const drawCard = (
        x: number, y: number, width: number, height: number,
        label: string, value: number | string, color: [number, number, number]
      ) => {
        // Light background
        const lightBg: [number, number, number] = [
          Math.min(255, color[0] + 200),
          Math.min(255, color[1] + 200),
          Math.min(255, color[2] + 200)
        ];
        doc.setFillColor(...lightBg);
        doc.rect(x, y, width, height, 'F');
        
        // Left accent
        doc.setFillColor(...color);
        doc.rect(x, y, 2.5, height, 'F');
        
        // Border
        doc.setDrawColor(...color);
        doc.setLineWidth(0.3);
        doc.rect(x, y, width, height, 'S');
        
        // Value
        doc.setFont('helvetica', 'bold');
        doc.setFontSize(18);
        doc.setTextColor(...color);
        doc.text(String(value), x + width / 2, y + 12, { align: 'center' });
        
        // Label
        doc.setFont('helvetica', 'normal');
        doc.setFontSize(7);
        doc.setTextColor(80, 80, 80);
        doc.text(label, x + width / 2, y + height - 4, { align: 'center' });
      };

      // ─────────────────────────────────────────────────────────────────────
      // Helper: Draw Section Title
      // ─────────────────────────────────────────────────────────────────────

      const drawSection = (title: string, color: [number, number, number] = colors.cyan) => {
        doc.setFillColor(248, 250, 252);
        doc.rect(margin, yPos - 2, contentWidth, 9, 'F');
        doc.setFillColor(...color);
        doc.rect(margin, yPos - 2, 3, 9, 'F');
        doc.setFont('helvetica', 'bold');
        doc.setFontSize(11);
        doc.setTextColor(15, 23, 42);
        doc.text(title, margin + 7, yPos + 4);
        yPos += 12;
      };

      // ─────────────────────────────────────────────────────────────────────
      // Helper: Draw Table
      // ─────────────────────────────────────────────────────────────────────

      const drawTable = (
        title: string, 
        tableData: any[], 
        columns: string[], 
        color: [number, number, number] = colors.cyan
      ) => {
        if (!tableData || tableData.length === 0) return;

        // Page break check
        if (yPos > pageHeight - 50) {
          doc.addPage();
          yPos = drawHeader(false);
        }

        drawSection(title, color);

        const rows = tableData.map((row: any) => 
          columns.map(col => {
            const val = row[col];
            if (val === null || val === undefined) return '';
            if (Array.isArray(val)) return val.join(', ');
            if (typeof val === 'object') return JSON.stringify(val);
            return String(val);
          })
        );

        const headers = columns.map(col => this.formatHeaderText(col));

        (doc as any).autoTable({
          startY: yPos,
          head: [headers],
          body: rows,
          theme: 'striped',
          styles: {
            fontSize: 8,
            cellPadding: 2.5,
            overflow: 'linebreak',
          },
          headStyles: { 
            fillColor: color,
            textColor: [255, 255, 255],
            fontStyle: 'bold',
            fontSize: 8,
            halign: 'center',
          },
          bodyStyles: {
            textColor: [30, 41, 59],
          },
          alternateRowStyles: {
            fillColor: [248, 250, 252],
          },
          margin: { left: margin, right: margin },
        });

        yPos = (doc as any).lastAutoTable.finalY + 10;
      };

      // ─────────────────────────────────────────────────────────────────────
      // Helper: Draw Footer
      // ─────────────────────────────────────────────────────────────────────

      const drawFooter = (pageNum: number, totalPages: number) => {
        doc.setFillColor(248, 250, 252);
        doc.rect(0, pageHeight - 12, pageWidth, 12, 'F');
        doc.setDrawColor(0, 229, 255);
        doc.setLineWidth(0.4);
        doc.line(margin, pageHeight - 12, pageWidth - margin, pageHeight - 12);
        
        doc.setFont('helvetica', 'bold');
        doc.setFontSize(7);
        doc.setTextColor(15, 23, 42);
        doc.text('CNTRL', margin, pageHeight - 5);
        
        doc.setFont('helvetica', 'normal');
        doc.setTextColor(100, 116, 139);
        doc.text(` • ${isCatalystFormat ? 'Catalyst Center' : 'ISE'} Report`, margin + 12, pageHeight - 5);
        doc.text('Network Infrastructure', pageWidth / 2, pageHeight - 5, { align: 'center' });
        doc.text(`Page ${pageNum} of ${totalPages}`, pageWidth - margin, pageHeight - 5, { align: 'right' });
      };

      // ═══════════════════════════════════════════════════════════════════════
      // Build Document
      // ═══════════════════════════════════════════════════════════════════════

      yPos = drawHeader(true);

      // Executive Summary Cards
      if (isCatalystFormat) {
        const { compliant, partial, nonCompliant } = this.getComplianceStatus(data.exceptions || []);
        // Exceptions = non-compliant + partial (ports that need attention)
        const totalExceptions = partial + nonCompliant;
        
        drawSection('Executive Summary', colors.cyan);
        
        const metrics = [
          { label: 'Total Devices', value: data.total_devices || 0, color: colors.info },
          { label: 'Total Interfaces', value: data.total_interfaces || 0, color: colors.violet },
          { label: 'Compliant', value: compliant, color: colors.success },
          { label: 'Partial', value: partial, color: colors.warning },
          { label: 'Non-Compliant', value: nonCompliant, color: colors.danger },
          { label: 'Exceptions', value: totalExceptions, color: colors.cyan },
        ];
        
        const cardW = (contentWidth - (metrics.length - 1) * 3) / metrics.length;
        let cardX = margin;
        
        metrics.forEach(m => {
          drawCard(cardX, yPos, cardW, 24, m.label, m.value, m.color);
          cardX += cardW + 3;
        });
        
        yPos += 32;

        // Tables - Only show actual exceptions (non-compliant + partial)
        const actualExceptions = (data.exceptions || []).filter((port: any) => {
          const category = port.category || port.compliance_status || '';
          return category === 'non_compliant' || 
                 category === 'non-compliant' || 
                 category === 'partial_compliant' || 
                 category === 'partial-compliant' || 
                 category === 'partial';
        });
        
        if (actualExceptions.length > 0) {
          drawTable('Port Configuration Exceptions', actualExceptions,
            ['device_hostname', 'interface_name', 'building', 'floor', 'command_percentage', 'notes'],
            colors.cyan);
        }
        if (data.findings?.length) {
          drawTable('Analysis Findings', data.findings,
            ['title', 'severity', 'category', 'details'],
            colors.violet);
        }
        if (data.recommendations?.length) {
          drawTable('Recommendations', data.recommendations,
            ['priority', 'category', 'action'],
            colors.success);
        }
        
      } else {
        // ISE Format
        if (data.summary) {
          drawSection('Executive Summary', colors.cyan);
          
          const metrics = [
            { label: 'Endpoints', value: data.summary.endpoints || 0, color: colors.info },
            { label: 'Auth Policies', value: data.summary.authorization_policies || 0, color: colors.violet },
            { label: 'Policy Sets', value: data.summary.policy_sets || 0, color: colors.warning },
            { label: 'Alarms', value: data.summary.system_alarms || 0, color: colors.danger },
            { label: 'Devices', value: data.summary.network_devices || 0, color: colors.info },
            { label: 'Total', value: data.summary.total || 0, color: colors.cyan },
          ];
          
          const cardW = (contentWidth - (metrics.length - 1) * 3) / metrics.length;
          let cardX = margin;
          
          metrics.forEach(m => {
            drawCard(cardX, yPos, cardW, 24, m.label, m.value, m.color);
            cardX += cardW + 3;
          });
          
          yPos += 32;
        }

        // ISE Tables
        if (data.endpoints?.length) {
          drawTable('Endpoints', data.endpoints,
            ['name', 'mac_address', 'static_group_assignment', 'profiling_policy'],
            colors.info);
        }
        if (data.policies?.length) {
          drawTable('Authorization Policies', data.policies,
            ['name', 'status', 'condition', 'profile'],
            colors.violet);
        }
        if (data.policySets?.length) {
          drawTable('Policy Sets', data.policySets,
            ['name', 'service_name', 'state'],
            colors.warning);
        }
        if (data.alarms?.length) {
          drawTable('System Alarms', data.alarms,
            ['severity', 'message', 'category', 'timestamp'],
            colors.danger);
        }
        if (data.networkDevices?.length) {
          drawTable('Network Devices', data.networkDevices,
            ['name', 'ip_address', 'profileName'],
            colors.info);
        }
      }

      // Metadata
      if (data.metadata) {
        if (yPos > pageHeight - 50) {
          doc.addPage();
          yPos = drawHeader(false);
        }
        
        drawSection('Report Metadata', colors.gray);
        
        const metaRows = [
          ['Generated At', data.metadata.generated_at || new Date().toISOString()],
          ['Version', data.metadata.catalyst_center_version || data.metadata.ise_version || 'N/A'],
          ['Host', data.metadata.connection_host || 'N/A'],
          ['Duration', data.metadata.collection_duration_ms ? `${(data.metadata.collection_duration_ms / 1000).toFixed(2)}s` : 'N/A'],
        ];

        (doc as any).autoTable({
          startY: yPos,
          head: [['Property', 'Value']],
          body: metaRows,
          theme: 'striped',
          styles: { fontSize: 8, cellPadding: 3 },
          headStyles: { fillColor: colors.gray, textColor: [255, 255, 255], fontStyle: 'bold' },
          margin: { left: margin, right: margin },
          tableWidth: 120
        });
      }

      // Apply footers
      const totalPages = doc.getNumberOfPages();
      for (let i = 1; i <= totalPages; i++) {
        doc.setPage(i);
        drawFooter(i, totalPages);
      }

      doc.save(`${baseFilename}.pdf`);
      this.showNotification(`Exported PDF: ${baseFilename}.pdf`, 'success');
      
    }).catch((error) => {
      console.error('PDF export error:', error);
      this.showNotification('Failed to export PDF', 'error');
    });
  }

  // ═══════════════════════════════════════════════════════════════════════════
  // JSON Export
  // ═══════════════════════════════════════════════════════════════════════════

  exportAsJson(filename: string, data: any, options?: { pretty?: boolean }): void {
    const exportData = {
      ...data,
      metadata: {
        ...data.metadata,
        generated_at: new Date().toISOString(),
        export_version: '2.0.0',
      },
    };

    const json = options?.pretty !== false 
      ? JSON.stringify(exportData, null, 2)
      : JSON.stringify(exportData);
    
    const finalFilename = `${filename}.json`;
    this.downloadFile(json, finalFilename, 'application/json');
    this.showNotification(`Exported: ${finalFilename}`, 'success');
  }

  // ═══════════════════════════════════════════════════════════════════════════
  // Unified Export Method
  // ═══════════════════════════════════════════════════════════════════════════

  async export(
    format: 'json' | 'csv' | 'pdf' | 'xlsx',
    filename: string,
    data: any,
    options?: { includeHistory?: boolean; includeAlerts?: boolean; includeMetadata?: boolean }
  ): Promise<void> {
    switch (format) {
      case 'json':
        this.exportAsJson(filename, data, { pretty: true });
        break;
      case 'csv':
        this.exportAsCsv(filename, data);
        break;
      case 'xlsx':
        await this.exportAsXlsx(filename, data);
        break;
      case 'pdf':
        await this.exportAsPdf(filename, data);
        break;
      default:
        this.showNotification(`Unsupported format: ${format}`, 'error');
    }
  }

  // ═══════════════════════════════════════════════════════════════════════════
  // File Download Utility
  // ═══════════════════════════════════════════════════════════════════════════

  private downloadFile(content: string, filename: string, mimeType: string): void {
    const blob = new Blob([content], { type: mimeType });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = filename;
    document.body.appendChild(a);
    a.click();
    document.body.removeChild(a);
    URL.revokeObjectURL(url);
  }
}

// ═══════════════════════════════════════════════════════════════════════════════
// Export Singleton Instance
// ═══════════════════════════════════════════════════════════════════════════════

export const exportService = new ExportService();
