//! HTML Report Generator
//!
//! Generates beautiful, interactive HTML reports with cyberpunk aesthetics,
//! glassmorphism effects, and syntax-highlighted command outputs.

use std::fmt::Write;

use crate::core::session::Severity;
use crate::analysis::syntax::SyntaxHighlighter;

use super::{
    format_duration, format_severity, html_escape, generate_filename,
    ReportContext, ReportError, ReportFormat, ReportGenerator, ReportOutput, ReportTheme,
};

/// HTML Report Generator
pub struct HtmlReportGenerator {
    /// Syntax highlighter for command outputs
    highlighter: SyntaxHighlighter,
}

impl HtmlReportGenerator {
    /// Create a new HTML report generator
    pub fn new() -> Self {
        Self {
            highlighter: SyntaxHighlighter::new(),
        }
    }
    
    /// Generate CSS styles based on theme
    fn generate_styles(&self, theme: ReportTheme, branding: &super::BrandingOptions) -> String {
        let (bg_primary, bg_secondary, text_primary, text_secondary, border_color) = match theme {
            ReportTheme::Cyberpunk => (
                "#0a0a1a",
                "#0f172a", 
                "#e2e8f0",
                "#94a3b8",
                "rgba(139, 92, 246, 0.3)",
            ),
            ReportTheme::Dark => (
                "#111827",
                "#1f2937",
                "#f9fafb",
                "#9ca3af",
                "rgba(75, 85, 99, 0.5)",
            ),
            ReportTheme::Light => (
                "#ffffff",
                "#f8fafc",
                "#1e293b",
                "#64748b",
                "rgba(148, 163, 184, 0.3)",
            ),
            ReportTheme::Minimal => (
                "#ffffff",
                "#fafafa",
                "#171717",
                "#737373",
                "rgba(163, 163, 163, 0.3)",
            ),
            ReportTheme::Corporate => (
                "#f0f9ff",
                "#e0f2fe",
                "#0c4a6e",
                "#0369a1",
                "rgba(14, 165, 233, 0.3)",
            ),
        };
        
        let primary = &branding.primary_color;
        let secondary = &branding.secondary_color;
        let accent = &branding.accent_color;
        
        format!(r#"
:root {{
    --bg-primary: {bg_primary};
    --bg-secondary: {bg_secondary};
    --text-primary: {text_primary};
    --text-secondary: {text_secondary};
    --border-color: {border_color};
    --brand-primary: {primary};
    --brand-secondary: {secondary};
    --brand-accent: {accent};
    --severity-critical: #ef4444;
    --severity-high: #f97316;
    --severity-medium: #f59e0b;
    --severity-low: #22c55e;
    --severity-info: #3b82f6;
}}

* {{
    margin: 0;
    padding: 0;
    box-sizing: border-box;
}}

body {{
    font-family: 'Inter', 'Segoe UI', system-ui, -apple-system, sans-serif;
    background: var(--bg-primary);
    color: var(--text-primary);
    line-height: 1.6;
    min-height: 100vh;
}}

/* Cyberpunk background effect */
.bg-grid {{
    position: fixed;
    top: 0;
    left: 0;
    right: 0;
    bottom: 0;
    background-image: 
        linear-gradient(rgba(139, 92, 246, 0.03) 1px, transparent 1px),
        linear-gradient(90deg, rgba(139, 92, 246, 0.03) 1px, transparent 1px);
    background-size: 50px 50px;
    pointer-events: none;
    z-index: -1;
}}

.container {{
    max-width: 1400px;
    margin: 0 auto;
    padding: 2rem;
}}

/* Header */
.header {{
    background: linear-gradient(135deg, rgba(139, 92, 246, 0.1) 0%, rgba(6, 182, 212, 0.1) 100%);
    border: 1px solid var(--border-color);
    border-radius: 16px;
    padding: 2rem;
    margin-bottom: 2rem;
    backdrop-filter: blur(10px);
    position: relative;
    overflow: hidden;
}}

.header::before {{
    content: '';
    position: absolute;
    top: 0;
    left: 0;
    right: 0;
    height: 3px;
    background: linear-gradient(90deg, var(--brand-primary), var(--brand-secondary), var(--brand-accent));
}}

.header-title {{
    font-size: 2.5rem;
    font-weight: 700;
    background: linear-gradient(135deg, var(--brand-primary), var(--brand-secondary));
    -webkit-background-clip: text;
    -webkit-text-fill-color: transparent;
    background-clip: text;
    margin-bottom: 0.5rem;
}}

.header-subtitle {{
    color: var(--text-secondary);
    font-size: 1.1rem;
}}

.header-meta {{
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
    gap: 1rem;
    margin-top: 1.5rem;
    padding-top: 1.5rem;
    border-top: 1px solid var(--border-color);
}}

.meta-item {{
    display: flex;
    flex-direction: column;
}}

.meta-label {{
    font-size: 0.75rem;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    color: var(--text-secondary);
    margin-bottom: 0.25rem;
}}

.meta-value {{
    font-weight: 600;
    color: var(--text-primary);
}}

/* Glassmorphism card */
.card {{
    background: linear-gradient(135deg, rgba(15, 23, 42, 0.8) 0%, rgba(30, 27, 75, 0.6) 100%);
    border: 1px solid var(--border-color);
    border-radius: 12px;
    padding: 1.5rem;
    margin-bottom: 1.5rem;
    backdrop-filter: blur(10px);
    transition: transform 0.2s, box-shadow 0.2s;
}}

.card:hover {{
    transform: translateY(-2px);
    box-shadow: 0 8px 30px rgba(139, 92, 246, 0.15);
}}

.card-header {{
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 1rem;
    padding-bottom: 1rem;
    border-bottom: 1px solid var(--border-color);
}}

.card-title {{
    font-size: 1.25rem;
    font-weight: 600;
    display: flex;
    align-items: center;
    gap: 0.5rem;
}}

.card-title svg {{
    width: 20px;
    height: 20px;
    color: var(--brand-primary);
}}

/* Health Score */
.health-score-container {{
    display: flex;
    align-items: center;
    gap: 2rem;
    padding: 1rem;
}}

.health-score-circle {{
    position: relative;
    width: 150px;
    height: 150px;
}}

.health-score-circle svg {{
    transform: rotate(-90deg);
}}

.health-score-circle circle {{
    fill: none;
    stroke-width: 10;
}}

.health-score-bg {{
    stroke: rgba(148, 163, 184, 0.2);
}}

.health-score-value {{
    stroke-linecap: round;
    transition: stroke-dashoffset 1s ease-out;
}}

.health-score-text {{
    position: absolute;
    top: 50%;
    left: 50%;
    transform: translate(-50%, -50%);
    text-align: center;
}}

.health-score-number {{
    font-size: 2.5rem;
    font-weight: 700;
}}

.health-score-grade {{
    font-size: 1rem;
    color: var(--text-secondary);
}}

.health-score-details {{
    flex: 1;
}}

.tier-scores {{
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 0.75rem;
}}

.tier-score {{
    background: rgba(255, 255, 255, 0.03);
    border-radius: 8px;
    padding: 0.75rem;
    text-align: center;
}}

.tier-score-value {{
    font-size: 1.25rem;
    font-weight: 600;
}}

.tier-score-name {{
    font-size: 0.7rem;
    color: var(--text-secondary);
    margin-top: 0.25rem;
}}

/* Severity badges */
.severity-badge {{
    display: inline-flex;
    align-items: center;
    padding: 0.25rem 0.75rem;
    border-radius: 9999px;
    font-size: 0.75rem;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.05em;
}}

.severity-critical {{
    background: rgba(239, 68, 68, 0.2);
    color: #fca5a5;
    border: 1px solid rgba(239, 68, 68, 0.3);
}}

.severity-high {{
    background: rgba(249, 115, 22, 0.2);
    color: #fdba74;
    border: 1px solid rgba(249, 115, 22, 0.3);
}}

.severity-medium {{
    background: rgba(245, 158, 11, 0.2);
    color: #fcd34d;
    border: 1px solid rgba(245, 158, 11, 0.3);
}}

.severity-low {{
    background: rgba(34, 197, 94, 0.2);
    color: #86efac;
    border: 1px solid rgba(34, 197, 94, 0.3);
}}

.severity-info {{
    background: rgba(59, 130, 246, 0.2);
    color: #93c5fd;
    border: 1px solid rgba(59, 130, 246, 0.3);
}}

/* Summary stats */
.summary-stats {{
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(150px, 1fr));
    gap: 1rem;
    margin-bottom: 1.5rem;
}}

.stat-card {{
    background: linear-gradient(135deg, rgba(139, 92, 246, 0.1) 0%, rgba(6, 182, 212, 0.05) 100%);
    border: 1px solid var(--border-color);
    border-radius: 12px;
    padding: 1.25rem;
    text-align: center;
    transition: transform 0.2s;
}}

.stat-card:hover {{
    transform: scale(1.02);
}}

.stat-value {{
    font-size: 2rem;
    font-weight: 700;
    background: linear-gradient(135deg, var(--brand-primary), var(--brand-secondary));
    -webkit-background-clip: text;
    -webkit-text-fill-color: transparent;
    background-clip: text;
}}

.stat-label {{
    font-size: 0.85rem;
    color: var(--text-secondary);
    margin-top: 0.25rem;
}}

/* Findings table */
.findings-table {{
    width: 100%;
    border-collapse: collapse;
}}

.findings-table th {{
    text-align: left;
    padding: 1rem;
    background: rgba(139, 92, 246, 0.1);
    border-bottom: 2px solid var(--border-color);
    font-weight: 600;
    font-size: 0.85rem;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    color: var(--text-secondary);
}}

.findings-table td {{
    padding: 1rem;
    border-bottom: 1px solid var(--border-color);
    vertical-align: top;
}}

.findings-table tr:hover {{
    background: rgba(139, 92, 246, 0.05);
}}

.finding-title {{
    font-weight: 600;
    margin-bottom: 0.25rem;
}}

.finding-description {{
    font-size: 0.9rem;
    color: var(--text-secondary);
}}

.finding-recommendation {{
    font-size: 0.85rem;
    color: var(--brand-primary);
    margin-top: 0.5rem;
}}

/* Insights */
.insight-card {{
    background: linear-gradient(135deg, rgba(15, 23, 42, 0.9) 0%, rgba(30, 27, 75, 0.7) 100%);
    border: 1px solid var(--border-color);
    border-radius: 12px;
    padding: 1.25rem;
    margin-bottom: 1rem;
    border-left: 4px solid var(--brand-primary);
}}

.insight-header {{
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    margin-bottom: 0.75rem;
}}

.insight-title {{
    font-weight: 600;
    font-size: 1.1rem;
}}

.insight-category {{
    font-size: 0.75rem;
    color: var(--text-secondary);
    background: rgba(255, 255, 255, 0.05);
    padding: 0.25rem 0.5rem;
    border-radius: 4px;
}}

.insight-description {{
    color: var(--text-secondary);
    margin-bottom: 1rem;
}}

.insight-actions {{
    background: rgba(0, 0, 0, 0.2);
    border-radius: 8px;
    padding: 1rem;
}}

.insight-actions-title {{
    font-size: 0.85rem;
    font-weight: 600;
    margin-bottom: 0.5rem;
    color: var(--brand-primary);
}}

.insight-actions ol {{
    margin-left: 1.25rem;
    font-size: 0.9rem;
}}

.insight-actions li {{
    margin-bottom: 0.25rem;
}}

/* Command output */
.command-output {{
    margin-bottom: 1.5rem;
}}

.command-header {{
    display: flex;
    align-items: center;
    justify-content: space-between;
    background: linear-gradient(135deg, rgba(139, 92, 246, 0.2) 0%, rgba(6, 182, 212, 0.1) 100%);
    border: 1px solid var(--border-color);
    border-bottom: none;
    border-radius: 12px 12px 0 0;
    padding: 0.75rem 1rem;
}}

.command-text {{
    font-family: 'JetBrains Mono', 'Fira Code', monospace;
    font-size: 0.9rem;
    color: var(--brand-primary);
}}

.command-meta {{
    font-size: 0.75rem;
    color: var(--text-secondary);
}}

.command-body {{
    background: #0a0a1a;
    border: 1px solid var(--border-color);
    border-radius: 0 0 12px 12px;
    overflow: hidden;
}}

.command-body pre {{
    margin: 0;
    padding: 1rem;
    overflow-x: auto;
    font-family: 'JetBrains Mono', 'Fira Code', monospace;
    font-size: 0.85rem;
    line-height: 1.6;
}}

/* Collapsible sections */
.collapsible {{
    cursor: pointer;
}}

.collapsible-content {{
    max-height: 0;
    overflow: hidden;
    transition: max-height 0.3s ease-out;
}}

.collapsible-content.open {{
    max-height: none;
}}

.collapsible-toggle {{
    display: flex;
    align-items: center;
    gap: 0.5rem;
    color: var(--brand-primary);
    font-size: 0.9rem;
    cursor: pointer;
    padding: 0.5rem 0;
}}

.collapsible-toggle:hover {{
    text-decoration: underline;
}}

.collapsible-toggle svg {{
    transition: transform 0.2s;
}}

.collapsible-toggle.open svg {{
    transform: rotate(180deg);
}}

/* Table of contents */
.toc {{
    position: sticky;
    top: 2rem;
}}

.toc-title {{
    font-size: 0.85rem;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    color: var(--text-secondary);
    margin-bottom: 1rem;
}}

.toc-list {{
    list-style: none;
}}

.toc-list li {{
    margin-bottom: 0.5rem;
}}

.toc-list a {{
    color: var(--text-secondary);
    text-decoration: none;
    font-size: 0.9rem;
    transition: color 0.2s;
}}

.toc-list a:hover {{
    color: var(--brand-primary);
}}

/* Footer */
.footer {{
    margin-top: 3rem;
    padding-top: 2rem;
    border-top: 1px solid var(--border-color);
    text-align: center;
    color: var(--text-secondary);
    font-size: 0.85rem;
}}

.footer-confidential {{
    color: var(--severity-medium);
    font-weight: 600;
    margin-bottom: 0.5rem;
}}

/* Print styles */
@media print {{
    body {{
        background: white;
        color: black;
    }}
    
    .bg-grid {{
        display: none;
    }}
    
    .card {{
        background: white;
        border: 1px solid #e5e7eb;
        box-shadow: none;
    }}
    
    .card:hover {{
        transform: none;
        box-shadow: none;
    }}
    
    .collapsible-content {{
        max-height: none !important;
    }}
    
    .no-print {{
        display: none;
    }}
}}

/* Responsive */
@media (max-width: 768px) {{
    .container {{
        padding: 1rem;
    }}
    
    .header-title {{
        font-size: 1.75rem;
    }}
    
    .header-meta {{
        grid-template-columns: 1fr 1fr;
    }}
    
    .tier-scores {{
        grid-template-columns: repeat(2, 1fr);
    }}
    
    .health-score-container {{
        flex-direction: column;
        text-align: center;
    }}
}}

/* Syntax highlighting */
{syntax_css}
"#, syntax_css = SyntaxHighlighter::generate_css())
    }
    
    /// Generate the full HTML report
    fn generate_html(&self, context: &ReportContext) -> String {
        let mut html = String::new();
        let config = &context.config;
        
        // HTML head
        html.push_str(&self.generate_head(context));
        
        // Body start
        html.push_str("<body>\n<div class=\"bg-grid\"></div>\n<div class=\"container\">\n");
        
        // Header
        html.push_str(&self.generate_header(context));
        
        // Executive Summary
        if config.include_executive_summary {
            html.push_str(&self.generate_executive_summary(context));
        }
        
        // Health Score
        if config.include_health_score {
            if let Some(ref health) = context.health_score {
                html.push_str(&self.generate_health_score_section(health));
            }
        }
        
        // Summary Statistics
        html.push_str(&self.generate_summary_stats(context));
        
        // Findings
        if config.include_findings && !context.findings.is_empty() {
            html.push_str(&self.generate_findings_section(context));
        }
        
        // Insights
        if config.include_insights && !context.insights.is_empty() {
            html.push_str(&self.generate_insights_section(context));
        }
        
        // Recommendations
        if config.include_recommendations && !context.recommendations.is_empty() {
            html.push_str(&self.generate_recommendations_section(context));
        }
        
        // Command Outputs
        if config.include_command_outputs && !context.command_outputs.is_empty() {
            html.push_str(&self.generate_command_outputs_section(context));
        }
        
        // Footer
        html.push_str(&self.generate_footer(context));
        
        // Body/HTML end
        html.push_str("</div>\n");
        html.push_str(&self.generate_scripts());
        html.push_str("</body>\n</html>");
        
        html
    }
    
    fn generate_head(&self, context: &ReportContext) -> String {
        let styles = self.generate_styles(context.config.theme, &context.config.branding);
        format!(r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>{title}</title>
    <meta name="generator" content="PA-TACENG Report Generator">
    <meta name="author" content="{author}">
    <link rel="preconnect" href="https://fonts.googleapis.com">
    <link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
    <link href="https://fonts.googleapis.com/css2?family=Inter:wght@400;500;600;700&family=JetBrains+Mono:wght@400;500&display=swap" rel="stylesheet">
    <style>
{styles}
    </style>
</head>
"#,
            title = html_escape(&context.metadata.title),
            author = html_escape(&context.metadata.author),
            styles = styles
        )
    }
    
    fn generate_header(&self, context: &ReportContext) -> String {
        let meta = &context.metadata;
        let mut html = String::from("<header class=\"header\">\n");
        
        // Title
        write!(html, "  <h1 class=\"header-title\">{}</h1>\n", html_escape(&meta.title)).unwrap();
        
        if let Some(ref subtitle) = meta.subtitle {
            write!(html, "  <p class=\"header-subtitle\">{}</p>\n", html_escape(subtitle)).unwrap();
        }
        
        // Metadata grid
        html.push_str("  <div class=\"header-meta\">\n");
        
        html.push_str(&format!(r#"    <div class="meta-item">
      <span class="meta-label">Firewall</span>
      <span class="meta-value">{}</span>
    </div>
"#, html_escape(&meta.firewall_host)));
        
        if let Some(ref model) = meta.firewall_model {
            html.push_str(&format!(r#"    <div class="meta-item">
      <span class="meta-label">Model</span>
      <span class="meta-value">{}</span>
    </div>
"#, html_escape(model)));
        }
        
        if let Some(ref version) = meta.panos_version {
            html.push_str(&format!(r#"    <div class="meta-item">
      <span class="meta-label">PAN-OS</span>
      <span class="meta-value">{}</span>
    </div>
"#, html_escape(version)));
        }
        
        html.push_str(&format!(r#"    <div class="meta-item">
      <span class="meta-label">Generated</span>
      <span class="meta-value">{}</span>
    </div>
"#, meta.generated_at.format("%Y-%m-%d %H:%M:%S UTC")));
        
        html.push_str(&format!(r#"    <div class="meta-item">
      <span class="meta-label">Reference</span>
      <span class="meta-value">{}</span>
    </div>
"#, html_escape(&meta.reference_id)));
        
        html.push_str("  </div>\n</header>\n\n");
        html
    }
    
    fn generate_executive_summary(&self, context: &ReportContext) -> String {
        let summary_text = if let Some(ref analysis) = context.analysis {
            &analysis.summary.executive_summary
        } else {
            "Diagnostic analysis completed. See detailed findings below."
        };
        
        let critical_count = context.findings.iter().filter(|f| f.severity == Severity::Critical).count();
        let high_count = context.findings.iter().filter(|f| f.severity == Severity::High).count();
        
        let status_class = if critical_count > 0 {
            "severity-critical"
        } else if high_count > 0 {
            "severity-high"
        } else {
            "severity-low"
        };
        
        format!(r#"<section id="executive-summary" class="card">
  <div class="card-header">
    <h2 class="card-title">
      <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
        <path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/>
        <polyline points="14 2 14 8 20 8"/>
        <line x1="16" y1="13" x2="8" y2="13"/>
        <line x1="16" y1="17" x2="8" y2="17"/>
        <polyline points="10 9 9 9 8 9"/>
      </svg>
      Executive Summary
    </h2>
    <span class="severity-badge {status_class}">{status}</span>
  </div>
  <p style="font-size: 1.1rem; line-height: 1.8;">{summary}</p>
</section>

"#,
            status_class = status_class,
            status = if critical_count > 0 { "Critical" } else if high_count > 0 { "Attention Required" } else { "Healthy" },
            summary = html_escape(summary_text)
        )
    }
    
    fn generate_health_score_section(&self, health: &crate::core::scoring::HealthScore) -> String {
        let score = health.overall;
        let (grade_text, grade_color) = match health.grade {
            crate::core::scoring::HealthGrade::A => ("A - Excellent", "#22c55e"),
            crate::core::scoring::HealthGrade::B => ("B - Good", "#84cc16"),
            crate::core::scoring::HealthGrade::C => ("C - Fair", "#f59e0b"),
            crate::core::scoring::HealthGrade::D => ("D - Poor", "#f97316"),
            crate::core::scoring::HealthGrade::F => ("F - Critical", "#ef4444"),
        };
        
        // Calculate SVG circle parameters
        let radius = 60.0;
        let circumference = 2.0 * std::f64::consts::PI * radius;
        let offset = circumference - (score / 100.0) * circumference;
        
        let mut tier_html = String::new();
        for tier in 1..=8 {
            let tier_score = health.tier_scores.get(&tier).copied().unwrap_or(100.0);
            let tier_name = match tier {
                1 => "Critical Infra",
                2 => "Network",
                3 => "Security",
                4 => "VPN",
                5 => "Identity",
                6 => "Logging",
                7 => "Advanced",
                8 => "Cloud",
                _ => "Unknown",
            };
            let color = if tier_score >= 90.0 { "#22c55e" } else if tier_score >= 70.0 { "#f59e0b" } else { "#ef4444" };
            write!(tier_html, r#"    <div class="tier-score">
      <div class="tier-score-value" style="color: {}">{:.0}</div>
      <div class="tier-score-name">{}</div>
    </div>
"#, color, tier_score, tier_name).unwrap();
        }
        
        format!(r#"<section id="health-score" class="card">
  <div class="card-header">
    <h2 class="card-title">
      <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
        <path d="M22 12h-4l-3 9L9 3l-3 9H2"/>
      </svg>
      Health Score
    </h2>
  </div>
  <div class="health-score-container">
    <div class="health-score-circle">
      <svg viewBox="0 0 150 150">
        <circle class="health-score-bg" cx="75" cy="75" r="{radius}"/>
        <circle class="health-score-value" cx="75" cy="75" r="{radius}" 
                stroke="{grade_color}"
                stroke-dasharray="{circumference}"
                stroke-dashoffset="{offset}"/>
      </svg>
      <div class="health-score-text">
        <div class="health-score-number" style="color: {grade_color}">{score:.0}</div>
        <div class="health-score-grade">{grade_text}</div>
      </div>
    </div>
    <div class="health-score-details">
      <h3 style="margin-bottom: 1rem; font-size: 1rem; color: var(--text-secondary);">Tier Scores</h3>
      <div class="tier-scores">
{tier_html}      </div>
    </div>
  </div>
</section>

"#,
            radius = radius,
            grade_color = grade_color,
            circumference = circumference,
            offset = offset,
            score = score,
            grade_text = grade_text,
            tier_html = tier_html
        )
    }
    
    fn generate_summary_stats(&self, context: &ReportContext) -> String {
        let total_findings = context.findings.len();
        let critical = context.findings.iter().filter(|f| f.severity == Severity::Critical).count();
        let high = context.findings.iter().filter(|f| f.severity == Severity::High).count();
        let medium = context.findings.iter().filter(|f| f.severity == Severity::Medium).count();
        let commands = context.command_outputs.len();
        let insights = context.insights.len();
        
        format!(r#"<section id="summary-stats" class="summary-stats">
  <div class="stat-card">
    <div class="stat-value">{}</div>
    <div class="stat-label">Total Findings</div>
  </div>
  <div class="stat-card">
    <div class="stat-value" style="background: linear-gradient(135deg, #ef4444, #f97316); -webkit-background-clip: text; -webkit-text-fill-color: transparent;">{}</div>
    <div class="stat-label">Critical</div>
  </div>
  <div class="stat-card">
    <div class="stat-value" style="background: linear-gradient(135deg, #f97316, #f59e0b); -webkit-background-clip: text; -webkit-text-fill-color: transparent;">{}</div>
    <div class="stat-label">High</div>
  </div>
  <div class="stat-card">
    <div class="stat-value" style="background: linear-gradient(135deg, #f59e0b, #eab308); -webkit-background-clip: text; -webkit-text-fill-color: transparent;">{}</div>
    <div class="stat-label">Medium</div>
  </div>
  <div class="stat-card">
    <div class="stat-value">{}</div>
    <div class="stat-label">Commands</div>
  </div>
  <div class="stat-card">
    <div class="stat-value">{}</div>
    <div class="stat-label">Insights</div>
  </div>
</section>

"#, total_findings, critical, high, medium, commands, insights)
    }
    
    fn generate_findings_section(&self, context: &ReportContext) -> String {
        let mut html = String::from(r#"<section id="findings" class="card">
  <div class="card-header">
    <h2 class="card-title">
      <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
        <path d="M10.29 3.86L1.82 18a2 2 0 0 0 1.71 3h16.94a2 2 0 0 0 1.71-3L13.71 3.86a2 2 0 0 0-3.42 0z"/>
        <line x1="12" y1="9" x2="12" y2="13"/>
        <line x1="12" y1="17" x2="12.01" y2="17"/>
      </svg>
      Findings
    </h2>
    <span style="color: var(--text-secondary);">"#);
        
        write!(html, "{} items", context.findings.len()).unwrap();
        html.push_str(r#"</span>
  </div>
  <table class="findings-table">
    <thead>
      <tr>
        <th style="width: 100px;">Severity</th>
        <th>Finding</th>
        <th style="width: 200px;">Bucket</th>
      </tr>
    </thead>
    <tbody>
"#);
        
        // Sort findings by severity
        let mut sorted_findings = context.findings.clone();
        sorted_findings.sort_by_key(|f| match f.severity {
            Severity::Critical => 0,
            Severity::High => 1,
            Severity::Medium => 2,
            Severity::Low => 3,
            Severity::Info => 4,
        });
        
        // Apply limit if configured
        let max = if context.config.max_findings > 0 {
            context.config.max_findings
        } else {
            sorted_findings.len()
        };
        
        for finding in sorted_findings.iter().take(max) {
            let (severity_text, _) = format_severity(finding.severity);
            let severity_class = format!("severity-{}", severity_text.to_lowercase());
            
            write!(html, r#"      <tr>
        <td><span class="severity-badge {severity_class}">{severity_text}</span></td>
        <td>
          <div class="finding-title">{title}</div>
          <div class="finding-description">{description}</div>
          <div class="finding-recommendation">💡 {recommendation}</div>
        </td>
        <td style="color: var(--text-secondary);">{bucket}</td>
      </tr>
"#,
                severity_class = severity_class,
                severity_text = severity_text,
                title = html_escape(&finding.title),
                description = html_escape(&finding.description),
                recommendation = html_escape(&finding.recommendation),
                bucket = finding.bucket.tier_name()
            ).unwrap();
        }
        
        html.push_str("    </tbody>\n  </table>\n</section>\n\n");
        html
    }
    
    fn generate_insights_section(&self, context: &ReportContext) -> String {
        let mut html = String::from(r#"<section id="insights" class="card">
  <div class="card-header">
    <h2 class="card-title">
      <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
        <circle cx="12" cy="12" r="10"/>
        <line x1="12" y1="16" x2="12" y2="12"/>
        <line x1="12" y1="8" x2="12.01" y2="8"/>
      </svg>
      Insights & Analysis
    </h2>
  </div>
"#);
        
        for insight in &context.insights {
            let (severity_text, _) = format_severity(insight.severity);
            let severity_class = format!("severity-{}", severity_text.to_lowercase());
            
            write!(html, r#"  <div class="insight-card" style="border-left-color: {};">
    <div class="insight-header">
      <div class="insight-title">{}</div>
      <div>
        <span class="severity-badge {}">{}</span>
        <span class="insight-category">{}</span>
      </div>
    </div>
    <p class="insight-description">{}</p>
"#,
                insight.category.color(),
                html_escape(&insight.title),
                severity_class,
                severity_text,
                insight.category.display_name(),
                html_escape(&insight.description)
            ).unwrap();
            
            if !insight.suggested_actions.is_empty() {
                html.push_str("    <div class=\"insight-actions\">\n");
                html.push_str("      <div class=\"insight-actions-title\">Recommended Actions</div>\n");
                html.push_str("      <ol>\n");
                for action in &insight.suggested_actions {
                    for step in &action.steps {
                        write!(html, "        <li>{}</li>\n", html_escape(step)).unwrap();
                    }
                }
                html.push_str("      </ol>\n");
                html.push_str("    </div>\n");
            }
            
            html.push_str("  </div>\n");
        }
        
        html.push_str("</section>\n\n");
        html
    }
    
    fn generate_recommendations_section(&self, context: &ReportContext) -> String {
        let mut html = String::from(r#"<section id="recommendations" class="card">
  <div class="card-header">
    <h2 class="card-title">
      <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
        <polyline points="9 11 12 14 22 4"/>
        <path d="M21 12v7a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h11"/>
      </svg>
      Prioritized Recommendations
    </h2>
  </div>
"#);
        
        for (idx, rec) in context.recommendations.iter().enumerate() {
            let (severity_text, _) = format_severity(rec.severity);
            let severity_class = format!("severity-{}", severity_text.to_lowercase());
            
            write!(html, r#"  <div class="insight-card">
    <div class="insight-header">
      <div class="insight-title">
        <span style="color: var(--brand-primary); margin-right: 0.5rem;">#{}</span>
        {}
      </div>
      <span class="severity-badge {}">{}</span>
    </div>
    <p class="insight-description">{}</p>
    <div class="insight-actions">
      <div class="insight-actions-title">Implementation Steps</div>
      <ol>
"#,
                idx + 1,
                html_escape(&rec.title),
                severity_class,
                severity_text,
                html_escape(&rec.description)
            ).unwrap();
            
            for step in &rec.steps {
                write!(html, "        <li>{}</li>\n", html_escape(step)).unwrap();
            }
            
            html.push_str("      </ol>\n");
            write!(html, "      <p style=\"margin-top: 1rem; font-size: 0.9rem;\"><strong>Expected Benefit:</strong> {}</p>\n", 
                html_escape(&rec.expected_benefit)).unwrap();
            html.push_str("    </div>\n  </div>\n");
        }
        
        html.push_str("</section>\n\n");
        html
    }
    
    fn generate_command_outputs_section(&self, context: &ReportContext) -> String {
        let mut html = String::from(r#"<section id="command-outputs" class="card">
  <div class="card-header">
    <h2 class="card-title">
      <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
        <polyline points="4 17 10 11 4 5"/>
        <line x1="12" y1="19" x2="20" y2="19"/>
      </svg>
      Command Outputs
    </h2>
    <span class="collapsible-toggle" onclick="toggleAllCommands()">
      <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
        <polyline points="6 9 12 15 18 9"/>
      </svg>
      Toggle All
    </span>
  </div>
"#);
        
        let max = if context.config.max_command_outputs > 0 {
            context.config.max_command_outputs
        } else {
            context.command_outputs.len()
        };
        
        for (idx, (_, output)) in context.command_outputs.iter().enumerate().take(max) {
            let finding_badge = if output.finding_count > 0 {
                format!(r#"<span class="severity-badge severity-medium">{} findings</span>"#, output.finding_count)
            } else {
                String::new()
            };
            
            let highlighted = output.highlighted_html.as_ref()
                .map(|h| h.clone())
                .unwrap_or_else(|| {
                    self.highlighter.to_html_inline(&output.raw_output)
                });
            
            write!(html, r#"  <div class="command-output">
    <div class="command-header">
      <code class="command-text">{}</code>
      <div>
        {}
        <span class="command-meta">{} | {}</span>
      </div>
    </div>
    <div class="command-body collapsible-content" id="cmd-{}">
      {}
    </div>
    <div class="collapsible-toggle" onclick="toggleCommand('cmd-{}')">
      <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
        <polyline points="6 9 12 15 18 9"/>
      </svg>
      Show/Hide Output
    </div>
  </div>
"#,
                html_escape(&output.command),
                finding_badge,
                format_duration(output.duration_ms),
                output.bucket.tier_name(),
                idx,
                highlighted,
                idx
            ).unwrap();
        }
        
        html.push_str("</section>\n\n");
        html
    }
    
    fn generate_footer(&self, context: &ReportContext) -> String {
        let mut html = String::from("<footer class=\"footer\">\n");
        
        if let Some(ref notice) = context.config.branding.confidentiality_notice {
            write!(html, "  <p class=\"footer-confidential\">{}</p>\n", html_escape(notice)).unwrap();
        }
        
        if let Some(ref company) = context.config.branding.company_name {
            write!(html, "  <p>{}</p>\n", html_escape(company)).unwrap();
        }
        
        write!(html, "  <p>Generated by PA-TACENG v{} on {}</p>\n",
            context.metadata.version,
            context.metadata.generated_at.format("%Y-%m-%d %H:%M:%S UTC")
        ).unwrap();
        
        if let Some(ref footer_text) = context.config.branding.footer_text {
            write!(html, "  <p>{}</p>\n", html_escape(footer_text)).unwrap();
        }
        
        html.push_str("</footer>\n");
        html
    }
    
    fn generate_scripts(&self) -> String {
        r##"<script>
function toggleCommand(id) {
    const el = document.getElementById(id);
    if (el) {
        el.classList.toggle('open');
    }
}

function toggleAllCommands() {
    const elements = document.querySelectorAll('.collapsible-content');
    const allOpen = Array.from(elements).every(el => el.classList.contains('open'));
    elements.forEach(el => {
        if (allOpen) {
            el.classList.remove('open');
        } else {
            el.classList.add('open');
        }
    });
}

// Smooth scroll for TOC links
document.querySelectorAll('a[href^="#"]').forEach(anchor => {
    anchor.addEventListener('click', function (e) {
        e.preventDefault();
        document.querySelector(this.getAttribute('href')).scrollIntoView({
            behavior: 'smooth'
        });
    });
});
</script>
"##.to_string()
    }
}

impl ReportGenerator for HtmlReportGenerator {
    fn generate(&self, context: &ReportContext) -> Result<ReportOutput, ReportError> {
        let start = std::time::Instant::now();
        
        let html = self.generate_html(context);
        let data = html.into_bytes();
        
        let filename = generate_filename("taceng_report", ReportFormat::Html, &context.metadata.firewall_host);
        
        Ok(ReportOutput::new(
            ReportFormat::Html,
            filename,
            data,
            start.elapsed().as_millis() as u64,
        ))
    }
    
    fn format(&self) -> ReportFormat {
        ReportFormat::Html
    }
    
    fn name(&self) -> &'static str {
        "HTML Report Generator"
    }
}

impl Default for HtmlReportGenerator {
    fn default() -> Self {
        Self::new()
    }
}
