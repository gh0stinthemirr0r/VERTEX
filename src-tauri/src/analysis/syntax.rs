//! Syntax Highlighter for PAN-OS CLI Output
//!
//! Provides rich syntax highlighting for Palo Alto Networks firewall
//! command output, enabling better readability and anomaly visualization.

use std::collections::HashMap;
use once_cell::sync::Lazy;
use regex::Regex;

use super::{HighlightedSegment, TokenType};

// ═══════════════════════════════════════════════════════════════════════════════
// Regex Patterns for Tokenization
// ═══════════════════════════════════════════════════════════════════════════════

static PATTERNS: Lazy<Vec<TokenPattern>> = Lazy::new(|| {
    vec![
        // Command prompts
        TokenPattern {
            regex: Regex::new(r"^[\w\-@]+[>#]\s*").unwrap(),
            token_type: TokenType::Prompt,
            priority: 100,
        },
        
        // Timestamps (various formats)
        TokenPattern {
            regex: Regex::new(r"\b\d{4}/\d{2}/\d{2}\s+\d{2}:\d{2}:\d{2}\b").unwrap(),
            token_type: TokenType::Timestamp,
            priority: 90,
        },
        TokenPattern {
            regex: Regex::new(r"\b\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(?:\.\d+)?(?:Z|[+-]\d{2}:\d{2})?\b").unwrap(),
            token_type: TokenType::Timestamp,
            priority: 90,
        },
        TokenPattern {
            regex: Regex::new(r"\b(?:Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec)\s+\d{1,2}\s+\d{2}:\d{2}:\d{2}\b").unwrap(),
            token_type: TokenType::Timestamp,
            priority: 90,
        },
        
        // IPv4 addresses (with optional CIDR)
        TokenPattern {
            regex: Regex::new(r"\b(?:(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)\.){3}(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)(?:/\d{1,2})?\b").unwrap(),
            token_type: TokenType::IpAddress,
            priority: 85,
        },
        
        // IPv6 addresses
        TokenPattern {
            regex: Regex::new(r"\b(?:[0-9a-fA-F]{1,4}:){7}[0-9a-fA-F]{1,4}\b").unwrap(),
            token_type: TokenType::IpAddress,
            priority: 85,
        },
        TokenPattern {
            regex: Regex::new(r"\b(?:[0-9a-fA-F]{1,4}:){1,7}:\b").unwrap(),
            token_type: TokenType::IpAddress,
            priority: 85,
        },
        
        // MAC addresses
        TokenPattern {
            regex: Regex::new(r"\b(?:[0-9a-fA-F]{2}:){5}[0-9a-fA-F]{2}\b").unwrap(),
            token_type: TokenType::MacAddress,
            priority: 85,
        },
        TokenPattern {
            regex: Regex::new(r"\b(?:[0-9a-fA-F]{2}-){5}[0-9a-fA-F]{2}\b").unwrap(),
            token_type: TokenType::MacAddress,
            priority: 85,
        },
        
        // Interface names
        TokenPattern {
            regex: Regex::new(r"\b(?:ethernet|eth)\d+(?:/\d+)?(?:\.\d+)?\b").unwrap(),
            token_type: TokenType::Interface,
            priority: 80,
        },
        TokenPattern {
            regex: Regex::new(r"\b(?:ae|aggregate)\d+(?:\.\d+)?\b").unwrap(),
            token_type: TokenType::Interface,
            priority: 80,
        },
        TokenPattern {
            regex: Regex::new(r"\b(?:loopback|lo)\d*\b").unwrap(),
            token_type: TokenType::Interface,
            priority: 80,
        },
        TokenPattern {
            regex: Regex::new(r"\b(?:tunnel|tun)\.\d+\b").unwrap(),
            token_type: TokenType::Interface,
            priority: 80,
        },
        TokenPattern {
            regex: Regex::new(r"\b(?:vlan)\.\d+\b").unwrap(),
            token_type: TokenType::Interface,
            priority: 80,
        },
        
        // Success status indicators
        TokenPattern {
            regex: Regex::new(r"(?i)\b(?:up|active|enabled|connected|established|running|healthy|synchronized|complete|valid|success|ok|yes|true|functional|primary|secondary-active)\b").unwrap(),
            token_type: TokenType::StatusSuccess,
            priority: 75,
        },
        
        // Error status indicators
        TokenPattern {
            regex: Regex::new(r"(?i)\b(?:down|inactive|disabled|disconnected|failed|stopped|unhealthy|error|invalid|expired|timeout|denied|rejected|dropped|blocked|critical|fatal|non-functional|suspended)\b").unwrap(),
            token_type: TokenType::StatusError,
            priority: 75,
        },
        
        // Warning status indicators
        TokenPattern {
            regex: Regex::new(r"(?i)\b(?:warning|pending|degraded|partial|retry|unknown|initializing|waiting|tentative|init|not-synchronized)\b").unwrap(),
            token_type: TokenType::StatusWarning,
            priority: 75,
        },
        
        // Zone names (common patterns)
        TokenPattern {
            regex: Regex::new(r"(?i)\b(?:trust|untrust|dmz|internal|external|inside|outside|lan|wan|mgmt|management|internet|corp|corporate|guest|voice|data)\b").unwrap(),
            token_type: TokenType::Zone,
            priority: 70,
        },
        
        // Percentage values
        TokenPattern {
            regex: Regex::new(r"\b\d+(?:\.\d+)?\s*%").unwrap(),
            token_type: TokenType::Percentage,
            priority: 65,
        },
        
        // Byte sizes
        TokenPattern {
            regex: Regex::new(r"\b\d+(?:\.\d+)?\s*(?:bytes?|[KMGTP]i?B)\b").unwrap(),
            token_type: TokenType::ByteSize,
            priority: 65,
        },
        
        // Duration values
        TokenPattern {
            regex: Regex::new(r"\b\d+\s*(?:days?|hours?|hrs?|minutes?|mins?|seconds?|secs?|ms|milliseconds?)\b").unwrap(),
            token_type: TokenType::Duration,
            priority: 65,
        },
        
        // Error messages
        TokenPattern {
            regex: Regex::new(r"(?i)(?:error|failed|failure|cannot|unable|denied|rejected|dropped|blocked|timeout|exceeded|exhausted|critical|fatal|panic)[:\s].*").unwrap(),
            token_type: TokenType::Error,
            priority: 60,
        },
        
        // Warning messages
        TokenPattern {
            regex: Regex::new(r"(?i)(?:warning|warn|caution|deprecated|approaching|threshold|limit)[:\s].*").unwrap(),
            token_type: TokenType::Warning,
            priority: 60,
        },
        
        // Table headers (lines with multiple dashes or equals)
        TokenPattern {
            regex: Regex::new(r"^[\-=]{3,}[\s\-=]*$").unwrap(),
            token_type: TokenType::TableSeparator,
            priority: 55,
        },
        TokenPattern {
            regex: Regex::new(r"^\+[\-+]+\+$").unwrap(),
            token_type: TokenType::TableSeparator,
            priority: 55,
        },
        
        // Counter names (typical PAN-OS counter format)
        TokenPattern {
            regex: Regex::new(r"\b[a-z][a-z0-9]*(?:_[a-z0-9]+)+\b").unwrap(),
            token_type: TokenType::CounterName,
            priority: 40,
        },
        
        // Application names (common patterns)
        TokenPattern {
            regex: Regex::new(r"(?i)\b(?:ssl|ssh|http|https|ftp|dns|ntp|snmp|ldap|radius|smtp|imap|pop3|telnet|rdp|vnc|smb|netbios|dhcp|tftp|sip|h323|rtsp|rtp)\b").unwrap(),
            token_type: TokenType::AppName,
            priority: 50,
        },
        
        // Keywords
        TokenPattern {
            regex: Regex::new(r"(?i)\b(?:show|set|delete|edit|commit|request|debug|test|ping|traceroute|configure|exit|run|top|up|quit)\b").unwrap(),
            token_type: TokenType::Command,
            priority: 45,
        },
        
        // Generic numbers (lowest priority for numbers)
        TokenPattern {
            regex: Regex::new(r"\b\d+(?:,\d{3})*(?:\.\d+)?\b").unwrap(),
            token_type: TokenType::Number,
            priority: 30,
        },
    ]
});

/// Token pattern definition
struct TokenPattern {
    regex: Regex,
    token_type: TokenType,
    priority: u8,
}

// ═══════════════════════════════════════════════════════════════════════════════
// Syntax Highlighter
// ═══════════════════════════════════════════════════════════════════════════════

/// Syntax highlighter for PAN-OS CLI output
pub struct SyntaxHighlighter {
    /// Custom patterns (added to defaults)
    custom_patterns: Vec<TokenPattern>,
    
    /// Anomaly line numbers to highlight
    anomaly_lines: std::collections::HashSet<usize>,
    
    /// Annotations for specific lines
    annotations: HashMap<usize, String>,
}

impl SyntaxHighlighter {
    /// Create a new syntax highlighter
    pub fn new() -> Self {
        Self {
            custom_patterns: Vec::new(),
            anomaly_lines: std::collections::HashSet::new(),
            annotations: HashMap::new(),
        }
    }
    
    /// Mark a line as containing an anomaly
    pub fn mark_anomaly(&mut self, line: usize) {
        self.anomaly_lines.insert(line);
    }
    
    /// Add annotation to a line
    pub fn add_annotation(&mut self, line: usize, annotation: String) {
        self.annotations.insert(line, annotation);
    }
    
    /// Clear anomaly markers and annotations
    pub fn clear_markers(&mut self) {
        self.anomaly_lines.clear();
        self.annotations.clear();
    }
    
    /// Highlight output text and return segments
    pub fn highlight(&self, output: &str) -> Vec<HighlightedSegment> {
        let mut segments = Vec::new();
        
        for (line_idx, line) in output.lines().enumerate() {
            let line_num = line_idx + 1;
            let is_anomaly = self.anomaly_lines.contains(&line_num);
            let annotation = self.annotations.get(&line_num).cloned();
            
            // Tokenize the line
            let line_segments = self.tokenize_line(line, line_num, is_anomaly, annotation);
            segments.extend(line_segments);
        }
        
        segments
    }
    
    /// Tokenize a single line
    fn tokenize_line(
        &self,
        line: &str,
        line_num: usize,
        is_anomaly: bool,
        annotation: Option<String>,
    ) -> Vec<HighlightedSegment> {
        if line.is_empty() {
            return vec![HighlightedSegment {
                text: String::new(),
                token_type: TokenType::Text,
                line: line_num,
                column: 0,
                is_anomaly,
                annotation,
            }];
        }
        
        // Find all matches with their positions
        let mut matches: Vec<TokenMatch> = Vec::new();
        
        // Check default patterns
        for pattern in PATTERNS.iter() {
            for m in pattern.regex.find_iter(line) {
                matches.push(TokenMatch {
                    start: m.start(),
                    end: m.end(),
                    token_type: pattern.token_type,
                    priority: pattern.priority,
                });
            }
        }
        
        // Check custom patterns
        for pattern in &self.custom_patterns {
            for m in pattern.regex.find_iter(line) {
                matches.push(TokenMatch {
                    start: m.start(),
                    end: m.end(),
                    token_type: pattern.token_type,
                    priority: pattern.priority,
                });
            }
        }
        
        // Sort by start position, then by priority (higher first)
        matches.sort_by(|a, b| {
            a.start.cmp(&b.start)
                .then_with(|| b.priority.cmp(&a.priority))
        });
        
        // Resolve overlapping matches (higher priority wins)
        let resolved = self.resolve_overlaps(&matches);
        
        // Build segments
        let mut segments = Vec::new();
        let mut pos = 0;
        
        for token_match in &resolved {
            // Add plain text before this match
            if token_match.start > pos {
                let text = &line[pos..token_match.start];
                if !text.is_empty() {
                    segments.push(HighlightedSegment {
                        text: text.to_string(),
                        token_type: TokenType::Text,
                        line: line_num,
                        column: pos,
                        is_anomaly,
                        annotation: if pos == 0 { annotation.clone() } else { None },
                    });
                }
            }
            
            // Add the matched token
            let text = &line[token_match.start..token_match.end];
            segments.push(HighlightedSegment {
                text: text.to_string(),
                token_type: token_match.token_type,
                line: line_num,
                column: token_match.start,
                is_anomaly,
                annotation: if token_match.start == 0 { annotation.clone() } else { None },
            });
            
            pos = token_match.end;
        }
        
        // Add remaining text
        if pos < line.len() {
            let text = &line[pos..];
            if !text.is_empty() {
                segments.push(HighlightedSegment {
                    text: text.to_string(),
                    token_type: TokenType::Text,
                    line: line_num,
                    column: pos,
                    is_anomaly,
                    annotation: if pos == 0 { annotation.clone() } else { None },
                });
            }
        }
        
        // If no segments were created, add the whole line as text
        if segments.is_empty() {
            segments.push(HighlightedSegment {
                text: line.to_string(),
                token_type: TokenType::Text,
                line: line_num,
                column: 0,
                is_anomaly,
                annotation,
            });
        }
        
        segments
    }
    
    /// Resolve overlapping matches (higher priority wins)
    fn resolve_overlaps(&self, matches: &[TokenMatch]) -> Vec<TokenMatch> {
        let mut resolved: Vec<TokenMatch> = Vec::new();
        
        for m in matches {
            // Check if this match overlaps with any existing resolved match
            let overlaps = resolved.iter().any(|r| {
                m.start < r.end && m.end > r.start
            });
            
            if !overlaps {
                resolved.push(m.clone());
            }
        }
        
        // Sort by position for output
        resolved.sort_by_key(|m| m.start);
        
        resolved
    }
    
    /// Add a custom highlighting pattern
    pub fn add_pattern(&mut self, regex: &str, token_type: TokenType, priority: u8) -> Result<(), regex::Error> {
        let compiled = Regex::new(regex)?;
        self.custom_patterns.push(TokenPattern {
            regex: compiled,
            token_type,
            priority,
        });
        Ok(())
    }
    
    /// Generate HTML with syntax highlighting
    pub fn to_html(&self, output: &str) -> String {
        let segments = self.highlight(output);
        self.segments_to_html(&segments)
    }
    
    /// Convert segments to HTML
    pub fn segments_to_html(&self, segments: &[HighlightedSegment]) -> String {
        let mut html = String::new();
        html.push_str("<pre class=\"panos-output\">\n");
        
        let mut current_line = 0;
        
        for segment in segments {
            // Add line break if we're on a new line
            if segment.line > current_line {
                if current_line > 0 {
                    html.push('\n');
                }
                current_line = segment.line;
                
                // Add line number and anomaly indicator
                let line_class = if segment.is_anomaly { " anomaly-line" } else { "" };
                html.push_str(&format!(
                    "<span class=\"line-number{}\">{:>4}</span> ",
                    line_class, segment.line
                ));
            }
            
            // Add the token
            let escaped = html_escape(&segment.text);
            let class = segment.token_type.css_class();
            
            if segment.is_anomaly {
                html.push_str(&format!(
                    "<span class=\"{} anomaly\" title=\"{}\">",
                    class,
                    segment.annotation.as_deref().unwrap_or("")
                ));
            } else {
                html.push_str(&format!("<span class=\"{}\">", class));
            }
            
            html.push_str(&escaped);
            html.push_str("</span>");
        }
        
        html.push_str("\n</pre>");
        html
    }
    
    /// Generate CSS for syntax highlighting
    pub fn generate_css() -> String {
        let mut css = String::new();
        
        // Base styles
        css.push_str(r#"
.panos-output {
    font-family: 'JetBrains Mono', 'Fira Code', 'Consolas', monospace;
    font-size: 13px;
    line-height: 1.5;
    background: linear-gradient(135deg, #0f172a 0%, #1e1b4b 100%);
    color: #e2e8f0;
    padding: 1rem;
    border-radius: 8px;
    overflow-x: auto;
    border: 1px solid rgba(139, 92, 246, 0.3);
    box-shadow: 0 4px 20px rgba(0, 0, 0, 0.3), inset 0 1px 0 rgba(255, 255, 255, 0.05);
}

.line-number {
    color: #475569;
    user-select: none;
    padding-right: 1rem;
    border-right: 1px solid #334155;
    margin-right: 1rem;
}

.line-number.anomaly-line {
    color: #ef4444;
    background: rgba(239, 68, 68, 0.1);
}

.anomaly {
    background: rgba(239, 68, 68, 0.2);
    border-bottom: 2px wavy #ef4444;
    cursor: help;
}
"#);
        
        // Token styles
        let tokens = [
            (TokenType::Text, "#e2e8f0", None),
            (TokenType::Prompt, "#94a3b8", Some("font-weight: bold")),
            (TokenType::Command, "#38bdf8", Some("font-weight: bold")),
            (TokenType::Keyword, "#c084fc", None),
            (TokenType::Number, "#fbbf24", None),
            (TokenType::IpAddress, "#34d399", None),
            (TokenType::MacAddress, "#22d3d8", None),
            (TokenType::Interface, "#60a5fa", Some("font-weight: 500")),
            (TokenType::Status, "#a78bfa", None),
            (TokenType::StatusSuccess, "#22c55e", Some("font-weight: bold")),
            (TokenType::StatusWarning, "#f59e0b", Some("font-weight: bold")),
            (TokenType::StatusError, "#ef4444", Some("font-weight: bold")),
            (TokenType::Timestamp, "#94a3b8", Some("font-style: italic")),
            (TokenType::TableHeader, "#818cf8", Some("font-weight: bold")),
            (TokenType::TableSeparator, "#475569", None),
            (TokenType::CounterName, "#67e8f9", None),
            (TokenType::CounterValue, "#fde047", None),
            (TokenType::Error, "#f87171", Some("font-weight: bold")),
            (TokenType::Warning, "#fbbf24", None),
            (TokenType::Info, "#60a5fa", None),
            (TokenType::Comment, "#64748b", Some("font-style: italic")),
            (TokenType::ConfigKey, "#a78bfa", None),
            (TokenType::ConfigValue, "#4ade80", None),
            (TokenType::Percentage, "#fb923c", None),
            (TokenType::ByteSize, "#2dd4bf", None),
            (TokenType::Duration, "#c4b5fd", None),
            (TokenType::Zone, "#f472b6", Some("font-weight: 500")),
            (TokenType::PolicyName, "#818cf8", None),
            (TokenType::AppName, "#38bdf8", None),
            (TokenType::Username, "#fb7185", None),
            (TokenType::Highlight, "#fef08a", Some("background: rgba(254, 240, 138, 0.2)")),
            (TokenType::Match, "#a3e635", Some("background: rgba(163, 230, 53, 0.2)")),
        ];
        
        for (token_type, color, extra) in tokens {
            css.push_str(&format!(
                ".{} {{ color: {}; {} }}\n",
                token_type.css_class(),
                color,
                extra.unwrap_or("")
            ));
        }
        
        css
    }
    
    /// Generate inline styles (for email/PDF)
    pub fn to_html_inline(&self, output: &str) -> String {
        let segments = self.highlight(output);
        let mut html = String::new();
        
        html.push_str(r#"<pre style="font-family: 'Consolas', monospace; font-size: 13px; line-height: 1.5; background: #0f172a; color: #e2e8f0; padding: 1rem; border-radius: 8px; overflow-x: auto;">"#);
        html.push('\n');
        
        let mut current_line = 0;
        
        for segment in segments {
            if segment.line > current_line {
                if current_line > 0 {
                    html.push('\n');
                }
                current_line = segment.line;
                
                // Line number
                let line_color = if segment.is_anomaly { "#ef4444" } else { "#475569" };
                html.push_str(&format!(
                    "<span style=\"color: {}; padding-right: 1rem;\">{:>4}</span> ",
                    line_color, segment.line
                ));
            }
            
            let escaped = html_escape(&segment.text);
            let color = segment.token_type.default_color();
            
            let mut style = format!("color: {}", color);
            if segment.is_anomaly {
                style.push_str("; background: rgba(239, 68, 68, 0.2); border-bottom: 2px solid #ef4444");
            }
            
            html.push_str(&format!("<span style=\"{}\">{}</span>", style, escaped));
        }
        
        html.push_str("\n</pre>");
        html
    }
}

impl Default for SyntaxHighlighter {
    fn default() -> Self {
        Self::new()
    }
}

/// Token match result
#[derive(Clone)]
struct TokenMatch {
    start: usize,
    end: usize,
    token_type: TokenType,
    priority: u8,
}

/// Escape HTML special characters
fn html_escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

// ═══════════════════════════════════════════════════════════════════════════════
// Highlighted Output Container
// ═══════════════════════════════════════════════════════════════════════════════

/// Container for highlighted command output
#[derive(Debug, Clone)]
pub struct HighlightedOutput {
    /// Original raw output
    pub raw: String,
    
    /// Highlighted segments
    pub segments: Vec<HighlightedSegment>,
    
    /// Lines marked as anomalies
    pub anomaly_lines: Vec<usize>,
    
    /// Line count
    pub line_count: usize,
}

impl HighlightedOutput {
    /// Create from raw output
    pub fn from_raw(output: &str) -> Self {
        let highlighter = SyntaxHighlighter::new();
        let segments = highlighter.highlight(output);
        let line_count = output.lines().count();
        
        Self {
            raw: output.to_string(),
            segments,
            anomaly_lines: Vec::new(),
            line_count,
        }
    }
    
    /// Create with anomaly markers
    pub fn from_raw_with_anomalies(output: &str, anomaly_lines: &[usize]) -> Self {
        let mut highlighter = SyntaxHighlighter::new();
        for &line in anomaly_lines {
            highlighter.mark_anomaly(line);
        }
        
        let segments = highlighter.highlight(output);
        let line_count = output.lines().count();
        
        Self {
            raw: output.to_string(),
            segments,
            anomaly_lines: anomaly_lines.to_vec(),
            line_count,
        }
    }
    
    /// Get HTML representation
    pub fn to_html(&self) -> String {
        let highlighter = SyntaxHighlighter::new();
        highlighter.segments_to_html(&self.segments)
    }
    
    /// Get specific line segments
    pub fn get_line(&self, line_num: usize) -> Vec<&HighlightedSegment> {
        self.segments.iter()
            .filter(|s| s.line == line_num)
            .collect()
    }
    
    /// Get lines in a range
    pub fn get_lines(&self, start: usize, end: usize) -> Vec<&HighlightedSegment> {
        self.segments.iter()
            .filter(|s| s.line >= start && s.line <= end)
            .collect()
    }
    
    /// Get plain text for a line
    pub fn get_line_text(&self, line_num: usize) -> String {
        self.get_line(line_num)
            .iter()
            .map(|s| s.text.as_str())
            .collect()
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// Theme Support
// ═══════════════════════════════════════════════════════════════════════════════

/// Syntax highlighting theme
#[derive(Debug, Clone)]
pub struct Theme {
    /// Theme name
    pub name: String,
    
    /// Background color
    pub background: String,
    
    /// Foreground (text) color
    pub foreground: String,
    
    /// Token colors
    pub colors: HashMap<TokenType, String>,
}

impl Theme {
    /// Cyberpunk theme (default)
    pub fn cyberpunk() -> Self {
        let mut colors = HashMap::new();
        
        colors.insert(TokenType::Text, "#e2e8f0".into());
        colors.insert(TokenType::Prompt, "#94a3b8".into());
        colors.insert(TokenType::Command, "#38bdf8".into());
        colors.insert(TokenType::Keyword, "#c084fc".into());
        colors.insert(TokenType::Number, "#fbbf24".into());
        colors.insert(TokenType::IpAddress, "#34d399".into());
        colors.insert(TokenType::MacAddress, "#22d3d8".into());
        colors.insert(TokenType::Interface, "#60a5fa".into());
        colors.insert(TokenType::StatusSuccess, "#22c55e".into());
        colors.insert(TokenType::StatusWarning, "#f59e0b".into());
        colors.insert(TokenType::StatusError, "#ef4444".into());
        colors.insert(TokenType::Timestamp, "#94a3b8".into());
        colors.insert(TokenType::CounterName, "#67e8f9".into());
        colors.insert(TokenType::CounterValue, "#fde047".into());
        colors.insert(TokenType::Error, "#f87171".into());
        colors.insert(TokenType::Warning, "#fbbf24".into());
        colors.insert(TokenType::Zone, "#f472b6".into());
        colors.insert(TokenType::AppName, "#38bdf8".into());
        
        Self {
            name: "Cyberpunk".into(),
            background: "#0f172a".into(),
            foreground: "#e2e8f0".into(),
            colors,
        }
    }
    
    /// Light theme for printing
    pub fn light() -> Self {
        let mut colors = HashMap::new();
        
        colors.insert(TokenType::Text, "#1e293b".into());
        colors.insert(TokenType::Prompt, "#64748b".into());
        colors.insert(TokenType::Command, "#0369a1".into());
        colors.insert(TokenType::Keyword, "#7c3aed".into());
        colors.insert(TokenType::Number, "#d97706".into());
        colors.insert(TokenType::IpAddress, "#059669".into());
        colors.insert(TokenType::MacAddress, "#0891b2".into());
        colors.insert(TokenType::Interface, "#2563eb".into());
        colors.insert(TokenType::StatusSuccess, "#16a34a".into());
        colors.insert(TokenType::StatusWarning, "#ca8a04".into());
        colors.insert(TokenType::StatusError, "#dc2626".into());
        colors.insert(TokenType::Timestamp, "#64748b".into());
        colors.insert(TokenType::CounterName, "#0e7490".into());
        colors.insert(TokenType::CounterValue, "#ca8a04".into());
        colors.insert(TokenType::Error, "#dc2626".into());
        colors.insert(TokenType::Warning, "#d97706".into());
        colors.insert(TokenType::Zone, "#db2777".into());
        colors.insert(TokenType::AppName, "#0284c7".into());
        
        Self {
            name: "Light".into(),
            background: "#ffffff".into(),
            foreground: "#1e293b".into(),
            colors,
        }
    }
    
    /// Get color for token type
    pub fn get_color(&self, token_type: &TokenType) -> &str {
        self.colors.get(token_type)
            .map(|s| s.as_str())
            .unwrap_or(token_type.default_color())
    }
    
    /// Generate CSS for this theme
    pub fn to_css(&self) -> String {
        let mut css = String::new();
        
        css.push_str(&format!(r#"
.panos-output {{
    font-family: 'JetBrains Mono', 'Fira Code', 'Consolas', monospace;
    font-size: 13px;
    line-height: 1.5;
    background: {};
    color: {};
    padding: 1rem;
    border-radius: 8px;
    overflow-x: auto;
}}
"#, self.background, self.foreground));
        
        for (token_type, color) in &self.colors {
            css.push_str(&format!(
                ".{} {{ color: {}; }}\n",
                token_type.css_class(),
                color
            ));
        }
        
        css
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_ip_highlighting() {
        let highlighter = SyntaxHighlighter::new();
        let segments = highlighter.highlight("Source: 192.168.1.1");
        
        let ip_segment = segments.iter()
            .find(|s| s.token_type == TokenType::IpAddress);
        
        assert!(ip_segment.is_some());
        assert_eq!(ip_segment.unwrap().text, "192.168.1.1");
    }
    
    #[test]
    fn test_interface_highlighting() {
        let highlighter = SyntaxHighlighter::new();
        let segments = highlighter.highlight("Interface ethernet1/1 is up");
        
        let if_segment = segments.iter()
            .find(|s| s.token_type == TokenType::Interface);
        
        assert!(if_segment.is_some());
        assert_eq!(if_segment.unwrap().text, "ethernet1/1");
    }
    
    #[test]
    fn test_status_highlighting() {
        let highlighter = SyntaxHighlighter::new();
        let segments = highlighter.highlight("State: up and active");
        
        let success_segments: Vec<_> = segments.iter()
            .filter(|s| s.token_type == TokenType::StatusSuccess)
            .collect();
        
        assert_eq!(success_segments.len(), 2);
    }
    
    #[test]
    fn test_anomaly_marking() {
        let mut highlighter = SyntaxHighlighter::new();
        highlighter.mark_anomaly(2);
        
        let segments = highlighter.highlight("Line 1\nLine 2\nLine 3");
        
        let anomaly_segments: Vec<_> = segments.iter()
            .filter(|s| s.is_anomaly)
            .collect();
        
        assert!(!anomaly_segments.is_empty());
        assert!(anomaly_segments.iter().all(|s| s.line == 2));
    }
    
    #[test]
    fn test_html_generation() {
        let highlighter = SyntaxHighlighter::new();
        let html = highlighter.to_html("Status: up");
        
        assert!(html.contains("token-status-success"));
        assert!(html.contains("up"));
    }
    
    #[test]
    fn test_theme_css() {
        let theme = Theme::cyberpunk();
        let css = theme.to_css();
        
        assert!(css.contains(".panos-output"));
        assert!(css.contains("#0f172a")); // Background color
    }
}
