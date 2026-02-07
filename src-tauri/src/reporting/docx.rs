//! DOCX Report Generator
//!
//! Generates professional Microsoft Word documents with clean formatting,
//! proper document structure, and compatibility with the docx-rs crate.
//!
//! Design Philosophy:
//! - Clean, professional appearance suitable for enterprise
//! - Simple formatting that renders consistently
//! - Proper heading hierarchy for navigation
//! - Tables for structured data

use std::fmt::Write;
use std::io::{Cursor, Write as IoWrite};
use chrono::{DateTime, Utc};
use zip::write::{FileOptions, ZipWriter};
use zip::CompressionMethod;

use crate::core::session::Severity;
use crate::core::scoring::{HealthGrade, HealthScore};

use super::{
    format_severity, generate_filename,
    ReportConfig, ReportContext, ReportError, ReportErrorKind,
    ReportFormat, ReportGenerator, ReportOutput,
};

// ═══════════════════════════════════════════════════════════════════════════════
// OOXML Constants
// ═══════════════════════════════════════════════════════════════════════════════

/// Word namespace
const NS_W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
const NS_R: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const NS_WP: &str = "http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing";

/// Content type constants
const CONTENT_TYPE_DOCUMENT: &str = "application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml";
const CONTENT_TYPE_STYLES: &str = "application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml";
const CONTENT_TYPE_RELS: &str = "application/vnd.openxmlformats-package.relationships+xml";

/// Twips per inch (1440)
const TWIPS_PER_INCH: i32 = 1440;

/// EMUs per inch (914400)
const EMUS_PER_INCH: i32 = 914400;

// ═══════════════════════════════════════════════════════════════════════════════
// Color Definitions
// ═══════════════════════════════════════════════════════════════════════════════

/// Hex color (without #)
fn severity_color_hex(severity: Severity) -> &'static str {
    match severity {
        Severity::Critical => "DC2626",
        Severity::High => "EA580C",
        Severity::Medium => "D97706",
        Severity::Low => "16A34A",
        Severity::Info => "2563EB",
    }
}

fn grade_color_hex(grade: HealthGrade) -> &'static str {
    match grade {
        HealthGrade::A => "16A34A",
        HealthGrade::B => "65A30D",
        HealthGrade::C => "D97706",
        HealthGrade::D => "EA580C",
        HealthGrade::F => "DC2626",
    }
}

// Brand colors
const COLOR_PRIMARY: &str = "0891B2";      // Cyan-600
const COLOR_SECONDARY: &str = "7C3AED";    // Violet-600
const COLOR_ACCENT: &str = "DB2777";       // Pink-600
const COLOR_TEXT: &str = "1E293B";         // Slate-800
const COLOR_TEXT_LIGHT: &str = "64748B";   // Slate-500
const COLOR_BACKGROUND: &str = "F1F5F9";   // Slate-100

// ═══════════════════════════════════════════════════════════════════════════════
// DOCX Builder
// ═══════════════════════════════════════════════════════════════════════════════

/// Builder for DOCX documents
struct DocxBuilder {
    /// Document body content (XML)
    body: String,
    /// Paragraph count (for IDs)
    para_count: usize,
}

impl DocxBuilder {
    fn new() -> Self {
        Self {
            body: String::new(),
            para_count: 0,
        }
    }
    
    /// Add a heading
    fn add_heading(&mut self, text: &str, level: u8) {
        let style = match level {
            1 => "Heading1",
            2 => "Heading2",
            3 => "Heading3",
            _ => "Heading4",
        };
        
        self.para_count += 1;
        write!(
            self.body,
            r#"<w:p><w:pPr><w:pStyle w:val="{}"/></w:pPr><w:r><w:t>{}</w:t></w:r></w:p>"#,
            style,
            Self::escape_xml(text)
        ).unwrap();
    }
    
    /// Add a paragraph with optional formatting
    fn add_paragraph(&mut self, text: &str, bold: bool, color: Option<&str>, size: Option<u32>) {
        self.para_count += 1;
        let mut run_props = String::new();
        
        if bold {
            run_props.push_str("<w:b/>");
        }
        if let Some(c) = color {
            write!(run_props, r#"<w:color w:val="{}"/>"#, c).unwrap();
        }
        if let Some(s) = size {
            // Size is in half-points
            write!(run_props, r#"<w:sz w:val="{}"/><w:szCs w:val="{}"/>"#, s, s).unwrap();
        }
        
        let rpr = if run_props.is_empty() {
            String::new()
        } else {
            format!("<w:rPr>{}</w:rPr>", run_props)
        };
        
        // Handle line breaks in text
        let escaped = Self::escape_xml(text);
        let with_breaks = escaped.replace('\n', r#"</w:t><w:br/><w:t>"#);
        
        write!(
            self.body,
            r#"<w:p><w:r>{}<w:t xml:space="preserve">{}</w:t></w:r></w:p>"#,
            rpr,
            with_breaks
        ).unwrap();
    }
    
    /// Add a paragraph with multiple styled runs
    fn add_styled_paragraph(&mut self, runs: &[StyledRun]) {
        self.para_count += 1;
        self.body.push_str("<w:p>");
        
        for run in runs {
            let mut run_props = String::new();
            
            if run.bold {
                run_props.push_str("<w:b/>");
            }
            if run.italic {
                run_props.push_str("<w:i/>");
            }
            if let Some(ref c) = run.color {
                write!(run_props, r#"<w:color w:val="{}"/>"#, c).unwrap();
            }
            if let Some(s) = run.size {
                write!(run_props, r#"<w:sz w:val="{}"/><w:szCs w:val="{}"/>"#, s, s).unwrap();
            }
            
            let rpr = if run_props.is_empty() {
                String::new()
            } else {
                format!("<w:rPr>{}</w:rPr>", run_props)
            };
            
            write!(
                self.body,
                r#"<w:r>{}<w:t xml:space="preserve">{}</w:t></w:r>"#,
                rpr,
                Self::escape_xml(&run.text)
            ).unwrap();
        }
        
        self.body.push_str("</w:p>");
    }
    
    /// Add an empty paragraph (spacing)
    fn add_space(&mut self) {
        self.para_count += 1;
        self.body.push_str("<w:p/>");
    }
    
    /// Add a horizontal rule
    fn add_horizontal_rule(&mut self) {
        self.para_count += 1;
        self.body.push_str(
            r#"<w:p><w:pPr><w:pBdr><w:bottom w:val="single" w:sz="6" w:space="1" w:color="auto"/></w:pBdr></w:pPr></w:p>"#
        );
    }
    
    /// Start a table
    fn start_table(&mut self, col_widths: &[i32]) {
        self.body.push_str("<w:tbl><w:tblPr>");
        self.body.push_str(r#"<w:tblStyle w:val="TableGrid"/>"#);
        self.body.push_str(r#"<w:tblW w:w="0" w:type="auto"/>"#);
        self.body.push_str(r#"<w:tblBorders>"#);
        self.body.push_str(r#"<w:top w:val="single" w:sz="4" w:space="0" w:color="CCCCCC"/>"#);
        self.body.push_str(r#"<w:left w:val="single" w:sz="4" w:space="0" w:color="CCCCCC"/>"#);
        self.body.push_str(r#"<w:bottom w:val="single" w:sz="4" w:space="0" w:color="CCCCCC"/>"#);
        self.body.push_str(r#"<w:right w:val="single" w:sz="4" w:space="0" w:color="CCCCCC"/>"#);
        self.body.push_str(r#"<w:insideH w:val="single" w:sz="4" w:space="0" w:color="CCCCCC"/>"#);
        self.body.push_str(r#"<w:insideV w:val="single" w:sz="4" w:space="0" w:color="CCCCCC"/>"#);
        self.body.push_str(r#"</w:tblBorders>"#);
        self.body.push_str("</w:tblPr>");
        
        // Grid columns
        self.body.push_str("<w:tblGrid>");
        for width in col_widths {
            write!(self.body, r#"<w:gridCol w:w="{}"/>"#, width).unwrap();
        }
        self.body.push_str("</w:tblGrid>");
    }
    
    /// Add a table row
    fn add_table_row(&mut self, cells: &[TableCell], is_header: bool) {
        self.body.push_str("<w:tr>");
        
        if is_header {
            self.body.push_str("<w:trPr><w:tblHeader/></w:trPr>");
        }
        
        for cell in cells {
            self.body.push_str("<w:tc><w:tcPr>");
            
            // Cell width
            if let Some(width) = cell.width {
                write!(self.body, r#"<w:tcW w:w="{}" w:type="dxa"/>"#, width).unwrap();
            }
            
            // Background color
            if let Some(ref bg) = cell.background {
                write!(self.body, r#"<w:shd w:val="clear" w:color="auto" w:fill="{}"/>"#, bg).unwrap();
            }
            
            // Vertical alignment
            self.body.push_str(r#"<w:vAlign w:val="center"/>"#);
            
            self.body.push_str("</w:tcPr>");
            
            // Cell content
            self.body.push_str("<w:p>");
            
            // Paragraph properties for centering if header
            if is_header {
                self.body.push_str(r#"<w:pPr><w:jc w:val="center"/></w:pPr>"#);
            }
            
            // Run with content
            let mut run_props = String::new();
            if cell.bold || is_header {
                run_props.push_str("<w:b/>");
            }
            if let Some(ref c) = cell.color {
                write!(run_props, r#"<w:color w:val="{}"/>"#, c).unwrap();
            }
            if let Some(s) = cell.font_size {
                write!(run_props, r#"<w:sz w:val="{}"/><w:szCs w:val="{}"/>"#, s, s).unwrap();
            }
            
            let rpr = if run_props.is_empty() {
                String::new()
            } else {
                format!("<w:rPr>{}</w:rPr>", run_props)
            };
            
            write!(
                self.body,
                r#"<w:r>{}<w:t xml:space="preserve">{}</w:t></w:r>"#,
                rpr,
                Self::escape_xml(&cell.text)
            ).unwrap();
            
            self.body.push_str("</w:p></w:tc>");
        }
        
        self.body.push_str("</w:tr>");
    }
    
    /// End a table
    fn end_table(&mut self) {
        self.body.push_str("</w:tbl>");
    }
    
    /// Add a bulleted list item
    fn add_bullet(&mut self, text: &str, level: u8) {
        self.para_count += 1;
        write!(
            self.body,
            r#"<w:p><w:pPr><w:pStyle w:val="ListParagraph"/><w:numPr><w:ilvl w:val="{}"/><w:numId w:val="1"/></w:numPr></w:pPr><w:r><w:t>{}</w:t></w:r></w:p>"#,
            level,
            Self::escape_xml(text)
        ).unwrap();
    }
    
    /// Add a numbered list item
    fn add_numbered(&mut self, text: &str, level: u8) {
        self.para_count += 1;
        write!(
            self.body,
            r#"<w:p><w:pPr><w:pStyle w:val="ListParagraph"/><w:numPr><w:ilvl w:val="{}"/><w:numId w:val="2"/></w:numPr></w:pPr><w:r><w:t>{}</w:t></w:r></w:p>"#,
            level,
            Self::escape_xml(text)
        ).unwrap();
    }
    
    /// Escape XML special characters
    fn escape_xml(text: &str) -> String {
        text.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
            .replace('\'', "&apos;")
    }
    
    /// Build the complete DOCX file
    fn build(self, metadata: &DocxMetadata) -> Result<Vec<u8>, std::io::Error> {
        let mut buffer = Cursor::new(Vec::new());
        let mut zip = ZipWriter::new(&mut buffer);
        
        let options = FileOptions::default()
            .compression_method(CompressionMethod::Deflated)
            .unix_permissions(0o644);
        
        // [Content_Types].xml
        zip.start_file("[Content_Types].xml", options)?;
        zip.write_all(self.content_types().as_bytes())?;
        
        // _rels/.rels
        zip.start_file("_rels/.rels", options)?;
        zip.write_all(self.root_rels().as_bytes())?;
        
        // word/_rels/document.xml.rels
        zip.start_file("word/_rels/document.xml.rels", options)?;
        zip.write_all(self.document_rels().as_bytes())?;
        
        // word/document.xml
        zip.start_file("word/document.xml", options)?;
        zip.write_all(self.document_xml().as_bytes())?;
        
        // word/styles.xml
        zip.start_file("word/styles.xml", options)?;
        zip.write_all(self.styles_xml().as_bytes())?;
        
        // word/numbering.xml
        zip.start_file("word/numbering.xml", options)?;
        zip.write_all(self.numbering_xml().as_bytes())?;
        
        // docProps/core.xml
        zip.start_file("docProps/core.xml", options)?;
        zip.write_all(self.core_props(metadata).as_bytes())?;
        
        // docProps/app.xml
        zip.start_file("docProps/app.xml", options)?;
        zip.write_all(self.app_props().as_bytes())?;
        
        zip.finish()?;
        drop(zip);

        Ok(buffer.into_inner())
    }
    
    fn content_types(&self) -> String {
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
    <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
    <Default Extension="xml" ContentType="application/xml"/>
    <Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/>
    <Override PartName="/word/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml"/>
    <Override PartName="/word/numbering.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.numbering+xml"/>
    <Override PartName="/docProps/core.xml" ContentType="application/vnd.openxmlformats-package.core-properties+xml"/>
    <Override PartName="/docProps/app.xml" ContentType="application/vnd.openxmlformats-officedocument.extended-properties+xml"/>
</Types>"#.to_string()
    }
    
    fn root_rels(&self) -> String {
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
    <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/>
    <Relationship Id="rId2" Type="http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties" Target="docProps/core.xml"/>
    <Relationship Id="rId3" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/extended-properties" Target="docProps/app.xml"/>
</Relationships>"#.to_string()
    }
    
    fn document_rels(&self) -> String {
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
    <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/>
    <Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/numbering" Target="numbering.xml"/>
</Relationships>"#.to_string()
    }
    
    fn document_xml(&self) -> String {
        format!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" 
            xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">
    <w:body>
        {}
        <w:sectPr>
            <w:pgSz w:w="12240" w:h="15840"/>
            <w:pgMar w:top="1440" w:right="1440" w:bottom="1440" w:left="1440" w:header="720" w:footer="720" w:gutter="0"/>
            <w:cols w:space="720"/>
            <w:docGrid w:linePitch="360"/>
        </w:sectPr>
    </w:body>
</w:document>"#,
            self.body
        )
    }
    
    fn styles_xml(&self) -> String {
        format!(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:styles xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
    <w:docDefaults>
        <w:rPrDefault>
            <w:rPr>
                <w:rFonts w:ascii="Calibri" w:eastAsia="Calibri" w:hAnsi="Calibri" w:cs="Calibri"/>
                <w:sz w:val="22"/>
                <w:szCs w:val="22"/>
                <w:lang w:val="en-US"/>
            </w:rPr>
        </w:rPrDefault>
        <w:pPrDefault>
            <w:pPr>
                <w:spacing w:after="160" w:line="259" w:lineRule="auto"/>
            </w:pPr>
        </w:pPrDefault>
    </w:docDefaults>
    
    <w:style w:type="paragraph" w:styleId="Normal" w:default="1">
        <w:name w:val="Normal"/>
        <w:qFormat/>
    </w:style>
    
    <w:style w:type="paragraph" w:styleId="Heading1">
        <w:name w:val="heading 1"/>
        <w:basedOn w:val="Normal"/>
        <w:next w:val="Normal"/>
        <w:qFormat/>
        <w:pPr>
            <w:keepNext/>
            <w:keepLines/>
            <w:spacing w:before="480" w:after="120"/>
            <w:outlineLvl w:val="0"/>
        </w:pPr>
        <w:rPr>
            <w:rFonts w:ascii="Calibri Light" w:hAnsi="Calibri Light"/>
            <w:b/>
            <w:color w:val="{color_primary}"/>
            <w:sz w:val="48"/>
            <w:szCs w:val="48"/>
        </w:rPr>
    </w:style>
    
    <w:style w:type="paragraph" w:styleId="Heading2">
        <w:name w:val="heading 2"/>
        <w:basedOn w:val="Normal"/>
        <w:next w:val="Normal"/>
        <w:qFormat/>
        <w:pPr>
            <w:keepNext/>
            <w:keepLines/>
            <w:spacing w:before="360" w:after="80"/>
            <w:outlineLvl w:val="1"/>
        </w:pPr>
        <w:rPr>
            <w:rFonts w:ascii="Calibri Light" w:hAnsi="Calibri Light"/>
            <w:b/>
            <w:color w:val="{color_secondary}"/>
            <w:sz w:val="32"/>
            <w:szCs w:val="32"/>
        </w:rPr>
    </w:style>
    
    <w:style w:type="paragraph" w:styleId="Heading3">
        <w:name w:val="heading 3"/>
        <w:basedOn w:val="Normal"/>
        <w:next w:val="Normal"/>
        <w:qFormat/>
        <w:pPr>
            <w:keepNext/>
            <w:keepLines/>
            <w:spacing w:before="280" w:after="80"/>
            <w:outlineLvl w:val="2"/>
        </w:pPr>
        <w:rPr>
            <w:b/>
            <w:color w:val="{color_text}"/>
            <w:sz w:val="26"/>
            <w:szCs w:val="26"/>
        </w:rPr>
    </w:style>
    
    <w:style w:type="paragraph" w:styleId="ListParagraph">
        <w:name w:val="List Paragraph"/>
        <w:basedOn w:val="Normal"/>
        <w:qFormat/>
        <w:pPr>
            <w:ind w:left="720"/>
            <w:contextualSpacing/>
        </w:pPr>
    </w:style>
    
    <w:style w:type="table" w:styleId="TableGrid">
        <w:name w:val="Table Grid"/>
        <w:basedOn w:val="TableNormal"/>
        <w:tblPr>
            <w:tblBorders>
                <w:top w:val="single" w:sz="4" w:space="0" w:color="auto"/>
                <w:left w:val="single" w:sz="4" w:space="0" w:color="auto"/>
                <w:bottom w:val="single" w:sz="4" w:space="0" w:color="auto"/>
                <w:right w:val="single" w:sz="4" w:space="0" w:color="auto"/>
                <w:insideH w:val="single" w:sz="4" w:space="0" w:color="auto"/>
                <w:insideV w:val="single" w:sz="4" w:space="0" w:color="auto"/>
            </w:tblBorders>
        </w:tblPr>
    </w:style>
</w:styles>"#,
            color_primary = COLOR_PRIMARY,
            color_secondary = COLOR_SECONDARY,
            color_text = COLOR_TEXT
        )
    }
    
    fn numbering_xml(&self) -> String {
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:numbering xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
    <w:abstractNum w:abstractNumId="0">
        <w:nsid w:val="12345678"/>
        <w:multiLevelType w:val="hybridMultilevel"/>
        <w:lvl w:ilvl="0">
            <w:start w:val="1"/>
            <w:numFmt w:val="bullet"/>
            <w:lvlText w:val="•"/>
            <w:lvlJc w:val="left"/>
            <w:pPr><w:ind w:left="720" w:hanging="360"/></w:pPr>
            <w:rPr><w:rFonts w:ascii="Symbol" w:hAnsi="Symbol" w:hint="default"/></w:rPr>
        </w:lvl>
        <w:lvl w:ilvl="1">
            <w:start w:val="1"/>
            <w:numFmt w:val="bullet"/>
            <w:lvlText w:val="○"/>
            <w:lvlJc w:val="left"/>
            <w:pPr><w:ind w:left="1440" w:hanging="360"/></w:pPr>
        </w:lvl>
    </w:abstractNum>
    <w:abstractNum w:abstractNumId="1">
        <w:nsid w:val="87654321"/>
        <w:multiLevelType w:val="hybridMultilevel"/>
        <w:lvl w:ilvl="0">
            <w:start w:val="1"/>
            <w:numFmt w:val="decimal"/>
            <w:lvlText w:val="%1."/>
            <w:lvlJc w:val="left"/>
            <w:pPr><w:ind w:left="720" w:hanging="360"/></w:pPr>
        </w:lvl>
        <w:lvl w:ilvl="1">
            <w:start w:val="1"/>
            <w:numFmt w:val="lowerLetter"/>
            <w:lvlText w:val="%2."/>
            <w:lvlJc w:val="left"/>
            <w:pPr><w:ind w:left="1440" w:hanging="360"/></w:pPr>
        </w:lvl>
    </w:abstractNum>
    <w:num w:numId="1"><w:abstractNumId w:val="0"/></w:num>
    <w:num w:numId="2"><w:abstractNumId w:val="1"/></w:num>
</w:numbering>"#.to_string()
    }
    
    fn core_props(&self, metadata: &DocxMetadata) -> String {
        format!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties"
                   xmlns:dc="http://purl.org/dc/elements/1.1/"
                   xmlns:dcterms="http://purl.org/dc/terms/"
                   xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">
    <dc:title>{}</dc:title>
    <dc:creator>{}</dc:creator>
    <dc:description>{}</dc:description>
    <dcterms:created xsi:type="dcterms:W3CDTF">{}</dcterms:created>
    <dcterms:modified xsi:type="dcterms:W3CDTF">{}</dcterms:modified>
</cp:coreProperties>"#,
            Self::escape_xml(&metadata.title),
            Self::escape_xml(&metadata.author),
            Self::escape_xml(&metadata.description),
            metadata.created.format("%Y-%m-%dT%H:%M:%SZ"),
            metadata.created.format("%Y-%m-%dT%H:%M:%SZ")
        )
    }
    
    fn app_props(&self) -> String {
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Properties xmlns="http://schemas.openxmlformats.org/officeDocument/2006/extended-properties">
    <Application>PA-TACENG Report Generator</Application>
    <AppVersion>1.0</AppVersion>
</Properties>"#.to_string()
    }
}

/// Document metadata
struct DocxMetadata {
    title: String,
    author: String,
    description: String,
    created: DateTime<Utc>,
}

/// Styled text run
struct StyledRun {
    text: String,
    bold: bool,
    italic: bool,
    color: Option<String>,
    size: Option<u32>,
}

impl StyledRun {
    fn new(text: &str) -> Self {
        Self {
            text: text.to_string(),
            bold: false,
            italic: false,
            color: None,
            size: None,
        }
    }
    
    fn bold(mut self) -> Self {
        self.bold = true;
        self
    }
    
    fn color(mut self, c: &str) -> Self {
        self.color = Some(c.to_string());
        self
    }
    
    fn size(mut self, s: u32) -> Self {
        self.size = Some(s);
        self
    }
}

/// Table cell
struct TableCell {
    text: String,
    bold: bool,
    color: Option<String>,
    background: Option<String>,
    font_size: Option<u32>,
    width: Option<i32>,
}

impl TableCell {
    fn new(text: &str) -> Self {
        Self {
            text: text.to_string(),
            bold: false,
            color: None,
            background: None,
            font_size: None,
            width: None,
        }
    }
    
    fn bold(mut self) -> Self {
        self.bold = true;
        self
    }
    
    fn color(mut self, c: &str) -> Self {
        self.color = Some(c.to_string());
        self
    }
    
    fn background(mut self, c: &str) -> Self {
        self.background = Some(c.to_string());
        self
    }
    
    fn width(mut self, w: i32) -> Self {
        self.width = Some(w);
        self
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// DOCX Report Generator
// ═══════════════════════════════════════════════════════════════════════════════

/// DOCX Report Generator
pub struct DocxReportGenerator {
    // Configuration could be added here
}

impl DocxReportGenerator {
    /// Create a new DOCX report generator
    pub fn new() -> Self {
        Self {}
    }
    
    /// Generate the DOCX document
    fn generate_docx(&self, context: &ReportContext) -> Result<Vec<u8>, ReportError> {
        let mut doc = DocxBuilder::new();
        
        // Title page content
        self.render_title(&mut doc, context);
        
        // Executive Summary
        if context.config.include_executive_summary {
            self.render_executive_summary(&mut doc, context);
        }
        
        // Health Score
        if context.config.include_health_score {
            if let Some(ref health) = context.health_score {
                self.render_health_score(&mut doc, health);
            }
        }
        
        // Findings
        if context.config.include_findings && !context.findings.is_empty() {
            self.render_findings(&mut doc, context);
        }
        
        // Insights
        if context.config.include_insights && !context.insights.is_empty() {
            self.render_insights(&mut doc, context);
        }
        
        // Recommendations
        if context.config.include_recommendations && !context.recommendations.is_empty() {
            self.render_recommendations(&mut doc, context);
        }
        
        // Footer
        self.render_footer(&mut doc, context);
        
        // Build document
        let metadata = DocxMetadata {
            title: context.metadata.title.clone(),
            author: context.metadata.author.clone(),
            description: format!("Diagnostic report for {}", context.metadata.firewall_host),
            created: context.metadata.generated_at,
        };
        
        doc.build(&metadata).map_err(|e| ReportError {
            message: format!("Failed to build DOCX: {}", e),
            kind: ReportErrorKind::DocumentError,
            source: None,
        })
    }
    
    fn render_title(&self, doc: &mut DocxBuilder, context: &ReportContext) {
        doc.add_heading(&context.metadata.title, 1);
        
        if let Some(ref subtitle) = context.metadata.subtitle {
            doc.add_paragraph(subtitle, false, Some(COLOR_TEXT_LIGHT), Some(28));
        }
        
        doc.add_horizontal_rule();
        doc.add_space();
        
        // Metadata table
        let col_widths = vec![2500, 6000];
        doc.start_table(&col_widths);
        
        doc.add_table_row(&[
            TableCell::new("Firewall").bold().background(COLOR_BACKGROUND),
            TableCell::new(&context.metadata.firewall_host),
        ], false);
        
        if let Some(ref model) = context.metadata.firewall_model {
            doc.add_table_row(&[
                TableCell::new("Model").bold().background(COLOR_BACKGROUND),
                TableCell::new(model),
            ], false);
        }
        
        if let Some(ref version) = context.metadata.panos_version {
            doc.add_table_row(&[
                TableCell::new("PAN-OS Version").bold().background(COLOR_BACKGROUND),
                TableCell::new(version),
            ], false);
        }
        
        doc.add_table_row(&[
            TableCell::new("Report Generated").bold().background(COLOR_BACKGROUND),
            TableCell::new(&context.metadata.generated_at.format("%Y-%m-%d %H:%M:%S UTC").to_string()),
        ], false);
        
        doc.add_table_row(&[
            TableCell::new("Reference ID").bold().background(COLOR_BACKGROUND),
            TableCell::new(&context.metadata.reference_id),
        ], false);
        
        doc.end_table();
        doc.add_space();
    }
    
    fn render_executive_summary(&self, doc: &mut DocxBuilder, context: &ReportContext) {
        doc.add_heading("Executive Summary", 2);
        
        let summary_text = if let Some(ref analysis) = context.analysis {
            &analysis.summary.executive_summary
        } else {
            "Diagnostic analysis completed. See detailed findings below."
        };
        
        doc.add_paragraph(summary_text, false, None, None);
        
        // Quick stats
        let critical = context.findings.iter().filter(|f| f.severity == Severity::Critical).count();
        let high = context.findings.iter().filter(|f| f.severity == Severity::High).count();
        let medium = context.findings.iter().filter(|f| f.severity == Severity::Medium).count();
        let low = context.findings.iter().filter(|f| f.severity == Severity::Low).count();
        
        doc.add_space();
        doc.add_heading("Summary Statistics", 3);
        
        let col_widths = vec![2000, 1500, 1500, 1500, 1500];
        doc.start_table(&col_widths);
        
        doc.add_table_row(&[
            TableCell::new("Total Findings").bold().background(COLOR_PRIMARY).color("FFFFFF"),
            TableCell::new("Critical").bold().background(severity_color_hex(Severity::Critical)).color("FFFFFF"),
            TableCell::new("High").bold().background(severity_color_hex(Severity::High)).color("FFFFFF"),
            TableCell::new("Medium").bold().background(severity_color_hex(Severity::Medium)).color("FFFFFF"),
            TableCell::new("Low").bold().background(severity_color_hex(Severity::Low)).color("FFFFFF"),
        ], true);
        
        doc.add_table_row(&[
            TableCell::new(&context.findings.len().to_string()).bold(),
            TableCell::new(&critical.to_string()),
            TableCell::new(&high.to_string()),
            TableCell::new(&medium.to_string()),
            TableCell::new(&low.to_string()),
        ], false);
        
        doc.end_table();
        doc.add_space();
    }
    
    fn render_health_score(&self, doc: &mut DocxBuilder, health: &HealthScore) {
        doc.add_heading("Health Score", 2);
        
        let grade_str = match health.grade {
            HealthGrade::A => "A - Excellent",
            HealthGrade::B => "B - Good",
            HealthGrade::C => "C - Fair",
            HealthGrade::D => "D - Poor",
            HealthGrade::F => "F - Critical",
        };
        
        let score_text = format!("{:.0} - {}", health.overall, grade_str);
        doc.add_styled_paragraph(&[
            StyledRun::new("Overall Score: ").bold(),
            StyledRun::new(&score_text).bold().color(grade_color_hex(health.grade)).size(28),
        ]);
        
        doc.add_space();
        doc.add_heading("Tier Scores", 3);
        
        let col_widths = vec![4000, 2000, 2000];
        doc.start_table(&col_widths);
        
        doc.add_table_row(&[
            TableCell::new("Tier").bold().background(COLOR_PRIMARY).color("FFFFFF"),
            TableCell::new("Score").bold().background(COLOR_PRIMARY).color("FFFFFF"),
            TableCell::new("Status").bold().background(COLOR_PRIMARY).color("FFFFFF"),
        ], true);
        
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
            
            let status = if tier_score >= 90.0 { "Healthy" }
                        else if tier_score >= 70.0 { "Warning" }
                        else { "Critical" };
            
            let status_color = if tier_score >= 90.0 { severity_color_hex(Severity::Low) }
                              else if tier_score >= 70.0 { severity_color_hex(Severity::Medium) }
                              else { severity_color_hex(Severity::Critical) };
            
            doc.add_table_row(&[
                TableCell::new(tier_name),
                TableCell::new(&format!("{:.0}", tier_score)),
                TableCell::new(status).color(status_color).bold(),
            ], false);
        }
        
        doc.end_table();
        doc.add_space();
    }
    
    fn render_findings(&self, doc: &mut DocxBuilder, context: &ReportContext) {
        doc.add_heading("Findings", 2);
        
        // Sort findings by severity
        let mut sorted_findings = context.findings.clone();
        sorted_findings.sort_by_key(|f| match f.severity {
            Severity::Critical => 0,
            Severity::High => 1,
            Severity::Medium => 2,
            Severity::Low => 3,
            Severity::Info => 4,
        });
        
        let col_widths = vec![1500, 4500, 2500];
        doc.start_table(&col_widths);
        
        doc.add_table_row(&[
            TableCell::new("Severity").bold().background(COLOR_PRIMARY).color("FFFFFF"),
            TableCell::new("Finding").bold().background(COLOR_PRIMARY).color("FFFFFF"),
            TableCell::new("Category").bold().background(COLOR_PRIMARY).color("FFFFFF"),
        ], true);
        
        let max = if context.config.max_findings > 0 {
            context.config.max_findings
        } else {
            sorted_findings.len()
        };
        
        for finding in sorted_findings.iter().take(max) {
            let (severity_text, _) = format_severity(finding.severity);
            
            doc.add_table_row(&[
                TableCell::new(severity_text)
                    .bold()
                    .color("FFFFFF")
                    .background(severity_color_hex(finding.severity)),
                TableCell::new(&format!("{}\n{}", finding.title, finding.description)),
                TableCell::new(finding.bucket.tier_name()),
            ], false);
        }
        
        doc.end_table();
        doc.add_space();
        
        // Detailed findings with recommendations
        doc.add_heading("Finding Details", 3);
        
        for (idx, finding) in sorted_findings.iter().take(max.min(20)).enumerate() {
            let (severity_text, _) = format_severity(finding.severity);
            
            doc.add_styled_paragraph(&[
                StyledRun::new(&format!("{}. ", idx + 1)).bold(),
                StyledRun::new(&finding.title).bold(),
                StyledRun::new(&format!(" [{}]", severity_text))
                    .bold()
                    .color(severity_color_hex(finding.severity)),
            ]);
            
            doc.add_paragraph(&finding.description, false, Some(COLOR_TEXT_LIGHT), None);
            
            doc.add_styled_paragraph(&[
                StyledRun::new("Recommendation: ").bold().color(COLOR_PRIMARY),
                StyledRun::new(&finding.recommendation),
            ]);
            
            doc.add_space();
        }
    }
    
    fn render_insights(&self, doc: &mut DocxBuilder, context: &ReportContext) {
        doc.add_heading("Insights & Analysis", 2);
        
        for (idx, insight) in context.insights.iter().take(15).enumerate() {
            let (severity_text, _) = format_severity(insight.severity);
            
            doc.add_styled_paragraph(&[
                StyledRun::new(&format!("{}. ", idx + 1)).bold(),
                StyledRun::new(&insight.title).bold(),
                StyledRun::new(&format!(" [{}]", insight.category.display_name()))
                    .color(COLOR_TEXT_LIGHT),
            ]);
            
            doc.add_paragraph(&insight.description, false, None, None);
            
            if !insight.suggested_actions.is_empty() {
                doc.add_paragraph("Recommended Actions:", true, Some(COLOR_PRIMARY), None);
                
                for action in &insight.suggested_actions {
                    for step in &action.steps {
                        doc.add_bullet(step, 0);
                    }
                }
            }
            
            doc.add_space();
        }
    }
    
    fn render_recommendations(&self, doc: &mut DocxBuilder, context: &ReportContext) {
        doc.add_heading("Prioritized Recommendations", 2);
        
        for (idx, rec) in context.recommendations.iter().take(10).enumerate() {
            let (severity_text, _) = format_severity(rec.severity);
            
            doc.add_styled_paragraph(&[
                StyledRun::new(&format!("Priority #{}: ", idx + 1)).bold().color(COLOR_PRIMARY),
                StyledRun::new(&rec.title).bold(),
            ]);
            
            doc.add_paragraph(&rec.description, false, None, None);
            
            doc.add_paragraph("Implementation Steps:", true, None, None);
            for (step_idx, step) in rec.steps.iter().enumerate() {
                doc.add_numbered(&format!("{}", step), 0);
            }
            
            doc.add_styled_paragraph(&[
                StyledRun::new("Expected Benefit: ").bold(),
                StyledRun::new(&rec.expected_benefit).color(COLOR_PRIMARY),
            ]);
            
            doc.add_space();
        }
    }
    
    fn render_footer(&self, doc: &mut DocxBuilder, context: &ReportContext) {
        doc.add_horizontal_rule();
        
        if let Some(ref notice) = context.config.branding.confidentiality_notice {
            doc.add_paragraph(notice, true, Some(COLOR_ACCENT), Some(18));
        }
        
        let footer_text = format!(
            "Generated by PA-TACENG v{} on {}",
            context.metadata.version,
            context.metadata.generated_at.format("%Y-%m-%d %H:%M:%S UTC")
        );
        doc.add_paragraph(&footer_text, false, Some(COLOR_TEXT_LIGHT), Some(18));
    }
}

impl ReportGenerator for DocxReportGenerator {
    fn generate(&self, context: &ReportContext) -> Result<ReportOutput, ReportError> {
        let start = std::time::Instant::now();
        
        let data = self.generate_docx(context)?;
        let filename = generate_filename("taceng_report", ReportFormat::Docx, &context.metadata.firewall_host);
        
        Ok(ReportOutput::new(
            ReportFormat::Docx,
            filename,
            data,
            start.elapsed().as_millis() as u64,
        ))
    }
    
    fn format(&self) -> ReportFormat {
        ReportFormat::Docx
    }
    
    fn name(&self) -> &'static str {
        "DOCX Report Generator"
    }
}

impl Default for DocxReportGenerator {
    fn default() -> Self {
        Self::new()
    }
}
