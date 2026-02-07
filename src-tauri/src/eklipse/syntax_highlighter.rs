//! EKLIPSE PAN-OS Syntax Highlighter
//!
//! Terminal-style syntax highlighting for PAN-OS CLI output.
//! Produces HTML-escaped output with span tags for styling.

use regex::Regex;
use serde::{Deserialize, Serialize};

// ═══════════════════════════════════════════════════════════════════════════════
// HIGHLIGHT TOKEN TYPES
// ═══════════════════════════════════════════════════════════════════════════════

/// Token types for syntax highlighting
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TokenType {
    /// PAN-OS commands (show, set, debug, etc.)
    Keyword,
    /// Numeric values
    Number,
    /// Percentage values
    Percent,
    /// IP addresses
    IpAddress,
    /// MAC addresses
    MacAddress,
    /// Timestamps/dates
    Timestamp,
    /// Status indicators (up, down, active, etc.)
    Status,
    /// Error/warning indicators
    Error,
    /// Success indicators
    Success,
    /// Warning indicators
    Warning,
    /// Interface names
    Interface,
    /// Zone names
    Zone,
    /// Quoted strings
    String,
    /// Comments
    Comment,
    /// Headers/labels
    Header,
    /// Separators (dashes, pipes)
    Separator,
    /// Plain text
    Text,
}

impl TokenType {
    /// Get CSS class name for this token type
    pub fn css_class(&self) -> &'static str {
        match self {
            TokenType::Keyword => "hl-keyword",
            TokenType::Number => "hl-number",
            TokenType::Percent => "hl-percent",
            TokenType::IpAddress => "hl-ip",
            TokenType::MacAddress => "hl-mac",
            TokenType::Timestamp => "hl-timestamp",
            TokenType::Status => "hl-status",
            TokenType::Error => "hl-error",
            TokenType::Success => "hl-success",
            TokenType::Warning => "hl-warning",
            TokenType::Interface => "hl-interface",
            TokenType::Zone => "hl-zone",
            TokenType::String => "hl-string",
            TokenType::Comment => "hl-comment",
            TokenType::Header => "hl-header",
            TokenType::Separator => "hl-separator",
            TokenType::Text => "hl-text",
        }
    }

    /// Get ANSI color code for terminal output
    pub fn ansi_code(&self) -> &'static str {
        match self {
            TokenType::Keyword => "\x1b[1;36m",      // Bold cyan
            TokenType::Number => "\x1b[33m",         // Yellow
            TokenType::Percent => "\x1b[1;33m",      // Bold yellow
            TokenType::IpAddress => "\x1b[35m",      // Magenta
            TokenType::MacAddress => "\x1b[35m",     // Magenta
            TokenType::Timestamp => "\x1b[90m",      // Gray
            TokenType::Status => "\x1b[1;32m",       // Bold green
            TokenType::Error => "\x1b[1;31m",        // Bold red
            TokenType::Success => "\x1b[32m",        // Green
            TokenType::Warning => "\x1b[1;33m",      // Bold yellow
            TokenType::Interface => "\x1b[34m",      // Blue
            TokenType::Zone => "\x1b[34m",           // Blue
            TokenType::String => "\x1b[32m",         // Green
            TokenType::Comment => "\x1b[90m",        // Gray
            TokenType::Header => "\x1b[1;37m",       // Bold white
            TokenType::Separator => "\x1b[90m",      // Gray
            TokenType::Text => "\x1b[0m",            // Reset
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// HIGHLIGHTER
// ═══════════════════════════════════════════════════════════════════════════════

/// PAN-OS syntax highlighter
pub struct SyntaxHighlighter {
    // Compiled regex patterns
    keyword_re: Regex,
    number_re: Regex,
    percent_re: Regex,
    ip_re: Regex,
    mac_re: Regex,
    timestamp_re: Regex,
    status_up_re: Regex,
    status_down_re: Regex,
    error_re: Regex,
    warning_re: Regex,
    interface_re: Regex,
    string_re: Regex,
}

impl Default for SyntaxHighlighter {
    fn default() -> Self {
        Self::new()
    }
}

impl SyntaxHighlighter {
    /// Create a new syntax highlighter with compiled patterns
    pub fn new() -> Self {
        Self {
            keyword_re: Regex::new(
                r"(?i)\b(show|set|debug|less|test|clear|request|configure|delete|edit|commit|run|get|admin|system)\b"
            ).unwrap(),

            number_re: Regex::new(
                r"\b(\d+(?:\.\d+)?)\b"
            ).unwrap(),

            percent_re: Regex::new(
                r"\b(\d+(?:\.\d+)?)\s*%"
            ).unwrap(),

            ip_re: Regex::new(
                r"\b(\d{1,3}\.\d{1,3}\.\d{1,3}\.\d{1,3}(?:/\d{1,2})?)\b"
            ).unwrap(),

            mac_re: Regex::new(
                r"\b([0-9a-fA-F]{2}(?::[0-9a-fA-F]{2}){5})\b"
            ).unwrap(),

            timestamp_re: Regex::new(
                r"\d{4}[/-]\d{2}[/-]\d{2}[T\s]\d{2}:\d{2}:\d{2}"
            ).unwrap(),

            status_up_re: Regex::new(
                r"(?i)\b(up|active|enabled|connected|synchronized|online|running|established|success|pass|ok|yes|true)\b"
            ).unwrap(),

            status_down_re: Regex::new(
                r"(?i)\b(down|inactive|disabled|disconnected|failed|offline|stopped|error|fail|no|false)\b"
            ).unwrap(),

            error_re: Regex::new(
                r"(?i)\b(error|critical|emergency|fatal|panic)\b"
            ).unwrap(),

            warning_re: Regex::new(
                r"(?i)\b(warning|warn|caution|alert)\b"
            ).unwrap(),

            interface_re: Regex::new(
                r"\b(ethernet\d+/\d+(?:\.\d+)?|ae\d+(?:\.\d+)?|loopback\.\d+|tunnel\.\d+|vlan\.\d+)\b"
            ).unwrap(),

            string_re: Regex::new(
                r#""([^"\\]|\\.)*"|'([^'\\]|\\.)*'"#
            ).unwrap(),
        }
    }

    /// Highlight text and return HTML with span tags
    pub fn highlight_html(&self, text: &str) -> String {
        let mut result = String::with_capacity(text.len() * 2);

        for line in text.lines() {
            let highlighted_line = self.highlight_line_html(line);
            result.push_str(&highlighted_line);
            result.push('\n');
        }

        // Remove trailing newline
        if result.ends_with('\n') {
            result.pop();
        }

        result
    }

    /// Highlight a single line to HTML
    fn highlight_line_html(&self, line: &str) -> String {
        // Check for separator lines first (all dashes or equals)
        if line.chars().all(|c| c == '-' || c == '=' || c.is_whitespace()) && line.contains('-') {
            return format!(r#"<span class="{}">{}</span>"#, TokenType::Separator.css_class(), html_escape(line));
        }

        // Check if line looks like a header (short, all-caps, no data in it).
        //
        // The original test was `all alphabetic chars are uppercase`, which is
        // true of any line whose only letters happen to be capitals — including
        // ordinary data lines like `IP: 192.168.1.1/24` and `CPU: 45.2%`. Those
        // were classified as headers and returned immediately, so their IP and
        // percentage highlighting never ran (the `test_ip_highlighting` and
        // `test_percent_highlighting` cases). Requiring the line to contain no
        // digits keeps real headers (`SYSTEM INFORMATION`) while letting
        // labelled data lines fall through to the highlighting passes.
        let alpha_count = line.chars().filter(|c| c.is_alphabetic()).count();
        if line.len() < 80
            && alpha_count >= 3
            && !line.chars().any(|c| c.is_ascii_digit())
            && line.chars().filter(|c| c.is_alphabetic()).all(|c| c.is_uppercase())
        {
            return format!(r#"<span class="{}">{}</span>"#, TokenType::Header.css_class(), html_escape(line));
        }

        let mut result = html_escape(line);

        // Apply highlighting in order of priority (most specific first)

        // Strings (quoted text)
        result = self.string_re.replace_all(&result, |caps: &regex::Captures| {
            format!(r#"<span class="{}">{}</span>"#, TokenType::String.css_class(), &caps[0])
        }).to_string();

        // Timestamps
        result = self.timestamp_re.replace_all(&result, |caps: &regex::Captures| {
            format!(r#"<span class="{}">{}</span>"#, TokenType::Timestamp.css_class(), &caps[0])
        }).to_string();

        // IP addresses (before numbers to avoid partial matches)
        result = self.ip_re.replace_all(&result, |caps: &regex::Captures| {
            format!(r#"<span class="{}">{}</span>"#, TokenType::IpAddress.css_class(), &caps[0])
        }).to_string();

        // MAC addresses
        result = self.mac_re.replace_all(&result, |caps: &regex::Captures| {
            format!(r#"<span class="{}">{}</span>"#, TokenType::MacAddress.css_class(), &caps[0])
        }).to_string();

        // Percentages (before numbers)
        result = self.percent_re.replace_all(&result, |caps: &regex::Captures| {
            format!(r#"<span class="{}">{}</span>"#, TokenType::Percent.css_class(), &caps[0])
        }).to_string();

        // Interface names
        result = self.interface_re.replace_all(&result, |caps: &regex::Captures| {
            format!(r#"<span class="{}">{}</span>"#, TokenType::Interface.css_class(), &caps[0])
        }).to_string();

        // Keywords
        result = self.keyword_re.replace_all(&result, |caps: &regex::Captures| {
            format!(r#"<span class="{}">{}</span>"#, TokenType::Keyword.css_class(), &caps[0])
        }).to_string();

        // Error indicators
        result = self.error_re.replace_all(&result, |caps: &regex::Captures| {
            format!(r#"<span class="{}">{}</span>"#, TokenType::Error.css_class(), &caps[0])
        }).to_string();

        // Warning indicators
        result = self.warning_re.replace_all(&result, |caps: &regex::Captures| {
            format!(r#"<span class="{}">{}</span>"#, TokenType::Warning.css_class(), &caps[0])
        }).to_string();

        // Success/up status
        result = self.status_up_re.replace_all(&result, |caps: &regex::Captures| {
            // Check if already wrapped in a span (from error/warning)
            if result.contains(&format!(r#"<span class="hl-">{}</span>"#, &caps[0])) {
                caps[0].to_string()
            } else {
                format!(r#"<span class="{}">{}</span>"#, TokenType::Success.css_class(), &caps[0])
            }
        }).to_string();

        // Failure/down status
        result = self.status_down_re.replace_all(&result, |caps: &regex::Captures| {
            format!(r#"<span class="{}">{}</span>"#, TokenType::Error.css_class(), &caps[0])
        }).to_string();

        // Numbers (last, to avoid interfering with IPs/MACs/percentages).
        //
        // This previously used `(?<![>\d])(\d+(?:\.\d+)?)(?![<\d/])`, but Rust's
        // `regex` crate does not support look-around — `Regex::new(...).unwrap()`
        // returned Err and **panicked on every call**. Since `highlight_html`
        // feeds `eklipse_highlight_output` and `eklipse_ssh_execute`, that was a
        // guaranteed crash the moment either was used (docs/06 A5.5).
        //
        // Same intent, expressed without look-around: skip over the spans and
        // tags emitted by the earlier passes and only number-highlight the plain
        // text between them.
        result = highlight_numbers_outside_markup(&result);

        result
    }

    /// Highlight text and return ANSI-colored output for terminals
    pub fn highlight_ansi(&self, text: &str) -> String {
        let mut result = String::with_capacity(text.len() * 2);

        for line in text.lines() {
            let highlighted_line = self.highlight_line_ansi(line);
            result.push_str(&highlighted_line);
            result.push('\n');
        }

        if result.ends_with('\n') {
            result.pop();
        }

        result
    }

    /// Highlight a single line with ANSI codes
    fn highlight_line_ansi(&self, line: &str) -> String {
        let reset = "\x1b[0m";

        // Check for separator lines
        if line.chars().all(|c| c == '-' || c == '=' || c.is_whitespace()) && line.contains('-') {
            return format!("{}{}{}", TokenType::Separator.ansi_code(), line, reset);
        }

        let mut result = line.to_string();

        // Apply highlighting patterns

        // Timestamps
        result = self.timestamp_re.replace_all(&result, |caps: &regex::Captures| {
            format!("{}{}{}", TokenType::Timestamp.ansi_code(), &caps[0], reset)
        }).to_string();

        // IP addresses
        result = self.ip_re.replace_all(&result, |caps: &regex::Captures| {
            format!("{}{}{}", TokenType::IpAddress.ansi_code(), &caps[0], reset)
        }).to_string();

        // MAC addresses
        result = self.mac_re.replace_all(&result, |caps: &regex::Captures| {
            format!("{}{}{}", TokenType::MacAddress.ansi_code(), &caps[0], reset)
        }).to_string();

        // Percentages
        result = self.percent_re.replace_all(&result, |caps: &regex::Captures| {
            format!("{}{}{}", TokenType::Percent.ansi_code(), &caps[0], reset)
        }).to_string();

        // Interface names
        result = self.interface_re.replace_all(&result, |caps: &regex::Captures| {
            format!("{}{}{}", TokenType::Interface.ansi_code(), &caps[0], reset)
        }).to_string();

        // Keywords
        result = self.keyword_re.replace_all(&result, |caps: &regex::Captures| {
            format!("{}{}{}", TokenType::Keyword.ansi_code(), &caps[0], reset)
        }).to_string();

        // Error indicators
        result = self.error_re.replace_all(&result, |caps: &regex::Captures| {
            format!("{}{}{}", TokenType::Error.ansi_code(), &caps[0], reset)
        }).to_string();

        // Warning indicators
        result = self.warning_re.replace_all(&result, |caps: &regex::Captures| {
            format!("{}{}{}", TokenType::Warning.ansi_code(), &caps[0], reset)
        }).to_string();

        // Success status
        result = self.status_up_re.replace_all(&result, |caps: &regex::Captures| {
            format!("{}{}{}", TokenType::Success.ansi_code(), &caps[0], reset)
        }).to_string();

        // Failure status
        result = self.status_down_re.replace_all(&result, |caps: &regex::Captures| {
            format!("{}{}{}", TokenType::Error.ansi_code(), &caps[0], reset)
        }).to_string();

        result
    }

    /// Get CSS styles for the highlight classes
    pub fn css_styles() -> &'static str {
        r#"
.hl-keyword { color: #00f0ff; font-weight: bold; }
.hl-number { color: #ffcc00; }
.hl-percent { color: #ffaa00; font-weight: bold; }
.hl-ip { color: #ff88ff; }
.hl-mac { color: #ff88ff; }
.hl-timestamp { color: #888888; }
.hl-status { color: #00ff88; font-weight: bold; }
.hl-error { color: #ff3366; font-weight: bold; }
.hl-success { color: #00ff88; }
.hl-warning { color: #ffaa00; }
.hl-interface { color: #6688ff; }
.hl-zone { color: #6688ff; font-style: italic; }
.hl-string { color: #88ff88; }
.hl-comment { color: #666666; font-style: italic; }
.hl-header { color: #ffffff; font-weight: bold; text-transform: uppercase; }
.hl-separator { color: #444444; }
.hl-text { color: #cccccc; }
"#
    }
}

/// HTML escape special characters
/// Highlight bare numbers in `html`, leaving existing markup untouched.
///
/// The earlier highlighting passes have already wrapped IPs, MACs, percentages
/// and statuses in `<span class="...">...</span>`. Numbers inside those spans
/// (and inside tag attributes) must not be highlighted again, or the output
/// nests spans and mangles class names.
///
/// Rust's `regex` has no look-around, so instead of asserting "not preceded by
/// `>`", this walks the string, copies every `<span>…</span>` block and every
/// bare tag through verbatim, and applies number highlighting only to the plain
/// text in between.
fn highlight_numbers_outside_markup(html: &str) -> String {
    use std::sync::OnceLock;

    static PROTECTED: OnceLock<Regex> = OnceLock::new();
    static NUMBER: OnceLock<Regex> = OnceLock::new();

    // `(?s)` so a span may contain newlines; non-greedy so spans don't merge.
    let protected = PROTECTED.get_or_init(|| {
        Regex::new(r"(?s)<span[^>]*>.*?</span>|<[^>]*>").expect("protected-region regex is valid")
    });
    let number = NUMBER.get_or_init(|| {
        Regex::new(r"\d+(?:\.\d+)?").expect("number regex is valid")
    });

    let wrap = |text: &str| -> String {
        number
            .replace_all(text, |caps: &regex::Captures| {
                format!(
                    r#"<span class="{}">{}</span>"#,
                    TokenType::Number.css_class(),
                    &caps[0]
                )
            })
            .to_string()
    };

    let mut out = String::with_capacity(html.len());
    let mut cursor = 0usize;
    for m in protected.find_iter(html) {
        out.push_str(&wrap(&html[cursor..m.start()]));
        out.push_str(m.as_str());
        cursor = m.end();
    }
    out.push_str(&wrap(&html[cursor..]));
    out
}

fn html_escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

// ═══════════════════════════════════════════════════════════════════════════════
// TAURI COMMAND
// ═══════════════════════════════════════════════════════════════════════════════

/// Highlight PAN-OS output for display
#[tauri::command]
pub fn highlight_panos_output(text: String) -> String {
    let highlighter = SyntaxHighlighter::new();
    highlighter.highlight_html(&text)
}

/// Get CSS styles for syntax highlighting
#[tauri::command]
pub fn get_highlight_styles() -> &'static str {
    SyntaxHighlighter::css_styles()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ip_highlighting() {
        let highlighter = SyntaxHighlighter::new();
        let result = highlighter.highlight_html("IP: 192.168.1.1/24");
        assert!(result.contains("hl-ip"));
        assert!(result.contains("192.168.1.1/24"));
    }

    #[test]
    fn test_keyword_highlighting() {
        let highlighter = SyntaxHighlighter::new();
        let result = highlighter.highlight_html("show system info");
        assert!(result.contains("hl-keyword"));
        assert!(result.contains("show"));
    }

    #[test]
    fn test_status_highlighting() {
        let highlighter = SyntaxHighlighter::new();
        let result = highlighter.highlight_html("Interface status: up");
        assert!(result.contains("hl-success"));
        assert!(result.contains("up"));
    }

    #[test]
    fn test_error_highlighting() {
        let highlighter = SyntaxHighlighter::new();
        let result = highlighter.highlight_html("Status: down - error");
        assert!(result.contains("hl-error"));
    }

    #[test]
    fn test_percent_highlighting() {
        let highlighter = SyntaxHighlighter::new();
        let result = highlighter.highlight_html("CPU: 45.2%");
        assert!(result.contains("hl-percent"));
    }

    #[test]
    fn test_interface_highlighting() {
        let highlighter = SyntaxHighlighter::new();
        let result = highlighter.highlight_html("ethernet1/1 state");
        assert!(result.contains("hl-interface"));
        assert!(result.contains("ethernet1/1"));
    }

    #[test]
    fn test_html_escape() {
        let highlighter = SyntaxHighlighter::new();
        let result = highlighter.highlight_html("<script>alert('xss')</script>");
        assert!(!result.contains("<script>"));
        assert!(result.contains("&lt;script&gt;"));
    }

    /// Regression: `highlight_html` used to build a look-around regex
    /// (`(?<![>\d])…`) and `.unwrap()` it. Rust's `regex` crate has no
    /// look-around, so that call returned Err and panicked on EVERY
    /// invocation — taking down `eklipse_highlight_output` and
    /// `eklipse_ssh_execute` with it. See docs/06 A5.5.
    #[test]
    fn highlight_html_does_not_panic_on_numeric_output() {
        let highlighter = SyntaxHighlighter::new();
        // Representative PAN-OS output: numbers, an IP, a percentage, a MAC,
        // an interface and a status word all in one line.
        let sample = "ethernet1/1 up 10.0.0.1/24 aa:bb:cc:dd:ee:ff 42 87.5% 2026-07-31T05:00:00";
        let out = highlighter.highlight_html(sample);
        assert!(out.contains("hl-number"), "numbers should be highlighted: {out}");
    }

    /// Numbers already wrapped by an earlier pass (IP, percent, MAC) must not be
    /// re-wrapped — that was the reason the original regex wanted look-around.
    #[test]
    fn numbers_inside_existing_spans_are_not_rehighlighted() {
        let html = r#"<span class="hl-ip">10.0.0.1</span> and bare 42"#;
        let out = highlight_numbers_outside_markup(html);

        // The protected span survives byte-for-byte…
        assert!(
            out.contains(r#"<span class="hl-ip">10.0.0.1</span>"#),
            "existing span was modified: {out}"
        );
        // …and no number span was nested inside it.
        assert!(
            !out.contains(r#"hl-ip"><span"#),
            "nested span inside protected region: {out}"
        );
        // The bare number outside markup still gets highlighted.
        assert!(out.contains(r#"<span class="hl-number">42</span>"#), "{out}");
    }

    /// Tag attributes contain digits (e.g. class names); they must be untouched.
    #[test]
    fn digits_inside_tags_are_untouched() {
        let out = highlight_numbers_outside_markup(r#"<span class="c1">x</span>"#);
        assert_eq!(out, r#"<span class="c1">x</span>"#);
    }

    /// A real all-caps header keeps its header classification.
    #[test]
    fn all_caps_header_is_still_a_header() {
        let highlighter = SyntaxHighlighter::new();
        let result = highlighter.highlight_html("SYSTEM INFORMATION");
        assert!(result.contains("hl-header"), "{result}");
    }

    /// Regression for the over-eager header heuristic: a labelled data line
    /// whose only letters are capitals must NOT be treated as a header, or the
    /// IP / percent / number passes are skipped entirely. See docs/06 A5.7.
    #[test]
    fn uppercase_labelled_data_line_is_not_a_header() {
        let highlighter = SyntaxHighlighter::new();
        for sample in ["IP: 192.168.1.1/24", "CPU: 45.2%"] {
            let result = highlighter.highlight_html(sample);
            assert!(
                !result.contains("hl-header"),
                "{sample} was misclassified as a header: {result}"
            );
        }
    }
}
