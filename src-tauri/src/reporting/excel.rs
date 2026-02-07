//! Excel and CSV Report Generator
//!
//! Generates structured spreadsheet exports for diagnostic data.
//! Supports both XLSX (Excel) and CSV formats with multiple sheets/files.
//!
//! Design Philosophy:
//! - Clean tabular data suitable for analysis
//! - Multiple worksheets for different data types
//! - Filter-friendly column headers
//! - Formulas for summary calculations

use std::fmt::Write;
use std::io::Write as IoWrite;
use chrono::{DateTime, Utc};
use zip::write::FileOptions;
use zip::ZipWriter;

use crate::core::session::Severity;
use crate::core::scoring::{HealthGrade, HealthScore};

use super::{
    format_severity, generate_filename,
    ReportConfig, ReportContext, ReportError, ReportErrorKind,
    ReportFormat, ReportGenerator, ReportOutput,
};

// ═══════════════════════════════════════════════════════════════════════════════
// CSV Generator
// ═══════════════════════════════════════════════════════════════════════════════

/// CSV data builder
struct CsvBuilder {
    /// CSV content
    content: String,
}

impl CsvBuilder {
    fn new() -> Self {
        Self {
            content: String::new(),
        }
    }
    
    /// Add a row of values
    fn add_row(&mut self, values: &[&str]) {
        let escaped: Vec<String> = values.iter()
            .map(|v| Self::escape_csv(v))
            .collect();
        self.content.push_str(&escaped.join(","));
        self.content.push('\n');
    }
    
    /// Escape CSV special characters
    fn escape_csv(value: &str) -> String {
        if value.contains(',') || value.contains('"') || value.contains('\n') || value.contains('\r') {
            format!("\"{}\"", value.replace('"', "\"\""))
        } else {
            value.to_string()
        }
    }
    
    /// Get CSV content as bytes
    fn build(self) -> Vec<u8> {
        // Add BOM for Excel UTF-8 compatibility
        let mut bytes = vec![0xEF, 0xBB, 0xBF];
        bytes.extend_from_slice(self.content.as_bytes());
        bytes
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// Excel (XLSX) Generator
// ═══════════════════════════════════════════════════════════════════════════════

/// Sheet data for Excel
struct ExcelSheet {
    name: String,
    rows: Vec<Vec<ExcelCell>>,
    col_widths: Vec<f64>,
}

/// Cell data for Excel
#[derive(Clone)]
struct ExcelCell {
    value: String,
    cell_type: ExcelCellType,
    style: Option<usize>,
}

#[derive(Clone, Copy)]
enum ExcelCellType {
    String,
    Number,
    Formula,
}

impl ExcelCell {
    fn string(value: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            cell_type: ExcelCellType::String,
            style: None,
        }
    }
    
    fn number(value: impl ToString) -> Self {
        Self {
            value: value.to_string(),
            cell_type: ExcelCellType::Number,
            style: None,
        }
    }
    
    fn formula(formula: impl Into<String>) -> Self {
        Self {
            value: formula.into(),
            cell_type: ExcelCellType::Formula,
            style: None,
        }
    }
    
    fn with_style(mut self, style: usize) -> Self {
        self.style = Some(style);
        self
    }
}

/// Excel workbook builder
struct ExcelBuilder {
    sheets: Vec<ExcelSheet>,
    shared_strings: Vec<String>,
    string_index: std::collections::HashMap<String, usize>,
}

impl ExcelBuilder {
    fn new() -> Self {
        Self {
            sheets: Vec::new(),
            shared_strings: Vec::new(),
            string_index: std::collections::HashMap::new(),
        }
    }
    
    /// Add a sheet
    fn add_sheet(&mut self, name: impl Into<String>, col_widths: Vec<f64>) -> &mut ExcelSheet {
        self.sheets.push(ExcelSheet {
            name: name.into(),
            rows: Vec::new(),
            col_widths,
        });
        self.sheets.last_mut().unwrap()
    }
    
    /// Get or create shared string index
    fn get_string_index(&mut self, value: &str) -> usize {
        if let Some(&idx) = self.string_index.get(value) {
            idx
        } else {
            let idx = self.shared_strings.len();
            self.shared_strings.push(value.to_string());
            self.string_index.insert(value.to_string(), idx);
            idx
        }
    }
    
    /// Build the XLSX file
    fn build(mut self) -> Result<Vec<u8>, ReportError> {
        let mut buffer = std::io::Cursor::new(Vec::new());
        
        {
            let mut zip = ZipWriter::new(&mut buffer);
            let options = FileOptions::default()
                .compression_method(zip::CompressionMethod::Deflated);
            
            // [Content_Types].xml
            zip.start_file("[Content_Types].xml", options).map_err(Self::zip_error)?;
            zip.write_all(self.content_types().as_bytes()).map_err(Self::io_error)?;
            
            // _rels/.rels
            zip.start_file("_rels/.rels", options).map_err(Self::zip_error)?;
            zip.write_all(EXCEL_RELS.as_bytes()).map_err(Self::io_error)?;
            
            // xl/_rels/workbook.xml.rels
            zip.start_file("xl/_rels/workbook.xml.rels", options).map_err(Self::zip_error)?;
            zip.write_all(self.workbook_rels().as_bytes()).map_err(Self::io_error)?;
            
            // xl/workbook.xml
            zip.start_file("xl/workbook.xml", options).map_err(Self::zip_error)?;
            zip.write_all(self.workbook().as_bytes()).map_err(Self::io_error)?;
            
            // xl/styles.xml
            zip.start_file("xl/styles.xml", options).map_err(Self::zip_error)?;
            zip.write_all(EXCEL_STYLES.as_bytes()).map_err(Self::io_error)?;
            
            // xl/sharedStrings.xml
            zip.start_file("xl/sharedStrings.xml", options).map_err(Self::zip_error)?;
            zip.write_all(self.shared_strings_xml().as_bytes()).map_err(Self::io_error)?;
            
            // Worksheets
            for (idx, sheet) in self.sheets.iter().enumerate() {
                let filename = format!("xl/worksheets/sheet{}.xml", idx + 1);
                zip.start_file(&filename, options).map_err(Self::zip_error)?;
                let sheet_xml = self.sheet_xml(sheet);
                zip.write_all(sheet_xml.as_bytes()).map_err(Self::io_error)?;
            }
            
            // docProps/app.xml
            zip.start_file("docProps/app.xml", options).map_err(Self::zip_error)?;
            zip.write_all(EXCEL_APP_PROPS.as_bytes()).map_err(Self::io_error)?;
            
            // docProps/core.xml
            zip.start_file("docProps/core.xml", options).map_err(Self::zip_error)?;
            zip.write_all(self.core_props().as_bytes()).map_err(Self::io_error)?;
            
            zip.finish().map_err(Self::zip_error)?;
        }
        
        Ok(buffer.into_inner())
    }
    
    fn zip_error(e: zip::result::ZipError) -> ReportError {
        ReportError {
            message: e.to_string(),
            kind: ReportErrorKind::IoError,
            source: None,
        }
    }
    
    fn io_error(e: std::io::Error) -> ReportError {
        ReportError {
            message: e.to_string(),
            kind: ReportErrorKind::IoError,
            source: None,
        }
    }
    
    fn content_types(&self) -> String {
        let mut sheet_overrides = String::new();
        for i in 0..self.sheets.len() {
            write!(
                sheet_overrides,
                r#"  <Override PartName="/xl/worksheets/sheet{}.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/>
"#,
                i + 1
            ).unwrap();
        }
        
        format!(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/>
  <Override PartName="/xl/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml"/>
  <Override PartName="/xl/sharedStrings.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sharedStrings+xml"/>
{}  <Override PartName="/docProps/core.xml" ContentType="application/vnd.openxmlformats-package.core-properties+xml"/>
  <Override PartName="/docProps/app.xml" ContentType="application/vnd.openxmlformats-officedocument.extended-properties+xml"/>
</Types>"#, sheet_overrides)
    }
    
    fn workbook_rels(&self) -> String {
        let mut sheet_rels = String::new();
        for i in 0..self.sheets.len() {
            write!(
                sheet_rels,
                r#"  <Relationship Id="rId{}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet{}.xml"/>
"#,
                i + 1, i + 1
            ).unwrap();
        }
        
        let styles_id = self.sheets.len() + 1;
        let strings_id = self.sheets.len() + 2;
        
        format!(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
{}  <Relationship Id="rId{}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/>
  <Relationship Id="rId{}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/sharedStrings" Target="sharedStrings.xml"/>
</Relationships>"#, sheet_rels, styles_id, strings_id)
    }
    
    fn workbook(&self) -> String {
        let mut sheets_xml = String::new();
        for (idx, sheet) in self.sheets.iter().enumerate() {
            write!(
                sheets_xml,
                r#"    <sheet name="{}" sheetId="{}" r:id="rId{}"/>
"#,
                Self::escape_xml(&sheet.name), idx + 1, idx + 1
            ).unwrap();
        }
        
        format!(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"
          xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">
  <sheets>
{}  </sheets>
</workbook>"#, sheets_xml)
    }
    
    fn shared_strings_xml(&self) -> String {
        let mut items = String::new();
        for s in &self.shared_strings {
            write!(items, "  <si><t>{}</t></si>\n", Self::escape_xml(s)).unwrap();
        }
        
        format!(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<sst xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" count="{}" uniqueCount="{}">
{}</sst>"#, self.shared_strings.len(), self.shared_strings.len(), items)
    }
    
    fn sheet_xml(&self, sheet: &ExcelSheet) -> String {
        let mut cols_xml = String::new();
        if !sheet.col_widths.is_empty() {
            cols_xml.push_str("  <cols>\n");
            for (idx, width) in sheet.col_widths.iter().enumerate() {
                write!(
                    cols_xml,
                    r#"    <col min="{}" max="{}" width="{:.2}" customWidth="1"/>
"#,
                    idx + 1, idx + 1, width
                ).unwrap();
            }
            cols_xml.push_str("  </cols>\n");
        }
        
        let mut rows_xml = String::new();
        for (row_idx, row) in sheet.rows.iter().enumerate() {
            let row_num = row_idx + 1;
            write!(rows_xml, r#"    <row r="{}">"#, row_num).unwrap();
            
            for (col_idx, cell) in row.iter().enumerate() {
                let col_letter = Self::col_letter(col_idx);
                let cell_ref = format!("{}{}", col_letter, row_num);
                
                // Get string index for string cells
                let string_idx = if matches!(cell.cell_type, ExcelCellType::String) {
                    if let Some(&idx) = self.string_index.get(&cell.value) {
                        Some(idx)
                    } else {
                        None
                    }
                } else {
                    None
                };
                
                let style_attr = cell.style.map(|s| format!(r#" s="{}""#, s)).unwrap_or_default();
                
                match cell.cell_type {
                    ExcelCellType::String => {
                        if let Some(idx) = string_idx {
                            write!(rows_xml, r#"<c r="{}" t="s"{}><v>{}</v></c>"#, 
                                cell_ref, style_attr, idx).unwrap();
                        } else {
                            write!(rows_xml, r#"<c r="{}" t="inlineStr"{}><is><t>{}</t></is></c>"#,
                                cell_ref, style_attr, Self::escape_xml(&cell.value)).unwrap();
                        }
                    }
                    ExcelCellType::Number => {
                        write!(rows_xml, r#"<c r="{}"{}><v>{}</v></c>"#,
                            cell_ref, style_attr, cell.value).unwrap();
                    }
                    ExcelCellType::Formula => {
                        write!(rows_xml, r#"<c r="{}"{}><f>{}</f></c>"#,
                            cell_ref, style_attr, Self::escape_xml(&cell.value)).unwrap();
                    }
                }
            }
            
            rows_xml.push_str("</row>\n");
        }
        
        format!(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">
{}<sheetData>
{}  </sheetData>
</worksheet>"#, cols_xml, rows_xml)
    }
    
    fn core_props(&self) -> String {
        let now = Utc::now().format("%Y-%m-%dT%H:%M:%SZ");
        format!(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties"
                   xmlns:dc="http://purl.org/dc/elements/1.1/"
                   xmlns:dcterms="http://purl.org/dc/terms/"
                   xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">
  <dc:creator>PA-TACENG</dc:creator>
  <dcterms:created xsi:type="dcterms:W3CDTF">{}</dcterms:created>
  <dcterms:modified xsi:type="dcterms:W3CDTF">{}</dcterms:modified>
</cp:coreProperties>"#, now, now)
    }
    
    /// Convert column index to Excel letter (0 = A, 25 = Z, 26 = AA, etc.)
    fn col_letter(idx: usize) -> String {
        let mut result = String::new();
        let mut n = idx;
        loop {
            result.insert(0, (b'A' + (n % 26) as u8) as char);
            if n < 26 {
                break;
            }
            n = n / 26 - 1;
        }
        result
    }
    
    fn escape_xml(text: &str) -> String {
        text.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
            .replace('\'', "&apos;")
    }
}

// Static Excel XML templates
const EXCEL_RELS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/>
  <Relationship Id="rId2" Type="http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties" Target="docProps/core.xml"/>
  <Relationship Id="rId3" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/extended-properties" Target="docProps/app.xml"/>
</Relationships>"#;

const EXCEL_STYLES: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<styleSheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">
  <fonts count="3">
    <font>
      <sz val="11"/>
      <name val="Calibri"/>
    </font>
    <font>
      <b/>
      <sz val="11"/>
      <name val="Calibri"/>
    </font>
    <font>
      <b/>
      <sz val="11"/>
      <color rgb="FFFFFFFF"/>
      <name val="Calibri"/>
    </font>
  </fonts>
  <fills count="6">
    <fill><patternFill patternType="none"/></fill>
    <fill><patternFill patternType="gray125"/></fill>
    <fill><patternFill patternType="solid"><fgColor rgb="FF06B6D4"/></patternFill></fill>
    <fill><patternFill patternType="solid"><fgColor rgb="FFEF4444"/></patternFill></fill>
    <fill><patternFill patternType="solid"><fgColor rgb="FFF59E0B"/></patternFill></fill>
    <fill><patternFill patternType="solid"><fgColor rgb="FF22C55E"/></patternFill></fill>
  </fills>
  <borders count="2">
    <border/>
    <border>
      <left style="thin"><color rgb="FFE2E8F0"/></left>
      <right style="thin"><color rgb="FFE2E8F0"/></right>
      <top style="thin"><color rgb="FFE2E8F0"/></top>
      <bottom style="thin"><color rgb="FFE2E8F0"/></bottom>
    </border>
  </borders>
  <cellStyleXfs count="1">
    <xf numFmtId="0" fontId="0" fillId="0" borderId="0"/>
  </cellStyleXfs>
  <cellXfs count="6">
    <xf numFmtId="0" fontId="0" fillId="0" borderId="0"/>
    <xf numFmtId="0" fontId="1" fillId="0" borderId="0"/>
    <xf numFmtId="0" fontId="2" fillId="2" borderId="1"/>
    <xf numFmtId="0" fontId="2" fillId="3" borderId="1"/>
    <xf numFmtId="0" fontId="2" fillId="4" borderId="1"/>
    <xf numFmtId="0" fontId="2" fillId="5" borderId="1"/>
  </cellXfs>
</styleSheet>"#;

const EXCEL_APP_PROPS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Properties xmlns="http://schemas.openxmlformats.org/officeDocument/2006/extended-properties">
  <Application>PA-TACENG</Application>
  <AppVersion>1.0</AppVersion>
</Properties>"#;

// ═══════════════════════════════════════════════════════════════════════════════
// Excel Report Generator
// ═══════════════════════════════════════════════════════════════════════════════

/// Excel Report Generator
pub struct ExcelReportGenerator;

impl ExcelReportGenerator {
    /// Create a new Excel report generator
    pub fn new() -> Self {
        Self
    }
    
    /// Generate Excel workbook
    fn generate_xlsx(&self, context: &ReportContext) -> Result<Vec<u8>, ReportError> {
        let mut excel = ExcelBuilder::new();
        
        // Register all shared strings first
        self.register_strings(&mut excel, context);
        
        // Summary sheet
        self.add_summary_sheet(&mut excel, context);
        
        // Findings sheet
        if !context.findings.is_empty() {
            self.add_findings_sheet(&mut excel, context);
        }
        
        // Insights sheet
        if !context.insights.is_empty() {
            self.add_insights_sheet(&mut excel, context);
        }
        
        // Health Score sheet
        if let Some(ref health) = context.health_score {
            self.add_health_sheet(&mut excel, health);
        }
        
        // Commands sheet
        if !context.command_outputs.is_empty() {
            self.add_commands_sheet(&mut excel, context);
        }
        
        excel.build()
    }
    
    /// Generate CSV data
    fn generate_csv(&self, context: &ReportContext) -> Vec<u8> {
        let mut csv = CsvBuilder::new();
        
        // Header
        csv.add_row(&[
            "Severity", "Title", "Description", "Recommendation", 
            "Category", "Tier", "Evidence"
        ]);
        
        // Sort findings by severity
        let mut sorted_findings = context.findings.clone();
        sorted_findings.sort_by_key(|f| match f.severity {
            Severity::Critical => 0,
            Severity::High => 1,
            Severity::Medium => 2,
            Severity::Low => 3,
            Severity::Info => 4,
        });
        
        for finding in &sorted_findings {
            let (severity_text, _) = format_severity(finding.severity);
            csv.add_row(&[
                severity_text,
                &finding.title,
                &finding.description,
                &finding.recommendation,
                finding.bucket.tier_name(),
                &finding.bucket.tier().to_string(),
                &finding.evidence,
            ]);
        }
        
        csv.build()
    }
    
    /// Register all strings for shared string table
    fn register_strings(&self, excel: &mut ExcelBuilder, context: &ReportContext) {
        // Summary strings
        let summary_strings = [
            "PA-TACENG Diagnostic Report", "Summary", "Firewall", "Reference ID",
            "Generated", "Total Findings", "Critical", "High", "Medium", "Low", "Info",
            "Health Score", "Grade", "Commands Executed",
        ];
        for s in summary_strings {
            excel.get_string_index(s);
        }
        
        // Finding strings
        let finding_headers = [
            "Severity", "Title", "Description", "Recommendation", "Category", "Tier", "Evidence"
        ];
        for s in finding_headers {
            excel.get_string_index(s);
        }
        
        // Severity values
        for s in ["Critical", "High", "Medium", "Low", "Info"] {
            excel.get_string_index(s);
        }
        
        // Context-specific strings
        excel.get_string_index(&context.metadata.firewall_host);
        excel.get_string_index(&context.metadata.reference_id);
        
        for finding in &context.findings {
            excel.get_string_index(&finding.title);
            excel.get_string_index(&finding.description);
            excel.get_string_index(&finding.recommendation);
            excel.get_string_index(finding.bucket.tier_name());
            excel.get_string_index(&finding.evidence);
        }
        
        for insight in &context.insights {
            excel.get_string_index(&insight.title);
            excel.get_string_index(&insight.description);
            excel.get_string_index(insight.category.display_name());
        }
    }
    
    fn add_summary_sheet(&self, excel: &mut ExcelBuilder, context: &ReportContext) {
        let sheet = excel.add_sheet("Summary", vec![25.0, 40.0]);
        
        // Title
        sheet.rows.push(vec![
            ExcelCell::string("PA-TACENG Diagnostic Report").with_style(1),
            ExcelCell::string(""),
        ]);
        sheet.rows.push(vec![ExcelCell::string(""), ExcelCell::string("")]);
        
        // Metadata
        sheet.rows.push(vec![
            ExcelCell::string("Firewall").with_style(1),
            ExcelCell::string(&context.metadata.firewall_host),
        ]);
        sheet.rows.push(vec![
            ExcelCell::string("Reference ID").with_style(1),
            ExcelCell::string(&context.metadata.reference_id),
        ]);
        sheet.rows.push(vec![
            ExcelCell::string("Generated").with_style(1),
            ExcelCell::string(context.metadata.generated_at.format("%Y-%m-%d %H:%M:%S UTC").to_string()),
        ]);
        
        sheet.rows.push(vec![ExcelCell::string(""), ExcelCell::string("")]);
        
        // Finding counts
        let critical = context.findings.iter().filter(|f| f.severity == Severity::Critical).count();
        let high = context.findings.iter().filter(|f| f.severity == Severity::High).count();
        let medium = context.findings.iter().filter(|f| f.severity == Severity::Medium).count();
        let low = context.findings.iter().filter(|f| f.severity == Severity::Low).count();
        let info = context.findings.iter().filter(|f| f.severity == Severity::Info).count();
        
        sheet.rows.push(vec![
            ExcelCell::string("Finding Summary").with_style(2),
            ExcelCell::string("Count").with_style(2),
        ]);
        sheet.rows.push(vec![
            ExcelCell::string("Total Findings"),
            ExcelCell::number(context.findings.len()),
        ]);
        sheet.rows.push(vec![
            ExcelCell::string("Critical").with_style(3),
            ExcelCell::number(critical),
        ]);
        sheet.rows.push(vec![
            ExcelCell::string("High"),
            ExcelCell::number(high),
        ]);
        sheet.rows.push(vec![
            ExcelCell::string("Medium").with_style(4),
            ExcelCell::number(medium),
        ]);
        sheet.rows.push(vec![
            ExcelCell::string("Low").with_style(5),
            ExcelCell::number(low),
        ]);
        sheet.rows.push(vec![
            ExcelCell::string("Info"),
            ExcelCell::number(info),
        ]);
        
        sheet.rows.push(vec![ExcelCell::string(""), ExcelCell::string("")]);
        
        // Health Score
        if let Some(ref health) = context.health_score {
            let grade = match health.grade {
                HealthGrade::A => "A - Excellent",
                HealthGrade::B => "B - Good",
                HealthGrade::C => "C - Fair",
                HealthGrade::D => "D - Poor",
                HealthGrade::F => "F - Critical",
            };
            
            sheet.rows.push(vec![
                ExcelCell::string("Health Score").with_style(1),
                ExcelCell::number(format!("{:.0}", health.overall)),
            ]);
            sheet.rows.push(vec![
                ExcelCell::string("Grade").with_style(1),
                ExcelCell::string(grade),
            ]);
        }
        
        sheet.rows.push(vec![
            ExcelCell::string("Commands Executed").with_style(1),
            ExcelCell::number(context.command_outputs.len()),
        ]);
    }
    
    fn add_findings_sheet(&self, excel: &mut ExcelBuilder, context: &ReportContext) {
        let sheet = excel.add_sheet("Findings", vec![12.0, 40.0, 60.0, 50.0, 20.0, 8.0, 40.0]);
        
        // Header
        sheet.rows.push(vec![
            ExcelCell::string("Severity").with_style(2),
            ExcelCell::string("Title").with_style(2),
            ExcelCell::string("Description").with_style(2),
            ExcelCell::string("Recommendation").with_style(2),
            ExcelCell::string("Category").with_style(2),
            ExcelCell::string("Tier").with_style(2),
            ExcelCell::string("Evidence").with_style(2),
        ]);
        
        // Sort findings
        let mut sorted_findings = context.findings.clone();
        sorted_findings.sort_by_key(|f| match f.severity {
            Severity::Critical => 0,
            Severity::High => 1,
            Severity::Medium => 2,
            Severity::Low => 3,
            Severity::Info => 4,
        });
        
        for finding in &sorted_findings {
            let (severity_text, _) = format_severity(finding.severity);
            let severity_style = match finding.severity {
                Severity::Critical => 3,
                Severity::Medium => 4,
                Severity::Low => 5,
                _ => 0,
            };
            
            sheet.rows.push(vec![
                ExcelCell::string(severity_text).with_style(severity_style),
                ExcelCell::string(&finding.title),
                ExcelCell::string(&finding.description),
                ExcelCell::string(&finding.recommendation),
                ExcelCell::string(finding.bucket.tier_name()),
                ExcelCell::number(finding.bucket.tier()),
                ExcelCell::string(&finding.evidence),
            ]);
        }
    }
    
    fn add_insights_sheet(&self, excel: &mut ExcelBuilder, context: &ReportContext) {
        let sheet = excel.add_sheet("Insights", vec![12.0, 40.0, 60.0, 20.0]);
        
        // Header
        sheet.rows.push(vec![
            ExcelCell::string("Severity").with_style(2),
            ExcelCell::string("Title").with_style(2),
            ExcelCell::string("Description").with_style(2),
            ExcelCell::string("Category").with_style(2),
        ]);
        
        for insight in &context.insights {
            let (severity_text, _) = format_severity(insight.severity);
            
            sheet.rows.push(vec![
                ExcelCell::string(severity_text),
                ExcelCell::string(&insight.title),
                ExcelCell::string(&insight.description),
                ExcelCell::string(insight.category.display_name()),
            ]);
        }
    }
    
    fn add_health_sheet(&self, excel: &mut ExcelBuilder, health: &HealthScore) {
        let sheet = excel.add_sheet("Health Score", vec![30.0, 15.0, 15.0]);
        
        // Header
        sheet.rows.push(vec![
            ExcelCell::string("Tier").with_style(2),
            ExcelCell::string("Score").with_style(2),
            ExcelCell::string("Status").with_style(2),
        ]);
        
        // Overall
        let grade = match health.grade {
            HealthGrade::A => "A - Excellent",
            HealthGrade::B => "B - Good",
            HealthGrade::C => "C - Fair",
            HealthGrade::D => "D - Poor",
            HealthGrade::F => "F - Critical",
        };
        
        sheet.rows.push(vec![
            ExcelCell::string("Overall").with_style(1),
            ExcelCell::number(format!("{:.0}", health.overall)),
            ExcelCell::string(grade),
        ]);
        
        sheet.rows.push(vec![
            ExcelCell::string(""),
            ExcelCell::string(""),
            ExcelCell::string(""),
        ]);
        
        // Tier scores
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
            
            sheet.rows.push(vec![
                ExcelCell::string(tier_name),
                ExcelCell::number(format!("{:.0}", tier_score)),
                ExcelCell::string(status),
            ]);
        }
    }
    
    fn add_commands_sheet(&self, excel: &mut ExcelBuilder, context: &ReportContext) {
        let sheet = excel.add_sheet("Commands", vec![50.0, 20.0, 15.0, 12.0, 15.0]);
        
        // Header
        sheet.rows.push(vec![
            ExcelCell::string("Command").with_style(2),
            ExcelCell::string("Category").with_style(2),
            ExcelCell::string("Duration (ms)").with_style(2),
            ExcelCell::string("Success").with_style(2),
            ExcelCell::string("Findings").with_style(2),
        ]);
        
        for (_, output) in &context.command_outputs {
            sheet.rows.push(vec![
                ExcelCell::string(&output.command),
                ExcelCell::string(output.bucket.tier_name()),
                ExcelCell::number(output.duration_ms),
                ExcelCell::string(if output.success { "Yes" } else { "No" }),
                ExcelCell::number(output.finding_count),
            ]);
        }
    }
}

impl ReportGenerator for ExcelReportGenerator {
    fn generate(&self, context: &ReportContext) -> Result<ReportOutput, ReportError> {
        let start = std::time::Instant::now();
        
        // Check if we should generate CSV or XLSX
        let (data, format) = if context.config.theme == super::ReportTheme::Minimal {
            // Minimal theme = CSV
            (self.generate_csv(context), ReportFormat::Csv)
        } else {
            (self.generate_xlsx(context)?, ReportFormat::Excel)
        };
        
        let filename = generate_filename("taceng_report", format, &context.metadata.firewall_host);
        
        Ok(ReportOutput::new(
            format,
            filename,
            data,
            start.elapsed().as_millis() as u64,
        ))
    }
    
    fn format(&self) -> ReportFormat {
        ReportFormat::Excel
    }
    
    fn name(&self) -> &'static str {
        "Excel/CSV Report Generator"
    }
}

impl Default for ExcelReportGenerator {
    fn default() -> Self {
        Self::new()
    }
}
