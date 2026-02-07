//! EV-TRACKR PDF Export Service
//! Generates styled PDF reports for tickets

use super::models::{EvAttachment, EvTicket, EvTicketStatus, EvTicketUpdate};
use chrono::TimeZone;
use chrono_tz::America::Los_Angeles;
use printpdf::path::{PaintMode, WindingOrder};
use printpdf::*;
use std::fs::File;
use std::io::BufWriter;
use std::path::Path;

// ═══════════════════════════════════════════════════════════════════════════════
// Layout Constants
// ═══════════════════════════════════════════════════════════════════════════════

const PAGE_WIDTH: f32 = 210.0; // A4 width in mm
const PAGE_HEIGHT: f32 = 297.0; // A4 height in mm
const MARGIN_LEFT: f32 = 20.0;
const MARGIN_RIGHT: f32 = 20.0;
#[allow(dead_code)]
const MARGIN_TOP: f32 = 20.0;
const MARGIN_BOTTOM: f32 = 25.0;
const CONTENT_WIDTH: f32 = PAGE_WIDTH - MARGIN_LEFT - MARGIN_RIGHT;

// Typography
const FONT_SIZE_BRAND: f32 = 22.0;
const FONT_SIZE_TICKET_NUM: f32 = 14.0;
const FONT_SIZE_TITLE: f32 = 13.0;
const FONT_SIZE_SECTION: f32 = 9.0;
const FONT_SIZE_BODY: f32 = 10.0;
const FONT_SIZE_LABEL: f32 = 8.0;
const FONT_SIZE_SMALL: f32 = 7.0;
const FONT_SIZE_TINY: f32 = 6.0;

const LINE_HEIGHT: f32 = 5.0;
const SECTION_SPACING: f32 = 12.0;

// ═══════════════════════════════════════════════════════════════════════════════
// Brand Colors (Professional Office Theme)
// ═══════════════════════════════════════════════════════════════════════════════

#[allow(dead_code)]
mod colors {
    use printpdf::{Color, Rgb};

    pub fn surface() -> Color {
        Color::Rgb(Rgb::new(0.239, 0.282, 0.349, None)) // #3D4859 - Dark slate blue
    }

    pub fn elevated() -> Color {
        Color::Rgb(Rgb::new(0.949, 0.957, 0.969, None)) // #F2F4F7 - Light gray
    }

    pub fn cyan() -> Color {
        Color::Rgb(Rgb::new(0.161, 0.451, 0.608, None)) // #297399 - Professional teal blue
    }

    pub fn violet() -> Color {
        Color::Rgb(Rgb::new(0.365, 0.278, 0.529, None)) // #5D4787 - Muted purple
    }

    pub fn success() -> Color {
        Color::Rgb(Rgb::new(0.133, 0.545, 0.373, None)) // #228B5F - Professional green
    }

    pub fn text_bright() -> Color {
        Color::Rgb(Rgb::new(1.0, 1.0, 1.0, None)) // White (for dark backgrounds)
    }

    pub fn text_primary() -> Color {
        Color::Rgb(Rgb::new(0.1, 0.1, 0.1, None)) // #1A1A1A - Near black
    }

    pub fn text_secondary() -> Color {
        Color::Rgb(Rgb::new(0.2, 0.2, 0.2, None)) // #333333 - Dark gray
    }

    pub fn text_muted() -> Color {
        Color::Rgb(Rgb::new(0.3, 0.3, 0.3, None)) // #4D4D4D - Medium dark
    }

    pub fn border() -> Color {
        Color::Rgb(Rgb::new(0.8, 0.82, 0.84, None)) // #CCCED6 - Light gray border
    }

    pub fn border_light() -> Color {
        Color::Rgb(Rgb::new(0.85, 0.87, 0.89, None))
    }

    pub fn cyan_rgb() -> (f32, f32, f32) {
        (0.161, 0.451, 0.608)
    }
    pub fn violet_rgb() -> (f32, f32, f32) {
        (0.365, 0.278, 0.529)
    }
    pub fn success_rgb() -> (f32, f32, f32) {
        (0.133, 0.545, 0.373)
    }
    pub fn muted_rgb() -> (f32, f32, f32) {
        (0.3, 0.3, 0.3)
    }
    pub fn surface_rgb() -> (f32, f32, f32) {
        (0.239, 0.282, 0.349)
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// Main PDF Generation
// ═══════════════════════════════════════════════════════════════════════════════

pub fn generate_pdf(
    ticket: &EvTicket,
    updates: &[EvTicketUpdate],
    attachments: &[EvAttachment],
    output_path: &Path,
) -> Result<(), String> {
    let (doc, page1, layer1) = PdfDocument::new(
        format!("EV/TRACKR - Ticket #{}", ticket.ticket_number),
        Mm(PAGE_WIDTH),
        Mm(PAGE_HEIGHT),
        "Main Layer",
    );

    // Load fonts
    let font_regular = doc
        .add_builtin_font(BuiltinFont::Helvetica)
        .map_err(|e| e.to_string())?;
    let font_bold = doc
        .add_builtin_font(BuiltinFont::HelveticaBold)
        .map_err(|e| e.to_string())?;
    let _font_mono = doc
        .add_builtin_font(BuiltinFont::Courier)
        .map_err(|e| e.to_string())?;
    let font_mono_bold = doc
        .add_builtin_font(BuiltinFont::CourierBold)
        .map_err(|e| e.to_string())?;

    let layer = doc.get_page(page1).get_layer(layer1);
    let mut y = PAGE_HEIGHT;

    // ═══════════════════════════════════════════════════════════════════════════
    // HEADER SECTION - Dark Banner with Branding
    // ═══════════════════════════════════════════════════════════════════════════

    let header_height = 42.0;

    // Header background
    draw_rect(
        &layer,
        0.0,
        PAGE_HEIGHT - header_height,
        PAGE_WIDTH,
        header_height,
        colors::surface(),
    );

    // Gradient accent line (cyan left, violet right)
    let accent_y = PAGE_HEIGHT - header_height;
    draw_rect(&layer, 0.0, accent_y - 1.5, PAGE_WIDTH / 2.0, 1.5, colors::cyan());
    draw_rect(
        &layer,
        PAGE_WIDTH / 2.0,
        accent_y - 1.5,
        PAGE_WIDTH / 2.0,
        1.5,
        colors::violet(),
    );

    // Brand logo "EV/TRACKR"
    y = PAGE_HEIGHT - 18.0;
    layer.set_fill_color(colors::text_bright());
    layer.use_text("EV/", FONT_SIZE_BRAND, Mm(MARGIN_LEFT), Mm(y), &font_bold);

    layer.set_fill_color(colors::cyan());
    layer.use_text(
        "TRACKR",
        FONT_SIZE_BRAND,
        Mm(MARGIN_LEFT + 14.0),
        Mm(y),
        &font_bold,
    );

    // "TICKET REPORT" subtitle
    y -= 10.0;
    layer.set_fill_color(colors::text_bright());
    layer.use_text(
        "TICKET REPORT",
        FONT_SIZE_TINY,
        Mm(MARGIN_LEFT),
        Mm(y),
        &font_bold,
    );

    // Ticket number (right side, cyan, monospace)
    layer.set_fill_color(colors::cyan());
    let ticket_num_text = format!("#{}", ticket.ticket_number);
    layer.use_text(
        &ticket_num_text,
        FONT_SIZE_TICKET_NUM,
        Mm(PAGE_WIDTH - MARGIN_RIGHT - 30.0),
        Mm(PAGE_HEIGHT - 18.0),
        &font_mono_bold,
    );

    // Status badge (right side)
    let (status_text, status_color) = if ticket.status == EvTicketStatus::Open {
        ("OPEN", colors::success())
    } else {
        ("CLOSED", colors::text_bright())
    };
    layer.set_fill_color(status_color);
    layer.use_text(
        status_text,
        FONT_SIZE_LABEL,
        Mm(PAGE_WIDTH - MARGIN_RIGHT - 30.0),
        Mm(PAGE_HEIGHT - 28.0),
        &font_bold,
    );

    // Generated timestamp
    layer.set_fill_color(colors::text_bright());
    let generated_text = format!(
        "Generated: {}",
        chrono::Utc::now()
            .with_timezone(&Los_Angeles)
            .format("%B %d, %Y at %H:%M PT")
    );
    layer.use_text(
        &generated_text,
        FONT_SIZE_TINY,
        Mm(MARGIN_LEFT),
        Mm(PAGE_HEIGHT - header_height + 5.0),
        &font_regular,
    );

    y = PAGE_HEIGHT - header_height - 1.5 - SECTION_SPACING;

    // ═══════════════════════════════════════════════════════════════════════════
    // TICKET DETAILS SECTION
    // ═══════════════════════════════════════════════════════════════════════════

    y = draw_section_header(&layer, &font_bold, "TICKET DETAILS", y);

    // Title (large, bold)
    y -= 4.0;
    layer.set_fill_color(colors::text_primary());
    let title_lines = wrap_text(&ticket.title, 70);
    for line in title_lines.iter().take(3) {
        layer.use_text(line, FONT_SIZE_TITLE, Mm(MARGIN_LEFT), Mm(y), &font_bold);
        y -= LINE_HEIGHT + 1.0;
    }
    y -= 4.0;

    // Info grid (2 columns)
    let col_width = CONTENT_WIDTH / 2.0;
    let info_items = [
        ("Contact Name", ticket.contact_name.clone()),
        (
            "Phone",
            if ticket.contact_number.is_empty() {
                "N/A".to_string()
            } else {
                ticket.contact_number.clone()
            },
        ),
        ("Created", format_datetime(&ticket.created_at)),
        ("Last Updated", format_datetime(&ticket.updated_at)),
    ];

    let mut col = 0;
    let mut row_y = y;

    for (label, value) in &info_items {
        let x = MARGIN_LEFT + (col as f32 * col_width);

        // Label
        layer.set_fill_color(colors::text_muted());
        layer.use_text(*label, FONT_SIZE_LABEL, Mm(x), Mm(row_y), &font_regular);

        // Value
        layer.set_fill_color(colors::text_primary());
        layer.use_text(value, FONT_SIZE_BODY, Mm(x), Mm(row_y - 4.5), &font_regular);

        col += 1;
        if col == 2 {
            col = 0;
            row_y -= 14.0;
        }
    }

    y = row_y - if col == 0 { 0.0 } else { 14.0 };

    // ═══════════════════════════════════════════════════════════════════════════
    // DESCRIPTION SECTION
    // ═══════════════════════════════════════════════════════════════════════════

    let description = strip_html(&ticket.description);
    if !description.is_empty() {
        y -= SECTION_SPACING;
        y = draw_section_header(&layer, &font_bold, "DESCRIPTION", y);

        layer.set_fill_color(colors::text_secondary());
        let desc_lines = wrap_text(&description, 85);
        for line in desc_lines.iter().take(18) {
            if y < MARGIN_BOTTOM + 30.0 {
                break;
            }
            layer.use_text(line, FONT_SIZE_BODY, Mm(MARGIN_LEFT), Mm(y), &font_regular);
            y -= LINE_HEIGHT;
        }
        if desc_lines.len() > 18 {
            layer.set_fill_color(colors::text_muted());
            layer.use_text("...", FONT_SIZE_BODY, Mm(MARGIN_LEFT), Mm(y), &font_regular);
            y -= LINE_HEIGHT;
        }
    }

    // ═══════════════════════════════════════════════════════════════════════════
    // TIMELINE SECTION
    // ═══════════════════════════════════════════════════════════════════════════

    if !updates.is_empty() {
        y -= SECTION_SPACING;

        let section_title = format!(
            "TIMELINE ({} update{})",
            updates.len(),
            if updates.len() == 1 { "" } else { "s" }
        );
        y = draw_section_header(&layer, &font_bold, &section_title, y);

        for (i, update) in updates.iter().enumerate().take(12) {
            if y < MARGIN_BOTTOM + 35.0 {
                break;
            }

            // Timeline dot
            let dot_x = MARGIN_LEFT + 2.0;
            let dot_y = y - 0.5;
            let dot_color = if i == 0 {
                colors::cyan()
            } else {
                colors::border()
            };
            draw_circle(&layer, dot_x, dot_y, 1.3, dot_color);

            // Connector line (if not last item)
            if i < updates.len() - 1 && i < 11 {
                layer.set_outline_color(colors::border());
                layer.set_outline_thickness(0.4);
                let line = Line {
                    points: vec![
                        (Point::new(Mm(dot_x), Mm(dot_y - 2.5)), false),
                        (Point::new(Mm(dot_x), Mm(dot_y - 16.0)), false),
                    ],
                    is_closed: false,
                };
                layer.add_line(line);
            }

            // Timestamp
            layer.set_fill_color(colors::text_muted());
            let time_text = format_datetime(&update.created_at);
            layer.use_text(
                &time_text,
                FONT_SIZE_LABEL,
                Mm(MARGIN_LEFT + 8.0),
                Mm(y),
                &font_regular,
            );
            y -= LINE_HEIGHT;

            // Content
            layer.set_fill_color(colors::text_secondary());
            let content = strip_html(&update.content);
            let content_lines = wrap_text(&content, 78);
            for line in content_lines.iter().take(4) {
                if y < MARGIN_BOTTOM + 30.0 {
                    break;
                }
                layer.use_text(
                    line,
                    FONT_SIZE_BODY - 0.5,
                    Mm(MARGIN_LEFT + 8.0),
                    Mm(y),
                    &font_regular,
                );
                y -= LINE_HEIGHT - 0.5;
            }
            if content_lines.len() > 4 {
                layer.set_fill_color(colors::text_muted());
                layer.use_text(
                    "...",
                    FONT_SIZE_BODY,
                    Mm(MARGIN_LEFT + 8.0),
                    Mm(y),
                    &font_regular,
                );
                y -= LINE_HEIGHT;
            }
            y -= 5.0;
        }

        if updates.len() > 12 {
            layer.set_fill_color(colors::text_muted());
            layer.use_text(
                &format!("... and {} more updates", updates.len() - 12),
                FONT_SIZE_SMALL,
                Mm(MARGIN_LEFT + 8.0),
                Mm(y),
                &font_regular,
            );
            y -= LINE_HEIGHT;
        }
    }

    // ═══════════════════════════════════════════════════════════════════════════
    // ATTACHMENTS SECTION
    // ═══════════════════════════════════════════════════════════════════════════

    if !attachments.is_empty() && y > MARGIN_BOTTOM + 45.0 {
        y -= SECTION_SPACING;

        let section_title = format!(
            "ATTACHMENTS ({} file{})",
            attachments.len(),
            if attachments.len() == 1 { "" } else { "s" }
        );
        y = draw_section_header(&layer, &font_bold, &section_title, y);

        for attachment in attachments.iter().take(10) {
            if y < MARGIN_BOTTOM + 30.0 {
                break;
            }
            layer.set_fill_color(colors::text_secondary());
            let text = format!("* {}", attachment.filename);
            layer.use_text(
                &text,
                FONT_SIZE_BODY,
                Mm(MARGIN_LEFT + 4.0),
                Mm(y),
                &font_regular,
            );
            y -= LINE_HEIGHT;
        }

        if attachments.len() > 10 {
            layer.set_fill_color(colors::text_muted());
            layer.use_text(
                &format!("... and {} more", attachments.len() - 10),
                FONT_SIZE_SMALL,
                Mm(MARGIN_LEFT + 4.0),
                Mm(y),
                &font_regular,
            );
        }
    }

    // ═══════════════════════════════════════════════════════════════════════════
    // FOOTER SECTION
    // ═══════════════════════════════════════════════════════════════════════════

    let footer_height = 16.0;

    // Footer background
    draw_rect(&layer, 0.0, 0.0, PAGE_WIDTH, footer_height, colors::surface());

    // Footer accent line (violet left, cyan right - reversed from header)
    draw_rect(
        &layer,
        0.0,
        footer_height,
        PAGE_WIDTH / 2.0,
        1.0,
        colors::violet(),
    );
    draw_rect(
        &layer,
        PAGE_WIDTH / 2.0,
        footer_height,
        PAGE_WIDTH / 2.0,
        1.0,
        colors::cyan(),
    );

    // Footer text
    layer.set_fill_color(colors::text_bright());
    layer.use_text(
        "Generated by EV/TRACKR - VORTEX",
        FONT_SIZE_TINY,
        Mm(MARGIN_LEFT),
        Mm(6.0),
        &font_regular,
    );

    // Page number (right side)
    layer.use_text(
        "Page 1 of 1",
        FONT_SIZE_TINY,
        Mm(PAGE_WIDTH - MARGIN_RIGHT - 18.0),
        Mm(6.0),
        &font_regular,
    );

    // ═══════════════════════════════════════════════════════════════════════════
    // Save PDF
    // ═══════════════════════════════════════════════════════════════════════════

    let file = File::create(output_path).map_err(|e| e.to_string())?;
    doc.save(&mut BufWriter::new(file))
        .map_err(|e| e.to_string())?;

    Ok(())
}

// ═══════════════════════════════════════════════════════════════════════════════
// Helper Functions
// ═══════════════════════════════════════════════════════════════════════════════

fn draw_section_header(
    layer: &PdfLayerReference,
    font: &IndirectFontRef,
    text: &str,
    y: f32,
) -> f32 {
    // Section title in violet
    layer.set_fill_color(colors::violet());
    layer.use_text(text, FONT_SIZE_SECTION, Mm(MARGIN_LEFT), Mm(y), font);

    // Underline
    let line_y = y - 2.0;
    layer.set_outline_color(colors::border());
    layer.set_outline_thickness(0.4);
    let line = Line {
        points: vec![
            (Point::new(Mm(MARGIN_LEFT), Mm(line_y)), false),
            (Point::new(Mm(PAGE_WIDTH - MARGIN_RIGHT), Mm(line_y)), false),
        ],
        is_closed: false,
    };
    layer.add_line(line);

    y - 8.0
}

fn draw_rect(layer: &PdfLayerReference, x: f32, y: f32, width: f32, height: f32, color: Color) {
    layer.set_fill_color(color);
    let rect = Polygon {
        rings: vec![vec![
            (Point::new(Mm(x), Mm(y)), false),
            (Point::new(Mm(x + width), Mm(y)), false),
            (Point::new(Mm(x + width), Mm(y + height)), false),
            (Point::new(Mm(x), Mm(y + height)), false),
        ]],
        mode: PaintMode::Fill,
        winding_order: WindingOrder::NonZero,
    };
    layer.add_polygon(rect);
}

fn draw_circle(layer: &PdfLayerReference, x: f32, y: f32, radius: f32, color: Color) {
    layer.set_fill_color(color);
    // Approximate circle with polygon
    let segments = 12;
    let mut points = Vec::new();
    for i in 0..segments {
        let angle = (i as f32 / segments as f32) * 2.0 * std::f32::consts::PI;
        let px = x + radius * angle.cos();
        let py = y + radius * angle.sin();
        points.push((Point::new(Mm(px), Mm(py)), false));
    }
    let circle = Polygon {
        rings: vec![points],
        mode: PaintMode::Fill,
        winding_order: WindingOrder::NonZero,
    };
    layer.add_polygon(circle);
}

fn format_datetime(dt: &chrono::DateTime<chrono::Utc>) -> String {
    dt.format("%b %d, %Y at %H:%M").to_string()
}

fn strip_html(html: &str) -> String {
    let mut result = html.to_string();

    // Convert line-break elements to newlines
    result = result
        .replace("<br>", "\n")
        .replace("<br/>", "\n")
        .replace("<br />", "\n")
        .replace("</p>", "\n")
        .replace("</div>", "\n")
        .replace("</li>", "\n");

    // Remove all HTML tags
    let re_tags = regex_lite::Regex::new(r"<[^>]+>").unwrap();
    result = re_tags.replace_all(&result, "").to_string();

    // Decode HTML entities
    result = result
        .replace("&nbsp;", " ")
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&#x27;", "'");

    // Normalize whitespace
    let re_ws = regex_lite::Regex::new(r"[ \t]+").unwrap();
    result = re_ws.replace_all(&result, " ").to_string();

    // Clean up multiple newlines
    let re_nl = regex_lite::Regex::new(r"\n\s*\n+").unwrap();
    result = re_nl.replace_all(&result, "\n").to_string();

    result.trim().to_string()
}

fn wrap_text(text: &str, max_chars: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current_line = String::new();

    for word in text.split_whitespace() {
        if current_line.len() + word.len() + 1 > max_chars {
            if !current_line.is_empty() {
                lines.push(current_line);
                current_line = String::new();
            }
        }
        if !current_line.is_empty() {
            current_line.push(' ');
        }
        current_line.push_str(word);
    }

    if !current_line.is_empty() {
        lines.push(current_line);
    }

    lines
}

// ═══════════════════════════════════════════════════════════════════════════════
// Bulk Export - All Tickets Report
// ═══════════════════════════════════════════════════════════════════════════════

/// Data structure for a ticket with its updates and attachments
pub struct TicketData {
    pub ticket: EvTicket,
    pub updates: Vec<EvTicketUpdate>,
    pub attachments: Vec<EvAttachment>,
}

/// Generate a single PDF report containing all tickets
pub fn generate_all_tickets_pdf(tickets_data: &[TicketData], output_path: &Path) -> Result<(), String> {
    let (doc, page1, layer1) = PdfDocument::new(
        "EV/TRACKR - All Tickets Report",
        Mm(PAGE_WIDTH),
        Mm(PAGE_HEIGHT),
        "Main Layer",
    );

    // Load fonts
    let font_regular = doc
        .add_builtin_font(BuiltinFont::Helvetica)
        .map_err(|e| e.to_string())?;
    let font_bold = doc
        .add_builtin_font(BuiltinFont::HelveticaBold)
        .map_err(|e| e.to_string())?;
    let font_mono_bold = doc
        .add_builtin_font(BuiltinFont::CourierBold)
        .map_err(|e| e.to_string())?;

    let mut current_page = page1;
    let mut current_layer_idx = layer1;
    let mut page_count = 1;

    // Track which page we're on
    let layer = doc.get_page(current_page).get_layer(current_layer_idx);

    // Draw cover page header
    draw_report_header(&layer, &font_bold, &font_regular, tickets_data.len());

    let mut y = PAGE_HEIGHT - 75.0; // Start below header

    // Summary statistics
    let open_count = tickets_data
        .iter()
        .filter(|td| td.ticket.status == EvTicketStatus::Open)
        .count();
    let closed_count = tickets_data.len() - open_count;

    y = draw_section_header(&layer, &font_bold, "SUMMARY", y);
    y -= 4.0;

    layer.set_fill_color(colors::text_secondary());
    layer.use_text(
        &format!("Total Tickets: {}", tickets_data.len()),
        FONT_SIZE_BODY,
        Mm(MARGIN_LEFT),
        Mm(y),
        &font_regular,
    );
    y -= LINE_HEIGHT;
    layer.use_text(
        &format!("Open: {}  |  Closed: {}", open_count, closed_count),
        FONT_SIZE_BODY,
        Mm(MARGIN_LEFT),
        Mm(y),
        &font_regular,
    );
    y -= SECTION_SPACING * 1.5;

    // Process each ticket
    for (idx, ticket_data) in tickets_data.iter().enumerate() {
        // Check if we need a new page (need at least 80mm for a ticket entry)
        if y < MARGIN_BOTTOM + 80.0 {
            // Add footer to current page
            draw_report_footer(&layer, &font_regular, page_count, tickets_data.len());

            // Create new page
            let (new_page, new_layer) = doc.add_page(Mm(PAGE_WIDTH), Mm(PAGE_HEIGHT), "Main Layer");
            current_page = new_page;
            current_layer_idx = new_layer;
            page_count += 1;

            let layer = doc.get_page(current_page).get_layer(current_layer_idx);
            draw_page_header(&layer, &font_bold, &font_regular, page_count);
            y = PAGE_HEIGHT - 35.0;
        }

        let layer = doc.get_page(current_page).get_layer(current_layer_idx);
        let ticket = &ticket_data.ticket;
        let updates = &ticket_data.updates;
        let attachments = &ticket_data.attachments;

        // Ticket separator line
        if idx > 0 {
            layer.set_outline_color(colors::border());
            layer.set_outline_thickness(0.5);
            let line = Line {
                points: vec![
                    (Point::new(Mm(MARGIN_LEFT), Mm(y + 4.0)), false),
                    (Point::new(Mm(PAGE_WIDTH - MARGIN_RIGHT), Mm(y + 4.0)), false),
                ],
                is_closed: false,
            };
            layer.add_line(line);
            y -= 4.0;
        }

        // Ticket header: number and status
        layer.set_fill_color(colors::cyan());
        let ticket_header = format!("#{}", ticket.ticket_number);
        layer.use_text(
            &ticket_header,
            FONT_SIZE_TICKET_NUM,
            Mm(MARGIN_LEFT),
            Mm(y),
            &font_mono_bold,
        );

        // Status badge
        let (status_text, status_color) = if ticket.status == EvTicketStatus::Open {
            ("OPEN", colors::success())
        } else {
            ("CLOSED", colors::text_secondary())
        };
        layer.set_fill_color(status_color);
        layer.use_text(
            status_text,
            FONT_SIZE_LABEL,
            Mm(MARGIN_LEFT + 35.0),
            Mm(y + 1.0),
            &font_bold,
        );
        y -= LINE_HEIGHT + 2.0;

        // Title
        layer.set_fill_color(colors::text_primary());
        let title_lines = wrap_text(&ticket.title, 75);
        for line in title_lines.iter().take(2) {
            layer.use_text(line, FONT_SIZE_TITLE, Mm(MARGIN_LEFT), Mm(y), &font_bold);
            y -= LINE_HEIGHT + 1.0;
        }
        if title_lines.len() > 2 {
            layer.use_text("...", FONT_SIZE_BODY, Mm(MARGIN_LEFT), Mm(y), &font_regular);
            y -= LINE_HEIGHT;
        }

        // Contact and date info
        layer.set_fill_color(colors::text_muted());
        let contact_text = format!(
            "Contact: {} | Created: {}",
            ticket.contact_name,
            format_datetime(&ticket.created_at)
        );
        layer.use_text(
            &contact_text,
            FONT_SIZE_SMALL,
            Mm(MARGIN_LEFT),
            Mm(y),
            &font_regular,
        );
        y -= LINE_HEIGHT;

        // Description preview (if available)
        let description = strip_html(&ticket.description);
        if !description.is_empty() {
            layer.set_fill_color(colors::text_secondary());
            let desc_lines = wrap_text(&description, 90);
            for line in desc_lines.iter().take(3) {
                if y < MARGIN_BOTTOM + 30.0 {
                    break;
                }
                layer.use_text(
                    line,
                    FONT_SIZE_BODY - 1.0,
                    Mm(MARGIN_LEFT),
                    Mm(y),
                    &font_regular,
                );
                y -= LINE_HEIGHT - 0.5;
            }
            if desc_lines.len() > 3 {
                layer.set_fill_color(colors::text_muted());
                layer.use_text(
                    "...",
                    FONT_SIZE_SMALL,
                    Mm(MARGIN_LEFT),
                    Mm(y),
                    &font_regular,
                );
                y -= LINE_HEIGHT;
            }
        }

        // Updates count and attachments count
        let meta_text = format!(
            "{} update{} | {} attachment{}",
            updates.len(),
            if updates.len() == 1 { "" } else { "s" },
            attachments.len(),
            if attachments.len() == 1 { "" } else { "s" }
        );
        layer.set_fill_color(colors::text_muted());
        layer.use_text(
            &meta_text,
            FONT_SIZE_TINY,
            Mm(MARGIN_LEFT),
            Mm(y),
            &font_regular,
        );

        y -= SECTION_SPACING;
    }

    // Add footer to last page
    let layer = doc.get_page(current_page).get_layer(current_layer_idx);
    draw_report_footer(&layer, &font_regular, page_count, tickets_data.len());

    // Save PDF
    let file = File::create(output_path).map_err(|e| e.to_string())?;
    doc.save(&mut BufWriter::new(file))
        .map_err(|e| e.to_string())?;

    Ok(())
}

/// Draw the report cover header
fn draw_report_header(
    layer: &PdfLayerReference,
    font_bold: &IndirectFontRef,
    font_regular: &IndirectFontRef,
    ticket_count: usize,
) {
    let header_height = 55.0;

    // Header background
    draw_rect(
        layer,
        0.0,
        PAGE_HEIGHT - header_height,
        PAGE_WIDTH,
        header_height,
        colors::surface(),
    );

    // Gradient accent line
    let accent_y = PAGE_HEIGHT - header_height;
    draw_rect(layer, 0.0, accent_y - 1.5, PAGE_WIDTH / 2.0, 1.5, colors::cyan());
    draw_rect(
        layer,
        PAGE_WIDTH / 2.0,
        accent_y - 1.5,
        PAGE_WIDTH / 2.0,
        1.5,
        colors::violet(),
    );

    // Brand logo
    let mut y = PAGE_HEIGHT - 18.0;
    layer.set_fill_color(colors::text_bright());
    layer.use_text("EV/", FONT_SIZE_BRAND, Mm(MARGIN_LEFT), Mm(y), font_bold);
    layer.set_fill_color(colors::cyan());
    layer.use_text(
        "TRACKR",
        FONT_SIZE_BRAND,
        Mm(MARGIN_LEFT + 14.0),
        Mm(y),
        font_bold,
    );

    // Report title
    y -= 12.0;
    layer.set_fill_color(colors::text_bright());
    layer.use_text(
        "ALL TICKETS REPORT",
        FONT_SIZE_TITLE,
        Mm(MARGIN_LEFT),
        Mm(y),
        font_bold,
    );

    // Ticket count
    y -= 8.0;
    layer.set_fill_color(colors::text_bright());
    layer.use_text(
        &format!("{} tickets", ticket_count),
        FONT_SIZE_BODY,
        Mm(MARGIN_LEFT),
        Mm(y),
        font_regular,
    );

    // Generated timestamp (right side)
    layer.set_fill_color(colors::text_bright());
    let generated_text = format!(
        "Generated: {}",
        chrono::Utc::now()
            .with_timezone(&Los_Angeles)
            .format("%B %d, %Y at %H:%M PT")
    );
    layer.use_text(
        &generated_text,
        FONT_SIZE_TINY,
        Mm(PAGE_WIDTH - MARGIN_RIGHT - 70.0),
        Mm(PAGE_HEIGHT - header_height + 8.0),
        font_regular,
    );
}

/// Draw continuation page header
fn draw_page_header(
    layer: &PdfLayerReference,
    font_bold: &IndirectFontRef,
    font_regular: &IndirectFontRef,
    page_num: i32,
) {
    let header_height = 20.0;

    draw_rect(
        layer,
        0.0,
        PAGE_HEIGHT - header_height,
        PAGE_WIDTH,
        header_height,
        colors::surface(),
    );
    draw_rect(
        layer,
        0.0,
        PAGE_HEIGHT - header_height - 1.0,
        PAGE_WIDTH,
        1.0,
        colors::border(),
    );

    layer.set_fill_color(colors::text_bright());
    layer.use_text(
        "EV/",
        FONT_SIZE_BODY,
        Mm(MARGIN_LEFT),
        Mm(PAGE_HEIGHT - 13.0),
        font_bold,
    );
    layer.set_fill_color(colors::cyan());
    layer.use_text(
        "TRACKR",
        FONT_SIZE_BODY,
        Mm(MARGIN_LEFT + 8.0),
        Mm(PAGE_HEIGHT - 13.0),
        font_bold,
    );

    layer.set_fill_color(colors::text_bright());
    layer.use_text(
        &format!("Page {}", page_num),
        FONT_SIZE_SMALL,
        Mm(PAGE_WIDTH - MARGIN_RIGHT - 15.0),
        Mm(PAGE_HEIGHT - 13.0),
        font_regular,
    );
}

/// Draw report footer
fn draw_report_footer(
    layer: &PdfLayerReference,
    font_regular: &IndirectFontRef,
    page_num: i32,
    total_tickets: usize,
) {
    let footer_height = 16.0;

    draw_rect(layer, 0.0, 0.0, PAGE_WIDTH, footer_height, colors::surface());
    draw_rect(
        layer,
        0.0,
        footer_height,
        PAGE_WIDTH / 2.0,
        1.0,
        colors::violet(),
    );
    draw_rect(
        layer,
        PAGE_WIDTH / 2.0,
        footer_height,
        PAGE_WIDTH / 2.0,
        1.0,
        colors::cyan(),
    );

    layer.set_fill_color(colors::text_bright());
    layer.use_text(
        &format!(
            "EV/TRACKR All Tickets Report - {} tickets - VORTEX",
            total_tickets
        ),
        FONT_SIZE_TINY,
        Mm(MARGIN_LEFT),
        Mm(6.0),
        font_regular,
    );

    layer.use_text(
        &format!("Page {}", page_num),
        FONT_SIZE_TINY,
        Mm(PAGE_WIDTH - MARGIN_RIGHT - 15.0),
        Mm(6.0),
        font_regular,
    );
}
