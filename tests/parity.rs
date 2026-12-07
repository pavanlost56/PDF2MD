use pdfium_render::prelude::*;

#[test]
fn converts_linked_multipage_fixture() {
    let path = Pdfium::pdfium_platform_library_name_at_path("./");
    let pdfium = Pdfium::new(Pdfium::bind_to_library(path).unwrap());
    let doc = pdfium
        .load_pdf_from_byte_slice(include_bytes!("fixtures/sample.pdf"), None)
        .unwrap();
    let markdown = pdf2md::document_to_markdown(&doc).unwrap();
    assert_eq!(markdown, include_str!("fixtures/sample.md"));
}
