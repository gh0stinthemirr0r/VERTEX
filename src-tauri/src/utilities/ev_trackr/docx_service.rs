//! EV-TRACKR DOCX Export Service
//! Professional DOCX document generation for tickets

use super::models::{EvAttachment, EvTicket, EvTicketStatus, EvTicketUpdate};
use chrono::TimeZone;
use chrono_tz::America::Los_Angeles;
use docx_rs::*;
use std::fs::File;
use std::path::Path;

// All text is black for maximum readability
const BLACK: &str = "000000";

// Font settings
const FONT_MAIN: &str = "Calibri";
const FONT_MONO: &str = "Consolas";

pub fn generate_docx(
    ticket: &EvTicket,
    updates: &[EvTicketUpdate],
    attachments: &[EvAttachment],
    output_path: &Path,
) -> Result<(), String> {
    let mut docx = Docx::new();

    // ─────────────────────────────────────────────────────────────────────────
    // DOCUMENT HEADER
    // ─────────────────────────────────────────────────────────────────────────

    // Main title: EV/TRACKR
    docx = docx.add_paragraph(
        Paragraph::new()
            .add_run(
                Run::new()
                    .add_text("EV/TRACKR")
                    .size(48)
                    .bold()
                    .color(BLACK)
                    .fonts(RunFonts::new().ascii(FONT_MAIN).hi_ansi(FONT_MAIN)),
            )
            .align(AlignmentType::Center),
    );

    // Subtitle
    docx = docx.add_paragraph(
        Paragraph::new()
            .add_run(
                Run::new()
                    .add_text("Ticket Report")
                    .size(24)
                    .color(BLACK)
                    .fonts(RunFonts::new().ascii(FONT_MAIN).hi_ansi(FONT_MAIN)),
            )
            .align(AlignmentType::Center),
    );

    // Separator line
    docx = docx.add_paragraph(create_separator());

    // ─────────────────────────────────────────────────────────────────────────
    // TICKET OVERVIEW
    // ─────────────────────────────────────────────────────────────────────────

    // Ticket number (prominent)
    docx = docx.add_paragraph(
        Paragraph::new().add_run(
            Run::new()
                .add_text(format!("Ticket #{}", ticket.ticket_number))
                .size(36)
                .bold()
                .color(BLACK)
                .fonts(RunFonts::new().ascii(FONT_MONO).hi_ansi(FONT_MONO)),
        ),
    );

    // Status
    let status_text = if ticket.status == EvTicketStatus::Open {
        "OPEN"
    } else {
        "CLOSED"
    };

    docx = docx.add_paragraph(
        Paragraph::new().add_run(
            Run::new()
                .add_text(format!("Status: {}", status_text))
                .size(24)
                .bold()
                .color(BLACK)
                .fonts(RunFonts::new().ascii(FONT_MAIN).hi_ansi(FONT_MAIN)),
        ),
    );

    // Title
    docx = docx.add_paragraph(
        Paragraph::new().add_run(
            Run::new()
                .add_text(&ticket.title)
                .size(28)
                .bold()
                .color(BLACK)
                .fonts(RunFonts::new().ascii(FONT_MAIN).hi_ansi(FONT_MAIN)),
        ),
    );

    // Spacing
    docx = docx.add_paragraph(Paragraph::new());

    // ─────────────────────────────────────────────────────────────────────────
    // CONTACT INFORMATION
    // ─────────────────────────────────────────────────────────────────────────

    docx = docx.add_paragraph(create_section_header("Contact Information"));

    docx = docx.add_paragraph(create_field("Name", &ticket.contact_name));

    if !ticket.contact_number.is_empty() {
        docx = docx.add_paragraph(create_field("Phone", &ticket.contact_number));
    }

    docx = docx.add_paragraph(Paragraph::new());

    // ─────────────────────────────────────────────────────────────────────────
    // DATES & TIMELINE
    // ─────────────────────────────────────────────────────────────────────────

    docx = docx.add_paragraph(create_section_header("Dates"));

    docx = docx.add_paragraph(create_field("Created", &format_datetime(&ticket.created_at)));
    docx = docx.add_paragraph(create_field(
        "Last Updated",
        &format_datetime(&ticket.updated_at),
    ));

    if let Some(closed_at) = ticket.closed_at {
        docx = docx.add_paragraph(create_field("Closed", &format_datetime(&closed_at)));
    }

    docx = docx.add_paragraph(Paragraph::new());

    // ─────────────────────────────────────────────────────────────────────────
    // DESCRIPTION
    // ─────────────────────────────────────────────────────────────────────────

    let description = strip_html(&ticket.description);
    if !description.is_empty() {
        docx = docx.add_paragraph(create_section_header("Description"));

        for para in description.split('\n').filter(|s| !s.trim().is_empty()) {
            docx = docx.add_paragraph(
                Paragraph::new().add_run(
                    Run::new()
                        .add_text(para.trim())
                        .size(22)
                        .color(BLACK)
                        .fonts(RunFonts::new().ascii(FONT_MAIN).hi_ansi(FONT_MAIN)),
                ),
            );
        }

        docx = docx.add_paragraph(Paragraph::new());
    }

    // ─────────────────────────────────────────────────────────────────────────
    // UPDATES / NOTES
    // ─────────────────────────────────────────────────────────────────────────

    if !updates.is_empty() {
        let header = format!("Updates ({})", updates.len());
        docx = docx.add_paragraph(create_section_header(&header));

        for (i, update) in updates.iter().enumerate() {
            // Update header with number and date
            docx = docx.add_paragraph(
                Paragraph::new().add_run(
                    Run::new()
                        .add_text(format!(
                            "{}. {}",
                            i + 1,
                            format_datetime(&update.created_at)
                        ))
                        .size(20)
                        .bold()
                        .color(BLACK)
                        .fonts(RunFonts::new().ascii(FONT_MAIN).hi_ansi(FONT_MAIN)),
                ),
            );

            // Update content
            let content = strip_html(&update.content);
            for para in content.split('\n').filter(|s| !s.trim().is_empty()) {
                docx = docx.add_paragraph(
                    Paragraph::new()
                        .add_run(
                            Run::new()
                                .add_text(para.trim())
                                .size(22)
                                .color(BLACK)
                                .fonts(RunFonts::new().ascii(FONT_MAIN).hi_ansi(FONT_MAIN)),
                        )
                        .indent(Some(360), None, None, None), // Left indent
                );
            }

            // Space between updates
            docx = docx.add_paragraph(Paragraph::new());
        }
    }

    // ─────────────────────────────────────────────────────────────────────────
    // ATTACHMENTS
    // ─────────────────────────────────────────────────────────────────────────

    if !attachments.is_empty() {
        let header = format!("Attachments ({})", attachments.len());
        docx = docx.add_paragraph(create_section_header(&header));

        for attachment in attachments.iter() {
            docx = docx.add_paragraph(
                Paragraph::new().add_run(
                    Run::new()
                        .add_text(format!("* {}", attachment.filename))
                        .size(22)
                        .color(BLACK)
                        .fonts(RunFonts::new().ascii(FONT_MAIN).hi_ansi(FONT_MAIN)),
                ),
            );
        }

        docx = docx.add_paragraph(Paragraph::new());
    }

    // ─────────────────────────────────────────────────────────────────────────
    // FOOTER
    // ─────────────────────────────────────────────────────────────────────────

    docx = docx.add_paragraph(create_separator());

    docx = docx.add_paragraph(
        Paragraph::new()
            .add_run(
                Run::new()
                    .add_text(format!(
                        "Generated by EV/TRACKR on {}",
                        chrono::Utc::now()
                            .with_timezone(&Los_Angeles)
                            .format("%B %d, %Y at %H:%M PT")
                    ))
                    .size(18)
                    .color(BLACK)
                    .fonts(RunFonts::new().ascii(FONT_MAIN).hi_ansi(FONT_MAIN)),
            )
            .align(AlignmentType::Center),
    );

    docx = docx.add_paragraph(
        Paragraph::new()
            .add_run(
                Run::new()
                    .add_text("VORTEX - Enterprise Diagnostics Platform")
                    .size(18)
                    .color(BLACK)
                    .fonts(RunFonts::new().ascii(FONT_MAIN).hi_ansi(FONT_MAIN)),
            )
            .align(AlignmentType::Center),
    );

    // ─────────────────────────────────────────────────────────────────────────
    // SAVE DOCUMENT
    // ─────────────────────────────────────────────────────────────────────────

    let file = File::create(output_path).map_err(|e| e.to_string())?;
    docx.build().pack(file).map_err(|e| e.to_string())?;

    Ok(())
}

// ─────────────────────────────────────────────────────────────────────────────
// HELPER FUNCTIONS
// ─────────────────────────────────────────────────────────────────────────────

/// Creates a section header
fn create_section_header(text: &str) -> Paragraph {
    Paragraph::new().add_run(
        Run::new()
            .add_text(text)
            .size(26)
            .bold()
            .color(BLACK)
            .fonts(RunFonts::new().ascii(FONT_MAIN).hi_ansi(FONT_MAIN)),
    )
}

/// Creates a simple separator line
fn create_separator() -> Paragraph {
    Paragraph::new().add_run(
        Run::new()
            .add_text("_______________________________________________________________________________")
            .size(20)
            .color("CCCCCC")
            .fonts(RunFonts::new().ascii(FONT_MAIN).hi_ansi(FONT_MAIN)),
    )
}

/// Creates a labeled field
fn create_field(label: &str, value: &str) -> Paragraph {
    Paragraph::new()
        .add_run(
            Run::new()
                .add_text(format!("{}: ", label))
                .size(22)
                .bold()
                .color(BLACK)
                .fonts(RunFonts::new().ascii(FONT_MAIN).hi_ansi(FONT_MAIN)),
        )
        .add_run(
            Run::new()
                .add_text(value)
                .size(22)
                .color(BLACK)
                .fonts(RunFonts::new().ascii(FONT_MAIN).hi_ansi(FONT_MAIN)),
        )
}

fn format_datetime(dt: &chrono::DateTime<chrono::Utc>) -> String {
    dt.format("%B %d, %Y at %H:%M").to_string()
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

    // Clean up whitespace but preserve newlines
    result
        .lines()
        .map(|line| line.split_whitespace().collect::<Vec<_>>().join(" "))
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_string()
}

// ─────────────────────────────────────────────────────────────────────────────
// BULK EXPORT - ALL TICKETS REPORT
// ─────────────────────────────────────────────────────────────────────────────

/// Data structure for a ticket with its updates and attachments
pub struct TicketData {
    pub ticket: EvTicket,
    pub updates: Vec<EvTicketUpdate>,
    pub attachments: Vec<EvAttachment>,
}

/// Generate a single DOCX report containing all tickets
pub fn generate_all_tickets_docx(tickets_data: &[TicketData], output_path: &Path) -> Result<(), String> {
    let mut docx = Docx::new();

    // ─────────────────────────────────────────────────────────────────────────
    // DOCUMENT COVER PAGE
    // ─────────────────────────────────────────────────────────────────────────

    // Main title
    docx = docx.add_paragraph(
        Paragraph::new()
            .add_run(
                Run::new()
                    .add_text("EV/TRACKR")
                    .size(56)
                    .bold()
                    .color(BLACK)
                    .fonts(RunFonts::new().ascii(FONT_MAIN).hi_ansi(FONT_MAIN)),
            )
            .align(AlignmentType::Center),
    );

    // Subtitle
    docx = docx.add_paragraph(
        Paragraph::new()
            .add_run(
                Run::new()
                    .add_text("All Tickets Report")
                    .size(32)
                    .color(BLACK)
                    .fonts(RunFonts::new().ascii(FONT_MAIN).hi_ansi(FONT_MAIN)),
            )
            .align(AlignmentType::Center),
    );

    // Separator
    docx = docx.add_paragraph(create_separator());

    // Summary statistics
    let open_count = tickets_data
        .iter()
        .filter(|td| td.ticket.status == EvTicketStatus::Open)
        .count();
    let closed_count = tickets_data.len() - open_count;

    docx = docx.add_paragraph(create_section_header("Summary"));

    docx = docx.add_paragraph(create_field("Total Tickets", &tickets_data.len().to_string()));
    docx = docx.add_paragraph(create_field("Open", &open_count.to_string()));
    docx = docx.add_paragraph(create_field("Closed", &closed_count.to_string()));

    docx = docx.add_paragraph(Paragraph::new());

    // ─────────────────────────────────────────────────────────────────────────
    // ITERATE THROUGH ALL TICKETS
    // ─────────────────────────────────────────────────────────────────────────

    for ticket_data in tickets_data.iter() {
        let ticket = &ticket_data.ticket;
        let updates = &ticket_data.updates;
        let attachments = &ticket_data.attachments;

        // Ticket number header
        docx = docx.add_paragraph(
            Paragraph::new().add_run(
                Run::new()
                    .add_text(format!("Ticket #{}", ticket.ticket_number))
                    .size(32)
                    .bold()
                    .color(BLACK)
                    .fonts(RunFonts::new().ascii(FONT_MONO).hi_ansi(FONT_MONO)),
            ),
        );

        // Status
        let status_text = if ticket.status == EvTicketStatus::Open {
            "OPEN"
        } else {
            "CLOSED"
        };
        docx = docx.add_paragraph(
            Paragraph::new().add_run(
                Run::new()
                    .add_text(format!("Status: {}", status_text))
                    .size(22)
                    .bold()
                    .color(BLACK)
                    .fonts(RunFonts::new().ascii(FONT_MAIN).hi_ansi(FONT_MAIN)),
            ),
        );

        // Title
        docx = docx.add_paragraph(
            Paragraph::new().add_run(
                Run::new()
                    .add_text(&ticket.title)
                    .size(26)
                    .bold()
                    .color(BLACK)
                    .fonts(RunFonts::new().ascii(FONT_MAIN).hi_ansi(FONT_MAIN)),
            ),
        );

        docx = docx.add_paragraph(Paragraph::new());

        // Contact Information
        docx = docx.add_paragraph(create_field("Contact", &ticket.contact_name));
        if !ticket.contact_number.is_empty() {
            docx = docx.add_paragraph(create_field("Phone", &ticket.contact_number));
        }

        // Dates
        docx = docx.add_paragraph(create_field("Created", &format_datetime(&ticket.created_at)));
        docx = docx.add_paragraph(create_field(
            "Last Updated",
            &format_datetime(&ticket.updated_at),
        ));
        if let Some(closed_at) = ticket.closed_at {
            docx = docx.add_paragraph(create_field("Closed", &format_datetime(&closed_at)));
        }

        // Description
        let description = strip_html(&ticket.description);
        if !description.is_empty() {
            docx = docx.add_paragraph(Paragraph::new());
            docx = docx.add_paragraph(
                Paragraph::new().add_run(
                    Run::new()
                        .add_text("Description:")
                        .size(22)
                        .bold()
                        .color(BLACK)
                        .fonts(RunFonts::new().ascii(FONT_MAIN).hi_ansi(FONT_MAIN)),
                ),
            );

            for para in description
                .split('\n')
                .filter(|s| !s.trim().is_empty())
                .take(10)
            {
                docx = docx.add_paragraph(
                    Paragraph::new()
                        .add_run(
                            Run::new()
                                .add_text(para.trim())
                                .size(20)
                                .color(BLACK)
                                .fonts(RunFonts::new().ascii(FONT_MAIN).hi_ansi(FONT_MAIN)),
                        )
                        .indent(Some(360), None, None, None),
                );
            }
        }

        // Updates summary
        if !updates.is_empty() {
            docx = docx.add_paragraph(Paragraph::new());
            docx = docx.add_paragraph(
                Paragraph::new().add_run(
                    Run::new()
                        .add_text(format!("Updates ({}):", updates.len()))
                        .size(22)
                        .bold()
                        .color(BLACK)
                        .fonts(RunFonts::new().ascii(FONT_MAIN).hi_ansi(FONT_MAIN)),
                ),
            );

            // Show first 5 updates with timestamps
            for (i, update) in updates.iter().enumerate().take(5) {
                let content = strip_html(&update.content);
                let preview = if content.len() > 100 {
                    format!("{}...", &content[..100])
                } else {
                    content
                };

                docx = docx.add_paragraph(
                    Paragraph::new()
                        .add_run(
                            Run::new()
                                .add_text(format!(
                                    "{}. {} - ",
                                    i + 1,
                                    format_datetime(&update.created_at)
                                ))
                                .size(18)
                                .bold()
                                .color(BLACK)
                                .fonts(RunFonts::new().ascii(FONT_MAIN).hi_ansi(FONT_MAIN)),
                        )
                        .add_run(
                            Run::new()
                                .add_text(&preview)
                                .size(18)
                                .color(BLACK)
                                .fonts(RunFonts::new().ascii(FONT_MAIN).hi_ansi(FONT_MAIN)),
                        )
                        .indent(Some(360), None, None, None),
                );
            }

            if updates.len() > 5 {
                docx = docx.add_paragraph(
                    Paragraph::new()
                        .add_run(
                            Run::new()
                                .add_text(format!("... and {} more updates", updates.len() - 5))
                                .size(18)
                                .italic()
                                .color(BLACK)
                                .fonts(RunFonts::new().ascii(FONT_MAIN).hi_ansi(FONT_MAIN)),
                        )
                        .indent(Some(360), None, None, None),
                );
            }
        }

        // Attachments summary
        if !attachments.is_empty() {
            docx = docx.add_paragraph(Paragraph::new());
            docx = docx.add_paragraph(
                Paragraph::new().add_run(
                    Run::new()
                        .add_text(format!("Attachments ({}):", attachments.len()))
                        .size(22)
                        .bold()
                        .color(BLACK)
                        .fonts(RunFonts::new().ascii(FONT_MAIN).hi_ansi(FONT_MAIN)),
                ),
            );

            for attachment in attachments.iter().take(10) {
                docx = docx.add_paragraph(
                    Paragraph::new()
                        .add_run(
                            Run::new()
                                .add_text(format!("* {}", attachment.filename))
                                .size(18)
                                .color(BLACK)
                                .fonts(RunFonts::new().ascii(FONT_MAIN).hi_ansi(FONT_MAIN)),
                        )
                        .indent(Some(360), None, None, None),
                );
            }

            if attachments.len() > 10 {
                docx = docx.add_paragraph(
                    Paragraph::new()
                        .add_run(
                            Run::new()
                                .add_text(format!("... and {} more", attachments.len() - 10))
                                .size(18)
                                .italic()
                                .color(BLACK)
                                .fonts(RunFonts::new().ascii(FONT_MAIN).hi_ansi(FONT_MAIN)),
                        )
                        .indent(Some(360), None, None, None),
                );
            }
        }

        // Space between tickets
        docx = docx.add_paragraph(Paragraph::new());
        docx = docx.add_paragraph(Paragraph::new());
    }

    // ─────────────────────────────────────────────────────────────────────────
    // FOOTER
    // ─────────────────────────────────────────────────────────────────────────

    docx = docx.add_paragraph(create_separator());

    docx = docx.add_paragraph(
        Paragraph::new()
            .add_run(
                Run::new()
                    .add_text(format!(
                        "Generated by EV/TRACKR on {} - {} tickets",
                        chrono::Utc::now()
                            .with_timezone(&Los_Angeles)
                            .format("%B %d, %Y at %H:%M PT"),
                        tickets_data.len()
                    ))
                    .size(18)
                    .color(BLACK)
                    .fonts(RunFonts::new().ascii(FONT_MAIN).hi_ansi(FONT_MAIN)),
            )
            .align(AlignmentType::Center),
    );

    docx = docx.add_paragraph(
        Paragraph::new()
            .add_run(
                Run::new()
                    .add_text("VORTEX - Enterprise Diagnostics Platform")
                    .size(18)
                    .color(BLACK)
                    .fonts(RunFonts::new().ascii(FONT_MAIN).hi_ansi(FONT_MAIN)),
            )
            .align(AlignmentType::Center),
    );

    // Save document
    let file = File::create(output_path).map_err(|e| e.to_string())?;
    docx.build().pack(file).map_err(|e| e.to_string())?;

    Ok(())
}
