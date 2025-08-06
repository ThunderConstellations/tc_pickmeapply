pub mod resume;
pub mod cover_letter;

use lopdf::Document;
use docx_rs::Docx;

pub fn create_pdf(content: &str) -> Vec<u8> {
    let mut doc = Document::with_version("1.5");
    // Add content to PDF
    // ... PDF generation logic
    doc.save_to_bytes().unwrap()
}

pub fn create_docx(content: &str) -> Vec<u8> {
    Docx::new()
        .add_paragraph(docx_rs::Paragraph::new().add_run(docx_rs::Run::new().add_text(content)))
        .build()
        .unwrap()
}
