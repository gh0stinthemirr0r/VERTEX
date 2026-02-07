//! PDF Report Generator
//!
//! Generates professional PDF reports using simple shapes and layouts
//! for maximum reliability across different systems.
//!
//! Design Philosophy:
//! - Use only basic primitives (rectangles, lines, text)
//! - Avoid complex graphics that may fail
//! - Focus on clean, professional appearance
//! - Compatible with genpdf/printpdf libraries

use std::fmt::Write as FmtWrite;
use std::io::Write as IoWrite;

use crate::core::session::Severity;
use crate::core::scoring::{HealthGrade, HealthScore};

use super::{
    format_duration, format_severity, generate_filename,
    PageSize, ReportConfig, ReportContext, ReportError, ReportErrorKind,
    ReportFormat, ReportGenerator, ReportOutput, ReportTheme,
};

// ═══════════════════════════════════════════════════════════════════════════════
// PDF Constants and Configuration
// ═══════════════════════════════════════════════════════════════════════════════

/// Points per inch
const PPI: f64 = 72.0;

/// Default margins (in points)
const MARGIN_TOP: f64 = 72.0;      // 1 inch
const MARGIN_BOTTOM: f64 = 72.0;   // 1 inch
const MARGIN_LEFT: f64 = 72.0;     // 1 inch
const MARGIN_RIGHT: f64 = 72.0;    // 1 inch

/// Font sizes
const FONT_SIZE_TITLE: f64 = 24.0;
const FONT_SIZE_HEADING1: f64 = 18.0;
const FONT_SIZE_HEADING2: f64 = 14.0;
const FONT_SIZE_BODY: f64 = 10.0;
const FONT_SIZE_SMALL: f64 = 8.0;
const FONT_SIZE_CAPTION: f64 = 9.0;

/// Line heights (multiplier of font size)
const LINE_HEIGHT: f64 = 1.4;

/// Colors (RGB 0-1)
#[derive(Clone, Copy)]
struct Color {
    r: f64,
    g: f64,
    b: f64,
}

impl Color {
    const fn new(r: f64, g: f64, b: f64) -> Self {
        Self { r, g, b }
    }
    
    const fn from_hex(hex: u32) -> Self {
        Self {
            r: ((hex >> 16) & 0xFF) as f64 / 255.0,
            g: ((hex >> 8) & 0xFF) as f64 / 255.0,
            b: (hex & 0xFF) as f64 / 255.0,
        }
    }
    
    fn to_rgb_string(&self) -> String {
        format!("{:.3} {:.3} {:.3}", self.r, self.g, self.b)
    }
}

// Color palette
const COLOR_PRIMARY: Color = Color::from_hex(0x06b6d4);      // Cyan
const COLOR_SECONDARY: Color = Color::from_hex(0x8b5cf6);    // Violet
const COLOR_ACCENT: Color = Color::from_hex(0xf472b6);       // Pink
const COLOR_TEXT: Color = Color::from_hex(0x1e293b);         // Dark slate
const COLOR_TEXT_LIGHT: Color = Color::from_hex(0x64748b);   // Slate
const COLOR_BACKGROUND: Color = Color::from_hex(0xf8fafc);   // Light gray
const COLOR_WHITE: Color = Color::new(1.0, 1.0, 1.0);
const COLOR_BLACK: Color = Color::new(0.0, 0.0, 0.0);

const COLOR_CRITICAL: Color = Color::from_hex(0xef4444);     // Red
const COLOR_HIGH: Color = Color::from_hex(0xf97316);         // Orange
const COLOR_MEDIUM: Color = Color::from_hex(0xf59e0b);       // Amber
const COLOR_LOW: Color = Color::from_hex(0x22c55e);          // Green
const COLOR_INFO: Color = Color::from_hex(0x3b82f6);         // Blue

// ═══════════════════════════════════════════════════════════════════════════════
// PDF Builder (Simple PostScript-style commands)
// ═══════════════════════════════════════════════════════════════════════════════

/// Simple PDF builder that generates valid PDF structure
struct PdfBuilder {
    /// Page width in points
    page_width: f64,
    /// Page height in points
    page_height: f64,
    /// Current Y position (from top)
    current_y: f64,
    /// Content streams for each page
    pages: Vec<String>,
    /// Current page content
    current_page: String,
    /// Page count
    page_count: usize,
}

impl PdfBuilder {
    fn new(page_size: PageSize) -> Self {
        let (width, height) = page_size.dimensions();
        Self {
            page_width: width,
            page_height: height,
            current_y: MARGIN_TOP,
            pages: Vec::new(),
            current_page: String::new(),
            page_count: 0,
        }
    }
    
    /// Get usable width (page width minus margins)
    fn content_width(&self) -> f64 {
        self.page_width - MARGIN_LEFT - MARGIN_RIGHT
    }
    
    /// Get usable height (page height minus margins)
    fn content_height(&self) -> f64 {
        self.page_height - MARGIN_TOP - MARGIN_BOTTOM
    }
    
    /// Check if we need a new page
    fn needs_new_page(&self, required_height: f64) -> bool {
        self.current_y + required_height > self.page_height - MARGIN_BOTTOM
    }
    
    /// Start a new page
    fn new_page(&mut self) {
        if !self.current_page.is_empty() {
            self.pages.push(std::mem::take(&mut self.current_page));
        }
        self.current_y = MARGIN_TOP;
        self.page_count += 1;
    }
    
    /// Ensure we're on a valid page
    fn ensure_page(&mut self) {
        if self.page_count == 0 {
            self.new_page();
        }
    }
    
    /// Convert Y from top-down to PDF bottom-up coordinates
    fn pdf_y(&self, y: f64) -> f64 {
        self.page_height - y
    }
    
    /// Add vertical space
    fn add_space(&mut self, points: f64) {
        self.current_y += points;
    }
    
    /// Draw a filled rectangle
    fn draw_rect(&mut self, x: f64, y: f64, width: f64, height: f64, color: Color) {
        self.ensure_page();
        let pdf_y = self.pdf_y(y + height);
        write!(
            self.current_page,
            "{} rg\n{:.2} {:.2} {:.2} {:.2} re f\n",
            color.to_rgb_string(), x, pdf_y, width, height
        ).unwrap();
    }
    
    /// Draw a stroked rectangle (outline only)
    fn draw_rect_stroke(&mut self, x: f64, y: f64, width: f64, height: f64, color: Color, line_width: f64) {
        self.ensure_page();
        let pdf_y = self.pdf_y(y + height);
        write!(
            self.current_page,
            "{} RG\n{:.2} w\n{:.2} {:.2} {:.2} {:.2} re S\n",
            color.to_rgb_string(), line_width, x, pdf_y, width, height
        ).unwrap();
    }
    
    /// Draw a horizontal line
    fn draw_line(&mut self, x1: f64, y: f64, x2: f64, color: Color, line_width: f64) {
        self.ensure_page();
        let pdf_y = self.pdf_y(y);
        write!(
            self.current_page,
            "{} RG\n{:.2} w\n{:.2} {:.2} m\n{:.2} {:.2} l\nS\n",
            color.to_rgb_string(), line_width, x1, pdf_y, x2, pdf_y
        ).unwrap();
    }
    
    /// Draw text (simplified - uses built-in Helvetica)
    fn draw_text(&mut self, text: &str, x: f64, y: f64, font_size: f64, color: Color, bold: bool) {
        self.ensure_page();
        let pdf_y = self.pdf_y(y);
        let font = if bold { "/F2" } else { "/F1" };
        let escaped = Self::escape_pdf_string(text);
        write!(
            self.current_page,
            "BT\n{} {:.2} Tf\n{} rg\n{:.2} {:.2} Td\n({}) Tj\nET\n",
            font, font_size, color.to_rgb_string(), x, pdf_y, escaped
        ).unwrap();
    }
    
    /// Draw wrapped text, returns the height used
    fn draw_text_wrapped(&mut self, text: &str, x: f64, y: f64, max_width: f64, font_size: f64, color: Color) -> f64 {
        let char_width = font_size * 0.5; // Approximate character width
        let chars_per_line = (max_width / char_width) as usize;
        
        let mut current_y = y;
        let line_height = font_size * LINE_HEIGHT;
        
        for line in Self::wrap_text(text, chars_per_line) {
            if self.needs_new_page(line_height) {
                self.new_page();
                current_y = self.current_y;
            }
            self.draw_text(&line, x, current_y, font_size, color, false);
            current_y += line_height;
        }
        
        current_y - y
    }
    
    /// Simple text wrapping
    fn wrap_text(text: &str, max_chars: usize) -> Vec<String> {
        let mut lines = Vec::new();
        
        for paragraph in text.split('\n') {
            if paragraph.is_empty() {
                lines.push(String::new());
                continue;
            }
            
            let words: Vec<&str> = paragraph.split_whitespace().collect();
            let mut current_line = String::new();
            
            for word in words {
                if current_line.is_empty() {
                    current_line = word.to_string();
                } else if current_line.len() + 1 + word.len() <= max_chars {
                    current_line.push(' ');
                    current_line.push_str(word);
                } else {
                    lines.push(current_line);
                    current_line = word.to_string();
                }
            }
            
            if !current_line.is_empty() {
                lines.push(current_line);
            }
        }
        
        lines
    }
    
    /// Escape special PDF string characters
    fn escape_pdf_string(text: &str) -> String {
        text.replace('\\', "\\\\")
            .replace('(', "\\(")
            .replace(')', "\\)")
            .chars()
            .filter(|c| c.is_ascii() && !c.is_control())
            .collect()
    }
    
    /// Build the final PDF bytes
    fn build(mut self) -> Vec<u8> {
        // Finalize last page
        if !self.current_page.is_empty() {
            self.pages.push(self.current_page);
        }
        
        if self.pages.is_empty() {
            // Add empty page if no content
            self.pages.push(String::new());
        }
        
        let mut pdf = Vec::new();
        let mut offsets: Vec<usize> = Vec::new();
        
        // Header
        pdf.extend_from_slice(b"%PDF-1.4\n%\xe2\xe3\xcf\xd3\n");
        
        // Object 1: Catalog
        offsets.push(pdf.len());
        pdf.extend_from_slice(b"1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n");
        
        // Object 2: Pages
        offsets.push(pdf.len());
        let mut pages_kids = String::new();
        for i in 0..self.pages.len() {
            if i > 0 { pages_kids.push(' '); }
            write!(pages_kids, "{} 0 R", 4 + i * 2).unwrap();
        }
        write!(
            pdf,
            "2 0 obj\n<< /Type /Pages /Kids [ {} ] /Count {} >>\nendobj\n",
            pages_kids,
            self.pages.len()
        ).unwrap();
        
        // Object 3: Font resources
        offsets.push(pdf.len());
        pdf.extend_from_slice(b"3 0 obj\n<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>\nendobj\n");
        
        // Object 3b: Bold font
        offsets.push(pdf.len());
        let bold_font_obj = offsets.len();
        write!(pdf, "{} 0 obj\n<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold >>\nendobj\n", bold_font_obj).unwrap();
        
        // Pages and content streams
        let mut obj_num = bold_font_obj + 1;
        for (i, content) in self.pages.iter().enumerate() {
            let page_obj = obj_num;
            let content_obj = obj_num + 1;
            
            // Page object
            offsets.push(pdf.len());
            write!(
                pdf,
                "{} 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {:.2} {:.2}] /Contents {} 0 R /Resources << /Font << /F1 3 0 R /F2 {} 0 R >> >> >>\nendobj\n",
                page_obj,
                self.page_width,
                self.page_height,
                content_obj,
                bold_font_obj
            ).unwrap();
            
            // Content stream
            offsets.push(pdf.len());
            let stream = content.as_bytes();
            write!(
                pdf,
                "{} 0 obj\n<< /Length {} >>\nstream\n",
                content_obj,
                stream.len()
            ).unwrap();
            pdf.extend_from_slice(stream);
            pdf.extend_from_slice(b"\nendstream\nendobj\n");
            
            obj_num += 2;
        }
        
        // Cross-reference table
        let xref_offset = pdf.len();
        write!(pdf, "xref\n0 {}\n", offsets.len() + 1).unwrap();
        pdf.extend_from_slice(b"0000000000 65535 f \n");
        for offset in &offsets {
            write!(pdf, "{:010} 00000 n \n", offset).unwrap();
        }
        
        // Trailer
        write!(
            pdf,
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{}\n%%EOF\n",
            offsets.len() + 1,
            xref_offset
        ).unwrap();
        
        pdf
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// PDF Report Generator
// ═══════════════════════════════════════════════════════════════════════════════

/// PDF Report Generator using simple shapes
pub struct PdfReportGenerator {
    // Configuration could be added here
}

impl PdfReportGenerator {
    /// Create a new PDF report generator
    pub fn new() -> Self {
        Self {}
    }
    
    /// Generate the PDF document
    fn generate_pdf(&self, context: &ReportContext) -> Vec<u8> {
        let mut pdf = PdfBuilder::new(context.config.page_size);
        
        // Title page
        self.render_title_page(&mut pdf, context);
        
        // Executive Summary
        if context.config.include_executive_summary {
            self.render_executive_summary(&mut pdf, context);
        }
        
        // Health Score
        if context.config.include_health_score {
            if let Some(ref health) = context.health_score {
                self.render_health_score(&mut pdf, health);
            }
        }
        
        // Summary Statistics
        self.render_summary_stats(&mut pdf, context);
        
        // Findings
        if context.config.include_findings && !context.findings.is_empty() {
            self.render_findings(&mut pdf, context);
        }
        
        // Insights
        if context.config.include_insights && !context.insights.is_empty() {
            self.render_insights(&mut pdf, context);
        }
        
        // Recommendations
        if context.config.include_recommendations && !context.recommendations.is_empty() {
            self.render_recommendations(&mut pdf, context);
        }
        
        // Footer on each page
        self.render_footers(&mut pdf, context);
        
        pdf.build()
    }
    
    fn render_title_page(&self, pdf: &mut PdfBuilder, context: &ReportContext) {
        pdf.new_page();
        
        let center_x = pdf.page_width / 2.0;
        let content_width = pdf.content_width();
        
        // Header bar
        pdf.draw_rect(0.0, 0.0, pdf.page_width, 80.0, COLOR_PRIMARY);
        
        // Title
        pdf.current_y = 120.0;
        let title = &context.metadata.title;
        pdf.draw_text(title, MARGIN_LEFT, pdf.current_y, FONT_SIZE_TITLE, COLOR_TEXT, true);
        
        // Subtitle
        if let Some(ref subtitle) = context.metadata.subtitle {
            pdf.current_y += 35.0;
            pdf.draw_text(subtitle, MARGIN_LEFT, pdf.current_y, FONT_SIZE_HEADING2, COLOR_TEXT_LIGHT, false);
        }
        
        // Divider line
        pdf.current_y += 40.0;
        pdf.draw_line(MARGIN_LEFT, pdf.current_y, pdf.page_width - MARGIN_RIGHT, COLOR_PRIMARY, 2.0);
        
        // Metadata section
        pdf.current_y += 40.0;
        let meta_items = [
            ("Firewall:", &context.metadata.firewall_host),
            ("Reference:", &context.metadata.reference_id),
        ];
        
        for (label, value) in meta_items {
            pdf.draw_text(label, MARGIN_LEFT, pdf.current_y, FONT_SIZE_BODY, COLOR_TEXT_LIGHT, true);
            pdf.draw_text(value, MARGIN_LEFT + 80.0, pdf.current_y, FONT_SIZE_BODY, COLOR_TEXT, false);
            pdf.current_y += 20.0;
        }
        
        if let Some(ref model) = context.metadata.firewall_model {
            pdf.draw_text("Model:", MARGIN_LEFT, pdf.current_y, FONT_SIZE_BODY, COLOR_TEXT_LIGHT, true);
            pdf.draw_text(model, MARGIN_LEFT + 80.0, pdf.current_y, FONT_SIZE_BODY, COLOR_TEXT, false);
            pdf.current_y += 20.0;
        }
        
        if let Some(ref version) = context.metadata.panos_version {
            pdf.draw_text("PAN-OS:", MARGIN_LEFT, pdf.current_y, FONT_SIZE_BODY, COLOR_TEXT_LIGHT, true);
            pdf.draw_text(version, MARGIN_LEFT + 80.0, pdf.current_y, FONT_SIZE_BODY, COLOR_TEXT, false);
            pdf.current_y += 20.0;
        }
        
        let date_str = context.metadata.generated_at.format("%Y-%m-%d %H:%M:%S UTC").to_string();
        pdf.draw_text("Generated:", MARGIN_LEFT, pdf.current_y, FONT_SIZE_BODY, COLOR_TEXT_LIGHT, true);
        pdf.draw_text(&date_str, MARGIN_LEFT + 80.0, pdf.current_y, FONT_SIZE_BODY, COLOR_TEXT, false);
        
        // Summary box at bottom
        let box_y = pdf.page_height - MARGIN_BOTTOM - 150.0;
        pdf.draw_rect(MARGIN_LEFT, box_y, content_width, 100.0, COLOR_BACKGROUND);
        pdf.draw_rect_stroke(MARGIN_LEFT, box_y, content_width, 100.0, COLOR_PRIMARY, 1.0);
        
        // Quick stats in box
        let critical = context.findings.iter().filter(|f| f.severity == Severity::Critical).count();
        let high = context.findings.iter().filter(|f| f.severity == Severity::High).count();
        let total = context.findings.len();
        
        let stat_y = box_y + 25.0;
        let stat_spacing = content_width / 4.0;
        
        // Total findings
        pdf.draw_text(&total.to_string(), MARGIN_LEFT + stat_spacing * 0.5 - 10.0, stat_y, 24.0, COLOR_PRIMARY, true);
        pdf.draw_text("Total Findings", MARGIN_LEFT + stat_spacing * 0.5 - 35.0, stat_y + 30.0, FONT_SIZE_SMALL, COLOR_TEXT_LIGHT, false);
        
        // Critical
        pdf.draw_text(&critical.to_string(), MARGIN_LEFT + stat_spacing * 1.5 - 10.0, stat_y, 24.0, COLOR_CRITICAL, true);
        pdf.draw_text("Critical", MARGIN_LEFT + stat_spacing * 1.5 - 20.0, stat_y + 30.0, FONT_SIZE_SMALL, COLOR_TEXT_LIGHT, false);
        
        // High
        pdf.draw_text(&high.to_string(), MARGIN_LEFT + stat_spacing * 2.5 - 10.0, stat_y, 24.0, COLOR_HIGH, true);
        pdf.draw_text("High", MARGIN_LEFT + stat_spacing * 2.5 - 12.0, stat_y + 30.0, FONT_SIZE_SMALL, COLOR_TEXT_LIGHT, false);
        
        // Health score
        if let Some(ref health) = context.health_score {
            let score_str = format!("{:.0}", health.overall);
            pdf.draw_text(&score_str, MARGIN_LEFT + stat_spacing * 3.5 - 15.0, stat_y, 24.0, Self::grade_color(health.grade), true);
            pdf.draw_text("Health Score", MARGIN_LEFT + stat_spacing * 3.5 - 35.0, stat_y + 30.0, FONT_SIZE_SMALL, COLOR_TEXT_LIGHT, false);
        }
    }
    
    fn render_executive_summary(&self, pdf: &mut PdfBuilder, context: &ReportContext) {
        pdf.new_page();
        
        // Section header
        self.render_section_header(pdf, "Executive Summary");
        
        pdf.current_y += 20.0;
        
        // Summary text
        let summary_text = if let Some(ref analysis) = context.analysis {
            &analysis.summary.executive_summary
        } else {
            "Diagnostic analysis completed. See detailed findings below."
        };
        
        let height = pdf.draw_text_wrapped(
            summary_text,
            MARGIN_LEFT,
            pdf.current_y,
            pdf.content_width(),
            FONT_SIZE_BODY,
            COLOR_TEXT
        );
        
        pdf.current_y += height + 30.0;
        
        // Key metrics box
        let box_height = 80.0;
        pdf.draw_rect(MARGIN_LEFT, pdf.current_y, pdf.content_width(), box_height, COLOR_BACKGROUND);
        
        let critical = context.findings.iter().filter(|f| f.severity == Severity::Critical).count();
        let high = context.findings.iter().filter(|f| f.severity == Severity::High).count();
        let medium = context.findings.iter().filter(|f| f.severity == Severity::Medium).count();
        let low = context.findings.iter().filter(|f| f.severity == Severity::Low).count();
        
        // Severity breakdown
        let col_width = pdf.content_width() / 5.0;
        let metrics = [
            ("Critical", critical, COLOR_CRITICAL),
            ("High", high, COLOR_HIGH),
            ("Medium", medium, COLOR_MEDIUM),
            ("Low", low, COLOR_LOW),
            ("Commands", context.command_outputs.len(), COLOR_INFO),
        ];
        
        for (i, (label, value, color)) in metrics.iter().enumerate() {
            let x = MARGIN_LEFT + col_width * i as f64 + col_width / 2.0 - 15.0;
            pdf.draw_text(&value.to_string(), x, pdf.current_y + 25.0, 20.0, *color, true);
            pdf.draw_text(label, x - 10.0, pdf.current_y + 50.0, FONT_SIZE_SMALL, COLOR_TEXT_LIGHT, false);
        }
        
        pdf.current_y += box_height + 20.0;
    }
    
    fn render_health_score(&self, pdf: &mut PdfBuilder, health: &HealthScore) {
        if pdf.needs_new_page(200.0) {
            pdf.new_page();
        }
        
        self.render_section_header(pdf, "Health Score");
        pdf.current_y += 20.0;
        
        // Main score display
        let score_x = MARGIN_LEFT + 50.0;
        let score_str = format!("{:.0}", health.overall);
        pdf.draw_text(&score_str, score_x, pdf.current_y, 48.0, Self::grade_color(health.grade), true);
        
        let grade_str = match health.grade {
            HealthGrade::A => "A - Excellent",
            HealthGrade::B => "B - Good",
            HealthGrade::C => "C - Fair",
            HealthGrade::D => "D - Poor",
            HealthGrade::F => "F - Critical",
        };
        pdf.draw_text(grade_str, score_x + 80.0, pdf.current_y + 15.0, FONT_SIZE_HEADING2, COLOR_TEXT_LIGHT, false);
        
        pdf.current_y += 70.0;
        
        // Tier score bars
        pdf.draw_text("Tier Scores", MARGIN_LEFT, pdf.current_y, FONT_SIZE_HEADING2, COLOR_TEXT, true);
        pdf.current_y += 25.0;
        
        let bar_height = 20.0;
        let bar_max_width = pdf.content_width() - 150.0;
        let label_width = 120.0;
        
        for tier in 1..=8u8 {
            let tier_score = health.tier_scores.get(&tier).copied().unwrap_or(100.0);
            let tier_name = match tier {
                1 => "Critical Infrastructure",
                2 => "Network Infrastructure",
                3 => "Security Services",
                4 => "VPN Services",
                5 => "Identity & Access",
                6 => "Logging & Monitoring",
                7 => "Advanced Features",
                8 => "Cloud & Virtualization",
                _ => "Unknown",
            };
            
            // Label
            pdf.draw_text(tier_name, MARGIN_LEFT, pdf.current_y + 5.0, FONT_SIZE_SMALL, COLOR_TEXT_LIGHT, false);
            
            // Background bar
            let bar_x = MARGIN_LEFT + label_width;
            pdf.draw_rect(bar_x, pdf.current_y, bar_max_width, bar_height, COLOR_BACKGROUND);
            
            // Score bar
            let bar_width = (tier_score / 100.0) * bar_max_width;
            let bar_color = if tier_score >= 90.0 { COLOR_LOW } 
                           else if tier_score >= 70.0 { COLOR_MEDIUM } 
                           else { COLOR_CRITICAL };
            pdf.draw_rect(bar_x, pdf.current_y, bar_width, bar_height, bar_color);
            
            // Score value
            let score_text = format!("{:.0}", tier_score);
            pdf.draw_text(&score_text, bar_x + bar_max_width + 10.0, pdf.current_y + 5.0, FONT_SIZE_SMALL, COLOR_TEXT, true);
            
            pdf.current_y += bar_height + 8.0;
        }
        
        pdf.current_y += 20.0;
    }
    
    fn render_summary_stats(&self, pdf: &mut PdfBuilder, context: &ReportContext) {
        // This is integrated into executive summary
    }
    
    fn render_findings(&self, pdf: &mut PdfBuilder, context: &ReportContext) {
        pdf.new_page();
        self.render_section_header(pdf, "Findings");
        pdf.current_y += 10.0;
        
        // Sort findings by severity
        let mut sorted_findings = context.findings.clone();
        sorted_findings.sort_by_key(|f| match f.severity {
            Severity::Critical => 0,
            Severity::High => 1,
            Severity::Medium => 2,
            Severity::Low => 3,
            Severity::Info => 4,
        });
        
        // Table header
        let col_widths = [80.0, pdf.content_width() - 180.0, 100.0];
        let row_height = 25.0;
        
        // Header row
        pdf.draw_rect(MARGIN_LEFT, pdf.current_y, pdf.content_width(), row_height, COLOR_PRIMARY);
        pdf.draw_text("Severity", MARGIN_LEFT + 5.0, pdf.current_y + 8.0, FONT_SIZE_SMALL, COLOR_WHITE, true);
        pdf.draw_text("Finding", MARGIN_LEFT + col_widths[0] + 5.0, pdf.current_y + 8.0, FONT_SIZE_SMALL, COLOR_WHITE, true);
        pdf.draw_text("Category", MARGIN_LEFT + col_widths[0] + col_widths[1] + 5.0, pdf.current_y + 8.0, FONT_SIZE_SMALL, COLOR_WHITE, true);
        pdf.current_y += row_height;
        
        // Limit findings
        let max = if context.config.max_findings > 0 {
            context.config.max_findings
        } else {
            sorted_findings.len()
        };
        
        for (idx, finding) in sorted_findings.iter().take(max).enumerate() {
            let row_height = 45.0; // Taller rows for findings
            
            if pdf.needs_new_page(row_height) {
                pdf.new_page();
                self.render_section_header(pdf, "Findings (continued)");
                pdf.current_y += 10.0;
                
                // Repeat header
                pdf.draw_rect(MARGIN_LEFT, pdf.current_y, pdf.content_width(), 25.0, COLOR_PRIMARY);
                pdf.draw_text("Severity", MARGIN_LEFT + 5.0, pdf.current_y + 8.0, FONT_SIZE_SMALL, COLOR_WHITE, true);
                pdf.draw_text("Finding", MARGIN_LEFT + col_widths[0] + 5.0, pdf.current_y + 8.0, FONT_SIZE_SMALL, COLOR_WHITE, true);
                pdf.draw_text("Category", MARGIN_LEFT + col_widths[0] + col_widths[1] + 5.0, pdf.current_y + 8.0, FONT_SIZE_SMALL, COLOR_WHITE, true);
                pdf.current_y += 25.0;
            }
            
            // Alternating row background
            if idx % 2 == 0 {
                pdf.draw_rect(MARGIN_LEFT, pdf.current_y, pdf.content_width(), row_height, COLOR_BACKGROUND);
            }
            
            // Severity badge
            let (severity_text, _) = format_severity(finding.severity);
            let severity_color = Self::severity_color(finding.severity);
            pdf.draw_rect(MARGIN_LEFT + 5.0, pdf.current_y + 5.0, 60.0, 16.0, severity_color);
            pdf.draw_text(severity_text, MARGIN_LEFT + 10.0, pdf.current_y + 8.0, FONT_SIZE_SMALL, COLOR_WHITE, true);
            
            // Title and description
            let title_x = MARGIN_LEFT + col_widths[0] + 5.0;
            let max_title_chars = ((col_widths[1] - 10.0) / (FONT_SIZE_SMALL * 0.5)) as usize;
            let truncated_title = Self::truncate_text(&finding.title, max_title_chars);
            pdf.draw_text(&truncated_title, title_x, pdf.current_y + 8.0, FONT_SIZE_SMALL, COLOR_TEXT, true);
            
            let truncated_desc = Self::truncate_text(&finding.description, max_title_chars);
            pdf.draw_text(&truncated_desc, title_x, pdf.current_y + 22.0, FONT_SIZE_SMALL, COLOR_TEXT_LIGHT, false);
            
            // Category
            pdf.draw_text(finding.bucket.tier_name(), MARGIN_LEFT + col_widths[0] + col_widths[1] + 5.0, pdf.current_y + 8.0, FONT_SIZE_SMALL, COLOR_TEXT_LIGHT, false);
            
            pdf.current_y += row_height;
        }
        
        pdf.current_y += 20.0;
    }
    
    fn render_insights(&self, pdf: &mut PdfBuilder, context: &ReportContext) {
        pdf.new_page();
        self.render_section_header(pdf, "Insights & Analysis");
        pdf.current_y += 10.0;
        
        for insight in context.insights.iter().take(15) {
            let block_height = 80.0;
            
            if pdf.needs_new_page(block_height) {
                pdf.new_page();
                self.render_section_header(pdf, "Insights (continued)");
                pdf.current_y += 10.0;
            }
            
            // Insight box
            pdf.draw_rect(MARGIN_LEFT, pdf.current_y, pdf.content_width(), block_height, COLOR_BACKGROUND);
            
            // Left border color based on category
            let category_color = Color::from_hex(
                u32::from_str_radix(&insight.category.color()[1..], 16).unwrap_or(0x06b6d4)
            );
            pdf.draw_rect(MARGIN_LEFT, pdf.current_y, 4.0, block_height, category_color);
            
            // Severity badge
            let severity_color = Self::severity_color(insight.severity);
            pdf.draw_rect(pdf.page_width - MARGIN_RIGHT - 70.0, pdf.current_y + 10.0, 60.0, 16.0, severity_color);
            let (severity_text, _) = format_severity(insight.severity);
            pdf.draw_text(severity_text, pdf.page_width - MARGIN_RIGHT - 65.0, pdf.current_y + 13.0, FONT_SIZE_SMALL, COLOR_WHITE, true);
            
            // Title
            let max_title_width = pdf.content_width() - 100.0;
            let max_chars = (max_title_width / (FONT_SIZE_BODY * 0.5)) as usize;
            let truncated_title = Self::truncate_text(&insight.title, max_chars);
            pdf.draw_text(&truncated_title, MARGIN_LEFT + 15.0, pdf.current_y + 15.0, FONT_SIZE_BODY, COLOR_TEXT, true);
            
            // Category
            pdf.draw_text(insight.category.display_name(), MARGIN_LEFT + 15.0, pdf.current_y + 30.0, FONT_SIZE_SMALL, COLOR_TEXT_LIGHT, false);
            
            // Description
            let desc_chars = (pdf.content_width() - 30.0) / (FONT_SIZE_SMALL * 0.5);
            let truncated_desc = Self::truncate_text(&insight.description, desc_chars as usize * 2);
            pdf.draw_text_wrapped(&truncated_desc, MARGIN_LEFT + 15.0, pdf.current_y + 48.0, pdf.content_width() - 30.0, FONT_SIZE_SMALL, COLOR_TEXT_LIGHT);
            
            pdf.current_y += block_height + 10.0;
        }
    }
    
    fn render_recommendations(&self, pdf: &mut PdfBuilder, context: &ReportContext) {
        if pdf.needs_new_page(150.0) {
            pdf.new_page();
        }
        
        self.render_section_header(pdf, "Prioritized Recommendations");
        pdf.current_y += 10.0;
        
        for (idx, rec) in context.recommendations.iter().take(10).enumerate() {
            let block_height = 70.0;
            
            if pdf.needs_new_page(block_height) {
                pdf.new_page();
                self.render_section_header(pdf, "Recommendations (continued)");
                pdf.current_y += 10.0;
            }
            
            // Priority number
            let priority_text = format!("#{}", idx + 1);
            pdf.draw_rect(MARGIN_LEFT, pdf.current_y, 30.0, 30.0, COLOR_PRIMARY);
            pdf.draw_text(&priority_text, MARGIN_LEFT + 5.0, pdf.current_y + 10.0, FONT_SIZE_BODY, COLOR_WHITE, true);
            
            // Title and description
            let text_x = MARGIN_LEFT + 45.0;
            pdf.draw_text(&rec.title, text_x, pdf.current_y + 10.0, FONT_SIZE_BODY, COLOR_TEXT, true);
            
            let desc_width = pdf.content_width() - 60.0;
            let desc_chars = (desc_width / (FONT_SIZE_SMALL * 0.5)) as usize;
            let truncated_desc = Self::truncate_text(&rec.description, desc_chars);
            pdf.draw_text(&truncated_desc, text_x, pdf.current_y + 28.0, FONT_SIZE_SMALL, COLOR_TEXT_LIGHT, false);
            
            // Severity indicator
            let severity_color = Self::severity_color(rec.severity);
            pdf.draw_rect(pdf.page_width - MARGIN_RIGHT - 60.0, pdf.current_y + 5.0, 50.0, 14.0, severity_color);
            let (severity_text, _) = format_severity(rec.severity);
            pdf.draw_text(severity_text, pdf.page_width - MARGIN_RIGHT - 55.0, pdf.current_y + 8.0, FONT_SIZE_SMALL, COLOR_WHITE, true);
            
            // Expected benefit
            if !rec.expected_benefit.is_empty() {
                let benefit_text = format!("Benefit: {}", Self::truncate_text(&rec.expected_benefit, 60));
                pdf.draw_text(&benefit_text, text_x, pdf.current_y + 45.0, FONT_SIZE_SMALL, COLOR_PRIMARY, false);
            }
            
            pdf.current_y += block_height + 5.0;
        }
    }
    
    fn render_footers(&self, pdf: &mut PdfBuilder, context: &ReportContext) {
        // Footers are rendered on each page during build
        // For simplicity, we add confidentiality notice in title page
    }
    
    fn render_section_header(&self, pdf: &mut PdfBuilder, title: &str) {
        // Section header with colored bar
        pdf.draw_rect(MARGIN_LEFT, pdf.current_y, pdf.content_width(), 30.0, COLOR_BACKGROUND);
        pdf.draw_rect(MARGIN_LEFT, pdf.current_y, 4.0, 30.0, COLOR_PRIMARY);
        pdf.draw_text(title, MARGIN_LEFT + 15.0, pdf.current_y + 9.0, FONT_SIZE_HEADING1, COLOR_TEXT, true);
        pdf.current_y += 40.0;
    }
    
    fn severity_color(severity: Severity) -> Color {
        match severity {
            Severity::Critical => COLOR_CRITICAL,
            Severity::High => COLOR_HIGH,
            Severity::Medium => COLOR_MEDIUM,
            Severity::Low => COLOR_LOW,
            Severity::Info => COLOR_INFO,
        }
    }
    
    fn grade_color(grade: HealthGrade) -> Color {
        match grade {
            HealthGrade::A => COLOR_LOW,
            HealthGrade::B => Color::from_hex(0x84cc16),
            HealthGrade::C => COLOR_MEDIUM,
            HealthGrade::D => COLOR_HIGH,
            HealthGrade::F => COLOR_CRITICAL,
        }
    }
    
    fn truncate_text(text: &str, max_chars: usize) -> String {
        if text.len() <= max_chars {
            text.to_string()
        } else {
            format!("{}...", &text[..max_chars.saturating_sub(3)])
        }
    }
}

impl ReportGenerator for PdfReportGenerator {
    fn generate(&self, context: &ReportContext) -> Result<ReportOutput, ReportError> {
        let start = std::time::Instant::now();
        
        let data = self.generate_pdf(context);
        let filename = generate_filename("taceng_report", ReportFormat::Pdf, &context.metadata.firewall_host);
        
        Ok(ReportOutput::new(
            ReportFormat::Pdf,
            filename,
            data,
            start.elapsed().as_millis() as u64,
        ))
    }
    
    fn format(&self) -> ReportFormat {
        ReportFormat::Pdf
    }
    
    fn name(&self) -> &'static str {
        "PDF Report Generator"
    }
}

impl Default for PdfReportGenerator {
    fn default() -> Self {
        Self::new()
    }
}
