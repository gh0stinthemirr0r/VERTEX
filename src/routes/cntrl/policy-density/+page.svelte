<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import { apiCall, isTauri } from '$lib/api/client';
  import { listenToEvent } from '$lib/api/websocket';
  import { 
    BarChart3, 
    RefreshCw, 
    TrendingUp, 
    AlertTriangle,
    CheckCircle,
    Activity,
    Shield,
    Download,
    FileText,
    Info
  } from 'lucide-svelte';
  import { activeConnection, connectionService } from '$lib/stores/connections';
  import { notificationService } from '$lib/stores/notifications';
  import { getConnectionErrorMessage } from '$lib/utils/error-messages';

  interface PolicyDensityResult {
    device_group: string;
    total_rules: number;
    object_reuse_ratio: number;
    unused_ratio: number;
    overlap_density: number;
    complexity_index: number;
    security_debt_score: number;
    generated_at: string;
  }

  interface PolicyDensitySummary {
    results: PolicyDensityResult[];
    generated_at: string;
  }

  let loading = false;
  let densityData: PolicyDensitySummary | null = null;
  let progress = '';
  let progressPct = 0;
  let error: string | null = null;
  
  // Reactive statement to log progress changes for debugging
  $: if (progress || progressPct > 0) {
    console.log('[density] Progress state changed:', { progress, progressPct });
  }

  let unsubscribeProgress: (() => void) | null = null;

  onMount(async () => {
    // Load active connection
    await connectionService.ensurePrimaryPanorama();
    
    // Listen for progress events (works in both Tauri and web mode)
    console.log('[density] Setting up progress listener...');
    
    // Ensure WebSocket is connected before registering listener
    if (!isTauri()) {
      const { wsManager } = await import('$lib/api/websocket');
      try {
        await wsManager.ensureConnected();
        console.log('[density] WebSocket connected for listener');
      } catch (err) {
        console.warn('[density] WebSocket connection failed during listener init:', err);
      }
    }
    
    unsubscribeProgress = listenToEvent('density_progress', (payload: any) => {
      console.log('[density] Progress event received:', payload);
      if (payload && typeof payload === 'object') {
        progress = payload.step || '';
        progressPct = payload.pct || 0;
        console.log('[density] Updated progress:', { progress, progressPct });
      } else {
        console.warn('[density] Invalid payload format:', payload);
      }
    });
  });

  onDestroy(() => {
    if (unsubscribeProgress) {
      unsubscribeProgress();
    }
  });

  async function computeDensity() {
    // Ensure connection is loaded first
    if (!$activeConnection) {
      console.log('[PolicyDensity] No active connection, ensuring Primary Panorama connection...');
      const connId = await connectionService.ensurePrimaryPanorama();
      if (!connId) {
        const errorMsg = getConnectionErrorMessage('pa_cntrl');
        error = `${errorMsg.title}. ${errorMsg.message}`;
        return;
      }
    }

    loading = true;
    error = null;
    progress = 'Initializing analysis...';
    progressPct = 0;
    
    console.log('[PolicyDensity] Starting density computation...');

    // Ensure WebSocket is connected before making API call
    try {
      const { wsManager } = await import('$lib/api/websocket');
      console.log('[PolicyDensity] Ensuring WebSocket connection...');
      await wsManager.ensureConnected();
      console.log('[PolicyDensity] WebSocket connection ready');
    } catch (err) {
      console.warn('[PolicyDensity] WebSocket connection failed, continuing anyway:', err);
    }

    try {
      // Use direct REST API call for consistency
      const { apiClient } = await import('$lib/api/client');
      const summary = await apiClient.post<PolicyDensitySummary>('/api/policy/density', {});
      densityData = summary;
      progress = 'Complete';
      progressPct = 100;
    } catch (err: any) {
      error = err?.message || err?.toString() || 'Failed to compute policy density';
      console.error('[PolicyDensity] Error computing policy density:', err);
    } finally {
      loading = false;
    }
  }

  // Color coding functions for security debt score
  function getDebtColor(score: number): string {
    if (score >= 75) return 'text-red-400';
    if (score >= 50) return 'text-orange-400';
    if (score >= 25) return 'text-yellow-400';
    return 'text-green-400';
  }

  function getDebtBgColor(score: number): string {
    if (score >= 75) return 'bg-red-500/20 border-red-500/50';
    if (score >= 50) return 'bg-orange-500/20 border-orange-500/50';
    if (score >= 25) return 'bg-yellow-500/20 border-yellow-500/50';
    return 'bg-green-500/20 border-green-500/50';
  }

  function getDebtGradient(score: number): string {
    if (score >= 75) return 'from-red-500/30 to-red-600/20';
    if (score >= 50) return 'from-orange-500/30 to-orange-600/20';
    if (score >= 25) return 'from-yellow-500/30 to-yellow-600/20';
    return 'from-green-500/30 to-green-600/20';
  }

  // Color coding for object reuse (higher is better)
  function getReuseColor(ratio: number): string {
    if (ratio >= 0.7) return 'text-green-400';
    if (ratio >= 0.4) return 'text-yellow-400';
    if (ratio >= 0.2) return 'text-orange-400';
    return 'text-red-400';
  }

  function getReuseBgColor(ratio: number): string {
    if (ratio >= 0.7) return 'bg-green-500/10';
    if (ratio >= 0.4) return 'bg-yellow-500/10';
    if (ratio >= 0.2) return 'bg-orange-500/10';
    return 'bg-red-500/10';
  }

  // Color coding for unused ratio (lower is better)
  function getUnusedColor(ratio: number): string {
    if (ratio <= 0.1) return 'text-green-400';
    if (ratio <= 0.2) return 'text-yellow-400';
    if (ratio <= 0.35) return 'text-orange-400';
    return 'text-red-400';
  }

  function getUnusedBgColor(ratio: number): string {
    if (ratio <= 0.1) return 'bg-green-500/10';
    if (ratio <= 0.2) return 'bg-yellow-500/10';
    if (ratio <= 0.35) return 'bg-orange-500/10';
    return 'bg-red-500/10';
  }

  // Color coding for overlap density (lower is better)
  function getOverlapColor(ratio: number): string {
    if (ratio <= 0.05) return 'text-green-400';
    if (ratio <= 0.15) return 'text-yellow-400';
    if (ratio <= 0.3) return 'text-orange-400';
    return 'text-red-400';
  }

  function getOverlapBgColor(ratio: number): string {
    if (ratio <= 0.05) return 'bg-green-500/10';
    if (ratio <= 0.15) return 'bg-yellow-500/10';
    if (ratio <= 0.3) return 'bg-orange-500/10';
    return 'bg-red-500/10';
  }

  // Color coding for complexity index (lower is better, but scale depends on rule count)
  function getComplexityColor(complexity: number, totalRules: number): string {
    // Normalize by rule count: complexity per 100 rules
    const normalized = totalRules > 0 ? (complexity / totalRules) * 100 : 0;
    if (normalized <= 0.5) return 'text-green-400';
    if (normalized <= 1.0) return 'text-yellow-400';
    if (normalized <= 2.0) return 'text-orange-400';
    return 'text-red-400';
  }

  function getComplexityBgColor(complexity: number, totalRules: number): string {
    const normalized = totalRules > 0 ? (complexity / totalRules) * 100 : 0;
    if (normalized <= 0.5) return 'bg-green-500/10';
    if (normalized <= 1.0) return 'bg-yellow-500/10';
    if (normalized <= 2.0) return 'bg-orange-500/10';
    return 'bg-red-500/10';
  }

  function formatNumber(num: number): string {
    if (num >= 1000) return `${(num / 1000).toFixed(1)}K`;
    return num.toFixed(0);
  }

  function formatPercent(num: number): string {
    return `${(num * 100).toFixed(1)}%`;
  }

  // Calculate detailed breakdown for a result
  function getDetailedBreakdown(result: PolicyDensityResult) {
    const totalRules = result.total_rules;
    const objectReuse = result.object_reuse_ratio;
    const unused = result.unused_ratio;
    const overlap = result.overlap_density;
    const complexity = result.complexity_index;
    const debtScore = result.security_debt_score;

    // Calculate derived metrics
    const uniqueObjects = Math.round(totalRules * objectReuse);
    const reusedObjects = totalRules - uniqueObjects;
    const unusedRules = Math.round(totalRules * unused);
    const activeRules = totalRules - unusedRules;
    const overlappingRules = Math.round(totalRules * overlap);
    const normalizedComplexity = totalRules > 0 ? (complexity / totalRules) * 100 : 0;

    // Detailed risk assessment with specific findings
    const riskFactors = [];
    const keyFindings: Array<{ title: string; severity: string; details: string; impact: string }> = [];
    
    if (unused > 0.35) {
      const unusedCount = Math.round(totalRules * unused);
      riskFactors.push({ factor: 'High Unused Rules', severity: 'Critical', impact: `${formatPercent(unused)} of rules are unused` });
      keyFindings.push({
        title: 'High Percentage of Unused Rules',
        severity: 'Critical',
        details: `${unusedCount} out of ${totalRules} rules (${formatPercent(unused)}) have not been hit in the analysis period`,
        impact: `These unused rules increase maintenance overhead, create confusion, and may indicate stale policies that should be reviewed for removal or consolidation`
      });
    }
    
    if (overlap > 0.3) {
      const overlapCount = Math.round(totalRules * overlap);
      riskFactors.push({ factor: 'High Overlap', severity: 'High', impact: `${formatPercent(overlap)} of rules overlap` });
      keyFindings.push({
        title: 'Significant Rule Overlap Detected',
        severity: 'High',
        details: `${overlapCount} rules (${formatPercent(overlap)}) have overlapping conditions that may cause conflicts or shadowing`,
        impact: `Overlapping rules can lead to unpredictable policy behavior, make troubleshooting difficult, and increase the risk of security gaps`
      });
    }
    
    if (objectReuse < 0.2) {
      riskFactors.push({ factor: 'Low Object Reuse', severity: 'Medium', impact: `Only ${formatPercent(objectReuse)} object reuse efficiency` });
      keyFindings.push({
        title: 'Low Object Reuse Efficiency',
        severity: 'Medium',
        details: `Object reuse ratio of ${formatPercent(objectReuse)} indicates high duplication of address/service objects`,
        impact: `Low reuse increases configuration complexity, makes updates more error-prone, and reduces maintainability. Target ratio should be >40%`
      });
    }
    
    if (normalizedComplexity > 2.0) {
      riskFactors.push({ factor: 'High Complexity', severity: 'High', impact: `Complexity index of ${complexity.toFixed(2)} per ${totalRules} rules` });
      keyFindings.push({
        title: 'High Policy Complexity',
        severity: 'High',
        details: `Complexity index of ${complexity.toFixed(2)} indicates complex rule structures with nested conditions`,
        impact: `High complexity makes policies harder to understand, maintain, and audit. Consider simplifying rule logic and reducing nested conditions`
      });
    }
    
    if (debtScore >= 75) {
      riskFactors.push({ factor: 'Critical Debt', severity: 'Critical', impact: `Security debt score of ${debtScore.toFixed(1)}/100` });
      keyFindings.push({
        title: 'Critical Security Debt',
        severity: 'Critical',
        details: `Security debt score of ${debtScore.toFixed(1)}/100 indicates immediate action is required`,
        impact: `This device group requires comprehensive policy review to address accumulated technical debt, reduce risk, and improve maintainability`
      });
    } else if (debtScore >= 50) {
      keyFindings.push({
        title: 'Elevated Security Debt',
        severity: 'High',
        details: `Security debt score of ${debtScore.toFixed(1)}/100 indicates accumulating policy complexity`,
        impact: `Schedule a policy hygiene review within 30 days to prevent further debt accumulation and address existing issues`
      });
    }

    // Add positive findings if metrics are good
    if (unused <= 0.15 && overlap <= 0.15 && objectReuse >= 0.4 && debtScore < 25) {
      keyFindings.push({
        title: 'Excellent Policy Health',
        severity: 'Low',
        details: `All key metrics are within optimal ranges: ${formatPercent(unused)} unused rules, ${formatPercent(overlap)} overlap, ${formatPercent(objectReuse)} object reuse`,
        impact: `Continue current practices and monitor for changes. This device group demonstrates good policy hygiene`
      });
    }

    return {
      totalRules,
      uniqueObjects,
      reusedObjects,
      unusedRules,
      activeRules,
      overlappingRules,
      normalizedComplexity,
      riskFactors,
      keyFindings,
      recommendations: generateRecommendations(result, riskFactors, keyFindings)
    };
  }

  function generateRecommendations(result: PolicyDensityResult, riskFactors: any[], keyFindings: any[]): string[] {
    const recommendations: string[] = [];
    const unusedCount = Math.round(result.total_rules * result.unused_ratio);
    const overlapCount = Math.round(result.total_rules * result.overlap_density);
    
    // Priority-based recommendations with specific actions
    if (result.security_debt_score >= 75) {
      recommendations.push(`🚨 IMMEDIATE ACTION REQUIRED: Schedule emergency policy review session for device group "${result.device_group}". Security debt score of ${result.security_debt_score.toFixed(1)}/100 indicates critical issues requiring immediate attention.`);
    }
    
    if (result.unused_ratio > 0.35) {
      recommendations.push(`📋 Unused Rules Cleanup: Review and remove ${unusedCount} unused rules (${formatPercent(result.unused_ratio)}) from "${result.device_group}". Start with rules that have been inactive for >90 days and verify they're not needed for failover scenarios before removal.`);
    } else if (result.unused_ratio > 0.15) {
      recommendations.push(`📋 Unused Rules Review: ${unusedCount} rules (${formatPercent(result.unused_ratio)}) in "${result.device_group}" show no recent activity. Review quarterly to identify candidates for removal or consolidation.`);
    }
    
    if (result.overlap_density > 0.3) {
      recommendations.push(`🔀 Rule Consolidation: Consolidate ${overlapCount} overlapping rules (${formatPercent(result.overlap_density)}) in "${result.device_group}". Use Policy Browser overlap analysis to identify specific rule pairs and merge redundant conditions while maintaining security posture.`);
    } else if (result.overlap_density > 0.15) {
      recommendations.push(`🔀 Overlap Review: ${overlapCount} rules (${formatPercent(result.overlap_density)}) in "${result.device_group}" have overlapping conditions. Review to ensure intended precedence and consider consolidation opportunities.`);
    }
    
    if (result.object_reuse_ratio < 0.2) {
      const currentReuse = formatPercent(result.object_reuse_ratio);
      recommendations.push(`♻️ Object Consolidation: Increase object reuse in "${result.device_group}" from ${currentReuse} to >40%. Identify duplicate address/service objects using Policy Browser and consolidate them. This will reduce configuration size by approximately ${Math.round((0.4 - result.object_reuse_ratio) * result.total_rules)} object references.`);
    } else if (result.object_reuse_ratio < 0.4) {
      recommendations.push(`♻️ Object Optimization: Object reuse in "${result.device_group}" is ${formatPercent(result.object_reuse_ratio)}. Aim for >40% by consolidating similar objects to improve maintainability.`);
    }
    
    if (result.complexity_index / result.total_rules > 0.02) {
      recommendations.push(`🧩 Complexity Reduction: Simplify rule structure in "${result.device_group}". Complexity index of ${result.complexity_index.toFixed(2)} indicates complex nested conditions. Break down complex rules into simpler, more maintainable components.`);
    }
    
    if (result.security_debt_score >= 50 && result.security_debt_score < 75) {
      recommendations.push(`⏰ Scheduled Review: Plan policy hygiene review for "${result.device_group}" within 30 days. Current security debt score of ${result.security_debt_score.toFixed(1)}/100 indicates accumulating issues that should be addressed proactively.`);
    }
    
    // Positive reinforcement
    if (result.unused_ratio <= 0.15 && result.overlap_density <= 0.15 && result.object_reuse_ratio >= 0.4 && result.security_debt_score < 25) {
      recommendations.push(`✅ Excellent Policy Health: Device group "${result.device_group}" demonstrates optimal policy density metrics. Continue current practices and monitor quarterly for changes.`);
    }
    
    // General maintenance recommendations
    if (recommendations.length === 0) {
      recommendations.push(`✅ Policy density metrics for "${result.device_group}" are within acceptable ranges. Continue monitoring monthly and review quarterly for optimization opportunities.`);
    } else {
      recommendations.push(`📊 Monitoring: Set up quarterly reviews for "${result.device_group}" to track policy density trends and catch issues early.`);
    }
    
    return recommendations;
  }

  function getRiskLevel(score: number): { level: string; color: string; description: string } {
    if (score >= 75) return { level: 'Critical', color: 'red', description: 'Immediate action required' };
    if (score >= 50) return { level: 'High', color: 'orange', description: 'Action needed within 30 days' };
    if (score >= 25) return { level: 'Medium', color: 'yellow', description: 'Monitor and plan remediation' };
    return { level: 'Low', color: 'green', description: 'Within acceptable parameters' };
  }

  // Export functions
  async function exportToXlsx() {
    if (!densityData) {
      notificationService.warning('No Data: Please compute policy density first');
      return;
    }

    try {
      const XLSX = await import('xlsx');
      const workbook = XLSX.utils.book_new();

      // Executive Summary Sheet
      const summaryData = [
        ['Policy Density Analysis - Executive Summary'],
        ['Generated:', new Date(densityData.generated_at).toLocaleString()],
        [''],
        ['Overall Metrics'],
        ['Total Device Groups', densityData.results.length],
        ['Total Rules', densityData.results.reduce((sum, r) => sum + r.total_rules, 0)],
        ['Average Security Debt Score', densityData.results.reduce((sum, r) => sum + r.security_debt_score, 0) / densityData.results.length],
        [''],
        ['Risk Distribution'],
        ['Critical Risk (≥75)', densityData.results.filter(r => r.security_debt_score >= 75).length],
        ['High Risk (50-74)', densityData.results.filter(r => r.security_debt_score >= 50 && r.security_debt_score < 75).length],
        ['Medium Risk (25-49)', densityData.results.filter(r => r.security_debt_score >= 25 && r.security_debt_score < 50).length],
        ['Low Risk (<25)', densityData.results.filter(r => r.security_debt_score < 25).length],
      ];

      const summarySheet = XLSX.utils.aoa_to_sheet(summaryData);
      summarySheet['!cols'] = [{ wch: 30 }, { wch: 20 }];
      XLSX.utils.book_append_sheet(workbook, summarySheet, 'Executive Summary');

      // Detailed Results Sheet
      const detailedData = densityData.results.map(r => {
        const breakdown = getDetailedBreakdown(r);
        const risk = getRiskLevel(r.security_debt_score);
        return {
          'Device Group': r.device_group,
          'Total Rules': r.total_rules,
          'Security Debt Score': r.security_debt_score.toFixed(1),
          'Risk Level': risk.level,
          'Object Reuse Ratio': `${(r.object_reuse_ratio * 100).toFixed(1)}%`,
          'Unique Objects': breakdown.uniqueObjects,
          'Reused Objects': breakdown.reusedObjects,
          'Unused Ratio': `${(r.unused_ratio * 100).toFixed(1)}%`,
          'Unused Rules': breakdown.unusedRules,
          'Active Rules': breakdown.activeRules,
          'Overlap Density': `${(r.overlap_density * 100).toFixed(1)}%`,
          'Overlapping Rules': breakdown.overlappingRules,
          'Complexity Index': r.complexity_index.toFixed(2),
          'Normalized Complexity': `${breakdown.normalizedComplexity.toFixed(2)}%`,
          'Risk Factors': breakdown.riskFactors.length,
          'Top Recommendation': breakdown.recommendations[0] || 'No issues identified'
        };
      });

      const detailedSheet = XLSX.utils.json_to_sheet(detailedData);
      detailedSheet['!cols'] = [
        { wch: 25 }, { wch: 12 }, { wch: 18 }, { wch: 12 }, { wch: 18 }, { wch: 15 },
        { wch: 15 }, { wch: 15 }, { wch: 12 }, { wch: 12 }, { wch: 15 }, { wch: 15 },
        { wch: 15 }, { wch: 20 }, { wch: 12 }, { wch: 50 }
      ];
      XLSX.utils.book_append_sheet(workbook, detailedSheet, 'Detailed Results');

      // Breakdown Analysis Sheet
      const breakdownRows: any[] = [];
      densityData.results.forEach(r => {
        const breakdown = getDetailedBreakdown(r);
        breakdownRows.push({
          'Device Group': r.device_group,
          'Metric': 'Object Reuse Analysis',
          'Value': `${breakdown.uniqueObjects} unique / ${breakdown.reusedObjects} reused`,
          'Interpretation': breakdown.uniqueObjects > breakdown.reusedObjects ? 'Low reuse efficiency' : 'Good reuse efficiency'
        });
        breakdownRows.push({
          'Device Group': r.device_group,
          'Metric': 'Rule Utilization',
          'Value': `${breakdown.activeRules} active / ${breakdown.unusedRules} unused`,
          'Interpretation': breakdown.unusedRules > breakdown.activeRules * 0.5 ? 'High unused rule ratio' : 'Acceptable utilization'
        });
        breakdownRows.push({
          'Device Group': r.device_group,
          'Metric': 'Overlap Analysis',
          'Value': `${breakdown.overlappingRules} overlapping rules`,
          'Interpretation': breakdown.overlappingRules > r.total_rules * 0.3 ? 'Significant overlap detected' : 'Minimal overlap'
        });
        breakdown.riskFactors.forEach((rf: any) => {
          breakdownRows.push({
            'Device Group': r.device_group,
            'Metric': `Risk: ${rf.factor}`,
            'Value': rf.impact,
            'Interpretation': `${rf.severity} severity - requires attention`
          });
        });
      });

      const breakdownSheet = XLSX.utils.json_to_sheet(breakdownRows);
      breakdownSheet['!cols'] = [{ wch: 25 }, { wch: 25 }, { wch: 40 }, { wch: 50 }];
      XLSX.utils.book_append_sheet(workbook, breakdownSheet, 'Breakdown Analysis');

      // Recommendations Sheet
      const recommendations: any[] = [];
      densityData.results.forEach(r => {
        const breakdown = getDetailedBreakdown(r);
        const risk = getRiskLevel(r.security_debt_score);
        breakdown.recommendations.forEach((rec, idx) => {
          recommendations.push({
            'Device Group': r.device_group,
            'Priority': idx === 0 ? 'High' : 'Medium',
            'Risk Level': risk.level,
            'Recommendation': rec,
            'Expected Impact': idx === 0 ? 'High' : 'Medium'
          });
        });
      });

      const recSheet = XLSX.utils.json_to_sheet(recommendations);
      recSheet['!cols'] = [{ wch: 25 }, { wch: 12 }, { wch: 12 }, { wch: 60 }, { wch: 15 }];
      XLSX.utils.book_append_sheet(workbook, recSheet, 'Recommendations');

      // Key Findings Sheet
      const keyFindings: any[] = [];
      densityData.results.forEach(r => {
        const breakdown = getDetailedBreakdown(r);
        const risk = getRiskLevel(r.security_debt_score);
        if (breakdown.keyFindings && breakdown.keyFindings.length > 0) {
          breakdown.keyFindings.forEach((finding: any) => {
            keyFindings.push({
              'Device Group': r.device_group,
              'Finding Title': finding.title,
              'Severity': finding.severity,
              'Details': finding.details,
              'Impact': finding.impact,
              'Risk Level': risk.level,
              'Security Debt Score': r.security_debt_score.toFixed(1)
            });
          });
        }
      });

      if (keyFindings.length > 0) {
        const findingsSheet = XLSX.utils.json_to_sheet(keyFindings);
        findingsSheet['!cols'] = [{ wch: 25 }, { wch: 35 }, { wch: 12 }, { wch: 60 }, { wch: 60 }, { wch: 12 }, { wch: 15 }];
        XLSX.utils.book_append_sheet(workbook, findingsSheet, 'Key Findings');
      }

      const filename = `policy-density-report-${new Date().toISOString().split('T')[0]}.xlsx`;
      XLSX.writeFile(workbook, filename);
      notificationService.success(`Export Complete: Policy Density report exported to ${filename}`);
    } catch (error: any) {
      console.error('Export error:', error);
      notificationService.error(`Export Failed: ${error.message || 'Failed to export report'}`);
    }
  }

  async function exportToPdf() {
    if (!densityData) {
      notificationService.warning('No Data: Please compute policy density first');
      return;
    }

    try {
      const [{ jsPDF }, autoTable] = await Promise.all([
        import('jspdf'),
        import('jspdf-autotable')
      ]);

      const doc = new jsPDF({
        orientation: 'portrait',
        unit: 'mm',
        format: 'a4'
      });

      const pageWidth = doc.internal.pageSize.getWidth();
      const pageHeight = doc.internal.pageSize.getHeight();
      const margin = 15;
      let yPos = margin;

      // Header
      doc.setFillColor(0, 20, 40);
      doc.rect(0, 0, pageWidth, 40, 'F');
      
      doc.setFontSize(24);
      doc.setFont('helvetica', 'bold');
      doc.setTextColor(255, 255, 255);
      doc.text('Policy Density Analysis', pageWidth / 2, 20, { align: 'center' });
      
      doc.setFontSize(12);
      doc.setFont('helvetica', 'normal');
      doc.setTextColor(0, 225, 255);
      doc.text('Executive Summary Report', pageWidth / 2, 28, { align: 'center' });
      
      doc.setFontSize(9);
      doc.setTextColor(200, 200, 200);
      doc.text(`Generated: ${new Date(densityData.generated_at).toLocaleString()}`, pageWidth / 2, 35, { align: 'center' });
      
      yPos = 50;

      // Executive Summary
      doc.setFontSize(16);
      doc.setFont('helvetica', 'bold');
      doc.setTextColor(0, 0, 0);
      doc.text('Executive Summary', margin, yPos);
      yPos += 10;

      const totalRules = densityData.results.reduce((sum, r) => sum + r.total_rules, 0);
      const avgDebt = densityData.results.reduce((sum, r) => sum + r.security_debt_score, 0) / densityData.results.length;
      const criticalCount = densityData.results.filter(r => r.security_debt_score >= 75).length;
      const highCount = densityData.results.filter(r => r.security_debt_score >= 50 && r.security_debt_score < 75).length;

      doc.setFontSize(11);
      doc.setFont('helvetica', 'normal');
      doc.text(`• Total Device Groups Analyzed: ${densityData.results.length}`, margin, yPos);
      yPos += 6;
      doc.text(`• Total Security Rules: ${totalRules.toLocaleString()}`, margin, yPos);
      yPos += 6;
      doc.text(`• Average Security Debt Score: ${avgDebt.toFixed(1)}/100`, margin, yPos);
      yPos += 6;
      doc.text(`• Critical Risk Groups: ${criticalCount}`, margin, yPos);
      yPos += 6;
      doc.text(`• High Risk Groups: ${highCount}`, margin, yPos);
      yPos += 10;

      // Risk Distribution Table
      doc.setFontSize(14);
      doc.setFont('helvetica', 'bold');
      doc.text('Risk Distribution', margin, yPos);
      yPos += 8;

      const riskData = [
        ['Risk Level', 'Device Groups', 'Percentage'],
        ['Critical (≥75)', criticalCount.toString(), `${((criticalCount / densityData.results.length) * 100).toFixed(1)}%`],
        ['High (50-74)', highCount.toString(), `${((highCount / densityData.results.length) * 100).toFixed(1)}%`],
        ['Medium (25-49)', densityData.results.filter(r => r.security_debt_score >= 25 && r.security_debt_score < 50).length.toString(), `${((densityData.results.filter(r => r.security_debt_score >= 25 && r.security_debt_score < 50).length / densityData.results.length) * 100).toFixed(1)}%`],
        ['Low (<25)', densityData.results.filter(r => r.security_debt_score < 25).length.toString(), `${((densityData.results.filter(r => r.security_debt_score < 25).length / densityData.results.length) * 100).toFixed(1)}%`]
      ];

      (doc as any).autoTable({
        startY: yPos,
        head: [riskData[0]],
        body: riskData.slice(1),
        theme: 'striped',
        headStyles: { fillColor: [0, 20, 40], textColor: [255, 255, 255], fontStyle: 'bold' },
        styles: { fontSize: 10 }
      });

      yPos = (doc as any).lastAutoTable.finalY + 10;

      // Top Risk Groups
      if (yPos > pageHeight - 60) {
        doc.addPage();
        yPos = margin;
      }

      doc.setFontSize(14);
      doc.setFont('helvetica', 'bold');
      doc.text('Top Risk Groups', margin, yPos);
      yPos += 8;

      const topRisks = [...densityData.results]
        .sort((a, b) => b.security_debt_score - a.security_debt_score)
        .slice(0, 10)
        .map(r => [
          r.device_group,
          r.total_rules.toString(),
          r.security_debt_score.toFixed(1),
          getRiskLevel(r.security_debt_score).level,
          `${(r.unused_ratio * 100).toFixed(1)}%`,
          `${(r.overlap_density * 100).toFixed(1)}%`
        ]);

      (doc as any).autoTable({
        startY: yPos,
        head: [['Device Group', 'Rules', 'Debt Score', 'Risk', 'Unused %', 'Overlap %']],
        body: topRisks,
        theme: 'striped',
        headStyles: { fillColor: [0, 20, 40], textColor: [255, 255, 255], fontStyle: 'bold' },
        styles: { fontSize: 9 }
      });

      yPos = (doc as any).lastAutoTable.finalY + 10;

      // Key Findings & Recommendations per Device Group
      densityData.results.forEach((result, idx) => {
        const breakdown = getDetailedBreakdown(result);
        
        if (yPos > pageHeight - 100) {
          doc.addPage();
          yPos = margin;
        }

        doc.setFontSize(14);
        doc.setFont('helvetica', 'bold');
        doc.text(`Device Group: ${result.device_group}`, margin, yPos);
        yPos += 8;

        // Key Findings
        if (breakdown.keyFindings && breakdown.keyFindings.length > 0) {
          doc.setFontSize(12);
          doc.setFont('helvetica', 'bold');
          doc.text('Key Findings', margin, yPos);
          yPos += 6;

          doc.setFontSize(10);
          doc.setFont('helvetica', 'normal');
          
          breakdown.keyFindings.forEach((finding: any) => {
            if (yPos > pageHeight - 40) {
              doc.addPage();
              yPos = margin;
            }
            
            // Finding title with severity
            doc.setFont('helvetica', 'bold');
            const titleColor = finding.severity === 'Critical' ? [200, 0, 0] :
                              finding.severity === 'High' ? [255, 140, 0] :
                              finding.severity === 'Medium' ? [255, 200, 0] : [0, 150, 0];
            doc.setTextColor(titleColor[0], titleColor[1], titleColor[2]);
            const titleLines = doc.splitTextToSize(`${finding.title} [${finding.severity}]`, pageWidth - (margin * 2));
            doc.text(titleLines, margin, yPos);
            yPos += titleLines.length * 5 + 2;
            
            // Finding details
            doc.setFont('helvetica', 'normal');
            doc.setTextColor(100, 100, 100);
            const detailLines = doc.splitTextToSize(`Details: ${finding.details}`, pageWidth - (margin * 2));
            doc.text(detailLines, margin + 5, yPos);
            yPos += detailLines.length * 5 + 2;
            
            // Impact
            doc.setFont('helvetica', 'italic');
            const impactLines = doc.splitTextToSize(`Impact: ${finding.impact}`, pageWidth - (margin * 2));
            doc.text(impactLines, margin + 5, yPos);
            yPos += impactLines.length * 5 + 4;
            
            doc.setTextColor(0, 0, 0);
          });
        }

        // Recommendations
        if (breakdown.recommendations && breakdown.recommendations.length > 0) {
          if (yPos > pageHeight - 60) {
            doc.addPage();
            yPos = margin;
          }
          
          doc.setFontSize(12);
          doc.setFont('helvetica', 'bold');
          doc.text('Recommendations', margin, yPos);
          yPos += 6;

          doc.setFontSize(10);
          doc.setFont('helvetica', 'normal');
          
          breakdown.recommendations.forEach((rec: string) => {
            if (yPos > pageHeight - 20) {
              doc.addPage();
              yPos = margin;
            }
            // Remove emoji and special characters, use plain text
            const cleanRec = rec.replace(/[\u{1F300}-\u{1F9FF}]/gu, '').replace(/[^\x20-\x7E\n\r]/g, ' ').trim();
            const lines = doc.splitTextToSize(`• ${cleanRec}`, pageWidth - (margin * 2));
            doc.text(lines, margin, yPos);
            yPos += lines.length * 5 + 2;
          });
        }
        
        yPos += 10; // Space between device groups
      });

      // Footer
      const totalPages = doc.internal.pages.length - 1;
      for (let i = 1; i <= totalPages; i++) {
        doc.setPage(i);
        doc.setFontSize(8);
        doc.setTextColor(128, 128, 128);
        doc.text(`Page ${i} of ${totalPages}`, pageWidth / 2, pageHeight - 10, { align: 'center' });
        doc.text('CNTRL - Policy Density Analysis', margin, pageHeight - 10);
      }

      const filename = `policy-density-report-${new Date().toISOString().split('T')[0]}.pdf`;
      doc.save(filename);
      notificationService.success(`Export Complete: Policy Density report exported to ${filename}`);
    } catch (error: any) {
      console.error('PDF export error:', error);
      notificationService.error(`Export Failed: ${error.message || 'Failed to export PDF'}`);
    }
  }
</script>

<div class="h-full flex flex-col bg-ghost-bg">
  <!-- Header -->
  <div class="flex-shrink-0 p-6 border-b border-ghost-border bg-ghost-surface/30">
    <div class="flex items-center justify-between">
      <div>
        <h1 class="text-2xl font-bold text-ghost-text flex items-center gap-3">
          <BarChart3 class="w-8 h-8 text-neon-cyan" />
          Policy Density & Risk Scoring
        </h1>
        <p class="text-ghost-muted mt-2">Complexity index and security debt analysis by device group</p>
      </div>
      <div class="flex items-center gap-3">
        {#if densityData}
          <button
            on:click={exportToXlsx}
            disabled={!densityData}
            class="px-4 py-2 bg-green-500/20 hover:bg-green-500/30 border border-green-500/50 rounded-lg text-green-500 font-medium transition-colors disabled:opacity-50 disabled:cursor-not-allowed flex items-center gap-2"
            title="Export to Excel"
          >
            <Download class="w-4 h-4" />
            Excel
          </button>
          <button
            on:click={exportToPdf}
            disabled={!densityData}
            class="px-4 py-2 bg-green-500/20 hover:bg-green-500/30 border border-green-500/50 rounded-lg text-green-500 font-medium transition-colors disabled:opacity-50 disabled:cursor-not-allowed flex items-center gap-2"
            title="Export to PDF"
          >
            <FileText class="w-4 h-4" />
            PDF
          </button>
        {/if}
        <button
          on:click={computeDensity}
          disabled={loading || !$activeConnection}
          class="px-6 py-3 bg-neon-cyan/20 hover:bg-neon-cyan/30 border border-neon-cyan/50 rounded-lg text-neon-cyan font-medium transition-colors disabled:opacity-50 disabled:cursor-not-allowed flex items-center gap-2"
        >
          <RefreshCw class="w-5 h-5 {loading ? 'animate-spin' : ''}" />
          {loading ? 'Computing...' : 'Compute Density'}
        </button>
      </div>
    </div>
  </div>

  <!-- Progress Bar -->
  {#if loading}
    <div class="glass-card p-6">
      <div class="flex items-center justify-between mb-4">
        <div>
          <h3 class="text-lg font-medium text-ghost-text">Computing Policy Density</h3>
          <p class="text-sm text-ghost-muted">
            Loading analysis, please wait...
          </p>
        </div>
      </div>
      <div class="w-full bg-ghost-surface rounded-full h-2 overflow-hidden">
        <div 
          class="bg-neon-cyan h-2 rounded-full transition-all duration-300 animate-pulse"
          style="width: 100%"
        ></div>
      </div>
    </div>
  {/if}

  <!-- Error Message -->
  {#if error}
    <div class="flex-shrink-0 p-4 mx-6 mt-4 bg-red-500/20 border border-red-500/30 rounded-lg">
      <p class="text-red-400 font-semibold">Error: {error}</p>
    </div>
  {/if}

  <!-- Content -->
  <div class="flex-1 overflow-y-auto p-6">
    {#if !densityData && !loading}
      <div class="flex flex-col items-center justify-center h-full text-center">
        <BarChart3 class="w-24 h-24 text-ghost-muted mb-6" />
        <h2 class="text-xl font-semibold text-ghost-text mb-2">No Data Available</h2>
        <p class="text-ghost-muted mb-6">Click "Compute Density" to analyze policy complexity</p>
      </div>
    {:else if densityData}
      <!-- Scoreboard Dashboard -->
      <div class="space-y-6">
        <!-- Summary Cards -->
        <div class="grid grid-cols-1 md:grid-cols-4 gap-4">
          <div class="bg-ghost-surface/50 border border-ghost-border rounded-lg p-4">
            <div class="flex items-center justify-between mb-2">
              <span class="text-sm text-ghost-muted">Total Device Groups</span>
              <Activity class="w-5 h-5 text-ghost-muted" />
            </div>
            <p class="text-3xl font-bold text-ghost-text">{densityData.results.length}</p>
          </div>
          <div class="bg-ghost-surface/50 border border-ghost-border rounded-lg p-4">
            <div class="flex items-center justify-between mb-2">
              <span class="text-sm text-ghost-muted">Total Rules</span>
              <Shield class="w-5 h-5 text-ghost-muted" />
            </div>
            <p class="text-3xl font-bold text-ghost-text">
              {densityData.results.reduce((sum, r) => sum + r.total_rules, 0).toLocaleString()}
            </p>
          </div>
          {#if densityData.results.length > 0}
            {@const avgComplexity = densityData.results.reduce((sum, r) => sum + r.complexity_index, 0) / densityData.results.length}
            {@const avgRules = densityData.results.reduce((sum, r) => sum + r.total_rules, 0) / densityData.results.length}
            {@const avgDebt = densityData.results.reduce((sum, r) => sum + r.security_debt_score, 0) / densityData.results.length}
            
            <div class="bg-ghost-surface/50 border border-ghost-border rounded-lg p-4">
              <div class="flex items-center justify-between mb-2">
                <span class="text-sm text-ghost-muted">Avg Complexity</span>
                <TrendingUp class="w-5 h-5 text-ghost-muted" />
              </div>
              <p class="text-3xl font-bold {getComplexityColor(avgComplexity, avgRules)}">
                {avgComplexity.toFixed(2)}
              </p>
              <p class="text-xs text-ghost-muted mt-1">per {Math.round(avgRules)} rules avg</p>
            </div>
            <div class="bg-ghost-surface/50 border border-ghost-border rounded-lg p-4">
              <div class="flex items-center justify-between mb-2">
                <span class="text-sm text-ghost-muted">Avg Debt Score</span>
                <AlertTriangle class="w-5 h-5 text-ghost-muted" />
              </div>
              <p class="text-3xl font-bold {getDebtColor(avgDebt)}">
                {avgDebt.toFixed(1)}
              </p>
              <div class="w-full bg-ghost-surface/30 rounded-full h-2 mt-2 overflow-hidden">
                <div 
                  class="h-full bg-gradient-to-r {getDebtGradient(avgDebt)} transition-all duration-300"
                  style="width: {avgDebt}%"
                ></div>
              </div>
            </div>
          {:else}
            <div class="bg-ghost-surface/50 border border-ghost-border rounded-lg p-4">
              <div class="flex items-center justify-between mb-2">
                <span class="text-sm text-ghost-muted">Avg Complexity</span>
                <TrendingUp class="w-5 h-5 text-ghost-muted" />
              </div>
              <p class="text-3xl font-bold text-ghost-text">0</p>
            </div>
            <div class="bg-ghost-surface/50 border border-ghost-border rounded-lg p-4">
              <div class="flex items-center justify-between mb-2">
                <span class="text-sm text-ghost-muted">Avg Debt Score</span>
                <AlertTriangle class="w-5 h-5 text-ghost-muted" />
              </div>
              <p class="text-3xl font-bold text-ghost-text">0</p>
            </div>
          {/if}
        </div>

        <!-- Ranked Scoreboard -->
        <div class="bg-ghost-surface/50 border border-ghost-border rounded-lg overflow-hidden">
          <div class="p-6 border-b border-ghost-border">
            <h2 class="text-xl font-bold text-ghost-text flex items-center gap-2">
              <TrendingUp class="w-6 h-6 text-neon-cyan" />
              Security Debt Ranking
            </h2>
            <p class="text-sm text-ghost-muted mt-1">Ranked by security debt score (highest = most debt)</p>
          </div>
          
          <div class="divide-y divide-ghost-border">
            {#each densityData.results as result, index}
              {@const rank = index + 1}
              {@const gradientClass = getDebtGradient(result.security_debt_score)}
              {@const bgClass = getDebtBgColor(result.security_debt_score)}
              {@const textClass = getDebtColor(result.security_debt_score)}
              
              {@const breakdown = getDetailedBreakdown(result)}
              {@const risk = getRiskLevel(result.security_debt_score)}
              
              <div class="p-6 hover:bg-ghost-surface/30 transition-colors relative overflow-hidden">
                <!-- Gradient Background -->
                <div class="absolute inset-0 bg-gradient-to-r {gradientClass} opacity-50 -z-10"></div>
                
                <div class="flex items-center gap-6">
                  <!-- Rank Badge -->
                  <div class="flex-shrink-0 w-16 h-16 rounded-full {bgClass} border-2 flex items-center justify-center">
                    <span class="text-2xl font-bold {textClass}">#{rank}</span>
                  </div>
                  
                  <!-- Device Group Name -->
                  <div class="flex-1 min-w-0">
                    <div class="flex items-center gap-2">
                      <h3 class="text-lg font-semibold text-ghost-text truncate">{result.device_group}</h3>
                      <span class="px-2 py-0.5 text-xs font-medium rounded {risk.level === 'Critical' ? 'bg-red-500/20 text-red-400' : risk.level === 'High' ? 'bg-orange-500/20 text-orange-400' : risk.level === 'Medium' ? 'bg-yellow-500/20 text-yellow-400' : 'bg-green-500/20 text-green-400'}">
                        {risk.level} Risk
                      </span>
                    </div>
                    <p class="text-sm text-ghost-muted mt-1">
                      {result.total_rules.toLocaleString()} rules • {risk.description}
                    </p>
                  </div>
                  
                  <!-- Metrics Grid -->
                  <div class="grid grid-cols-2 md:grid-cols-4 gap-4 flex-1">
                    <!-- Object Reuse -->
                    <div class="text-center p-3 rounded-lg {getReuseBgColor(result.object_reuse_ratio)}">
                      <p class="text-xs text-ghost-muted mb-1">Object Reuse</p>
                      <p class="text-lg font-semibold {getReuseColor(result.object_reuse_ratio)}">
                        {formatPercent(result.object_reuse_ratio)}
                      </p>
                      <div class="w-full bg-ghost-surface/30 rounded-full h-1.5 mt-2 overflow-hidden">
                        <div 
                          class="h-full bg-gradient-to-r from-green-500 to-green-400 transition-all duration-300"
                          style="width: {result.object_reuse_ratio * 100}%"
                        ></div>
                      </div>
                    </div>
                    
                    <!-- Unused Ratio -->
                    <div class="text-center p-3 rounded-lg {getUnusedBgColor(result.unused_ratio)}">
                      <p class="text-xs text-ghost-muted mb-1">Unused Ratio</p>
                      <p class="text-lg font-semibold {getUnusedColor(result.unused_ratio)}">
                        {formatPercent(result.unused_ratio)}
                      </p>
                      <div class="w-full bg-ghost-surface/30 rounded-full h-1.5 mt-2 overflow-hidden">
                        <div 
                          class="h-full bg-gradient-to-r from-red-500 to-orange-400 transition-all duration-300"
                          style="width: {result.unused_ratio * 100}%"
                        ></div>
                      </div>
                    </div>
                    
                    <!-- Overlap Density -->
                    <div class="text-center p-3 rounded-lg {getOverlapBgColor(result.overlap_density)}">
                      <p class="text-xs text-ghost-muted mb-1">Overlap Density</p>
                      <p class="text-lg font-semibold {getOverlapColor(result.overlap_density)}">
                        {formatPercent(result.overlap_density)}
                      </p>
                      <div class="w-full bg-ghost-surface/30 rounded-full h-1.5 mt-2 overflow-hidden">
                        <div 
                          class="h-full bg-gradient-to-r from-red-500 to-yellow-400 transition-all duration-300"
                          style="width: {Math.min(result.overlap_density * 100, 100)}%"
                        ></div>
                      </div>
                    </div>
                    
                    <!-- Complexity Index -->
                    <div class="text-center p-3 rounded-lg {getComplexityBgColor(result.complexity_index, result.total_rules)}">
                      <p class="text-xs text-ghost-muted mb-1">Complexity Index</p>
                      <p class="text-lg font-semibold {getComplexityColor(result.complexity_index, result.total_rules)}">
                        {result.complexity_index.toFixed(2)}
                      </p>
                      <div class="w-full bg-ghost-surface/30 rounded-full h-1.5 mt-2 overflow-hidden">
                        <div 
                          class="h-full bg-gradient-to-r from-purple-500 to-pink-400 transition-all duration-300"
                          style="width: {Math.min((result.complexity_index / Math.max(result.total_rules / 10, 1)) * 10, 100)}%"
                        ></div>
                      </div>
                    </div>
                  </div>
                  
                  <!-- Debt Score -->
                  <div class="flex-shrink-0 text-right">
                    <p class="text-xs text-ghost-muted mb-1">Security Debt</p>
                    <div class="flex items-center gap-2">
                      <div class="w-32 bg-ghost-surface/50 rounded-full h-3 overflow-hidden">
                        <div 
                          class="h-full bg-gradient-to-r {gradientClass} transition-all duration-300"
                          style="width: {result.security_debt_score}%"
                        ></div>
                      </div>
                      <span class="text-2xl font-bold {textClass} w-16 text-right">
                        {result.security_debt_score.toFixed(1)}
                      </span>
                    </div>
                  </div>
                </div>
                
                <!-- Detailed Breakdown (Expandable) -->
                <div class="mt-4 pt-4 border-t border-ghost-border/50">
                  <div class="grid grid-cols-1 md:grid-cols-2 gap-4 text-sm">
                    <!-- Object Reuse Breakdown -->
                    <div class="glass-card p-4">
                      <div class="flex items-center gap-2 mb-2">
                        <Activity class="w-4 h-4 text-neon-cyan" />
                        <h4 class="font-semibold text-ghost-text">Object Reuse Analysis</h4>
                      </div>
                      <div class="space-y-1 text-ghost-muted">
                        <p>• Unique Objects: <span class="text-ghost-text font-medium">{breakdown.uniqueObjects}</span></p>
                        <p>• Reused Objects: <span class="text-ghost-text font-medium">{breakdown.reusedObjects}</span></p>
                        <p>• Efficiency: <span class="text-ghost-text font-medium {getReuseColor(result.object_reuse_ratio)}">{formatPercent(result.object_reuse_ratio)}</span></p>
                        <p class="text-xs mt-2 italic">
                          {result.object_reuse_ratio >= 0.7 
                            ? 'Excellent object reuse indicates efficient policy design' 
                            : result.object_reuse_ratio >= 0.4 
                            ? 'Moderate reuse - consider consolidating duplicate objects'
                            : 'Low reuse suggests duplicate object definitions that could be consolidated'}
                        </p>
                      </div>
                    </div>
                    
                    <!-- Rule Utilization Breakdown -->
                    <div class="glass-card p-4">
                      <div class="flex items-center gap-2 mb-2">
                        <Shield class="w-4 h-4 text-neon-green" />
                        <h4 class="font-semibold text-ghost-text">Rule Utilization</h4>
                      </div>
                      <div class="space-y-1 text-ghost-muted">
                        <p>• Active Rules: <span class="text-ghost-text font-medium">{breakdown.activeRules}</span></p>
                        <p>• Unused Rules: <span class="text-ghost-text font-medium {getUnusedColor(result.unused_ratio)}">{breakdown.unusedRules}</span></p>
                        <p>• Utilization: <span class="text-ghost-text font-medium">{formatPercent(1 - result.unused_ratio)}</span></p>
                        <p class="text-xs mt-2 italic">
                          {result.unused_ratio <= 0.1 
                            ? 'Excellent rule utilization with minimal unused rules' 
                            : result.unused_ratio <= 0.2 
                            ? 'Good utilization - consider reviewing unused rules periodically'
                            : result.unused_ratio <= 0.35
                            ? 'Moderate unused ratio - cleanup recommended to reduce maintenance overhead'
                            : 'High unused ratio - significant cleanup opportunity exists'}
                        </p>
                      </div>
                    </div>
                    
                    <!-- Overlap Analysis -->
                    <div class="glass-card p-4">
                      <div class="flex items-center gap-2 mb-2">
                        <AlertTriangle class="w-4 h-4 text-neon-orange" />
                        <h4 class="font-semibold text-ghost-text">Overlap Analysis</h4>
                      </div>
                      <div class="space-y-1 text-ghost-muted">
                        <p>• Overlapping Rules: <span class="text-ghost-text font-medium {getOverlapColor(result.overlap_density)}">{breakdown.overlappingRules}</span></p>
                        <p>• Overlap Density: <span class="text-ghost-text font-medium">{formatPercent(result.overlap_density)}</span></p>
                        <p>• Non-Overlapping: <span class="text-ghost-text font-medium">{result.total_rules - breakdown.overlappingRules}</span></p>
                        <p class="text-xs mt-2 italic">
                          {result.overlap_density <= 0.05 
                            ? 'Minimal overlap indicates well-organized rule structure' 
                            : result.overlap_density <= 0.15 
                            ? 'Low overlap - some consolidation opportunities exist'
                            : result.overlap_density <= 0.3
                            ? 'Moderate overlap - review overlapping rules for consolidation'
                            : 'High overlap - significant consolidation opportunity to reduce conflicts'}
                        </p>
                      </div>
                    </div>
                    
                    <!-- Complexity & Risk -->
                    <div class="glass-card p-4">
                      <div class="flex items-center gap-2 mb-2">
                        <TrendingUp class="w-4 h-4 text-neon-magenta" />
                        <h4 class="font-semibold text-ghost-text">Complexity & Risk Factors</h4>
                      </div>
                      <div class="space-y-1 text-ghost-muted">
                        <p>• Complexity Index: <span class="text-ghost-text font-medium {getComplexityColor(result.complexity_index, result.total_rules)}">{result.complexity_index.toFixed(2)}</span></p>
                        <p>• Normalized: <span class="text-ghost-text font-medium">{breakdown.normalizedComplexity.toFixed(2)}%</span> per rule</p>
                        <p>• Risk Factors: <span class="text-ghost-text font-medium">{breakdown.riskFactors.length}</span> identified</p>
                        {#if breakdown.riskFactors.length > 0}
                          <div class="mt-2 space-y-1">
                            {#each breakdown.riskFactors.slice(0, 2) as rf}
                              <p class="text-xs">
                                <span class="font-medium {rf.severity === 'Critical' ? 'text-red-400' : rf.severity === 'High' ? 'text-orange-400' : 'text-yellow-400'}">
                                  {rf.severity}:
                                </span> {rf.factor}
                              </p>
                            {/each}
                          </div>
                        {/if}
                      </div>
                    </div>
                  </div>
                  
                  <!-- Key Findings -->
                  {#if breakdown.keyFindings && breakdown.keyFindings.length > 0}
                    <div class="mt-4 glass-card p-4 border-l-4 border-neon-purple">
                      <div class="flex items-center gap-2 mb-3">
                        <AlertTriangle class="w-5 h-5 text-neon-purple" />
                        <h4 class="font-semibold text-ghost-text text-lg">Key Findings</h4>
                      </div>
                      <div class="space-y-3">
                        {#each breakdown.keyFindings as finding}
                          <div class="border-l-2 pl-3 py-2 {
                            finding.severity === 'Critical' ? 'border-red-500 bg-red-500/10' :
                            finding.severity === 'High' ? 'border-orange-500 bg-orange-500/10' :
                            finding.severity === 'Medium' ? 'border-yellow-500 bg-yellow-500/10' :
                            'border-green-500 bg-green-500/10'
                          }">
                            <div class="flex items-start justify-between mb-1">
                              <h5 class="font-semibold text-ghost-text text-sm">
                                {finding.title}
                              </h5>
                              <span class="px-2 py-0.5 rounded text-xs font-medium {
                                finding.severity === 'Critical' ? 'bg-red-500/20 text-red-400' :
                                finding.severity === 'High' ? 'bg-orange-500/20 text-orange-400' :
                                finding.severity === 'Medium' ? 'bg-yellow-500/20 text-yellow-400' :
                                'bg-green-500/20 text-green-400'
                              }">
                                {finding.severity}
                              </span>
                            </div>
                            <p class="text-sm text-ghost-muted mb-2">
                              {finding.details}
                            </p>
                            <p class="text-xs text-ghost-muted italic">
                              <span class="font-medium text-ghost-text">Impact:</span> {finding.impact}
                            </p>
                          </div>
                        {/each}
                      </div>
                    </div>
                  {/if}
                  
                  <!-- Recommendations -->
                  {#if breakdown.recommendations.length > 0}
                    <div class="mt-4 glass-card p-4 border-l-4 border-neon-cyan">
                      <div class="flex items-center gap-2 mb-3">
                        <Info class="w-5 h-5 text-neon-cyan" />
                        <h4 class="font-semibold text-ghost-text text-lg">Recommendations</h4>
                      </div>
                      <ul class="space-y-2 text-sm text-ghost-muted">
                        {#each breakdown.recommendations as rec}
                          <li class="flex items-start gap-2">
                            <span class="text-neon-cyan mt-1 flex-shrink-0">•</span>
                            <span class="flex-1 break-words">{rec.replace(/[\u{1F300}-\u{1F9FF}]/gu, '').replace(/[^\x20-\x7E\n\r]/g, ' ').trim()}</span>
                          </li>
                        {/each}
                      </ul>
                    </div>
                  {/if}
                </div>
              </div>
            {/each}
          </div>
        </div>
      </div>
    {/if}
  </div>
</div>

<style>
  :global(body) {
    overflow: hidden;
  }
</style>

