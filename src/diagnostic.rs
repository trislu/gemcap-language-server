use std::str::FromStr;

use ropey::Rope;
use tower_lsp_server::ls_types::{
    CodeDescription, Diagnostic, DiagnosticSeverity, DocumentDiagnosticReport,
    DocumentDiagnosticReportResult, FullDocumentDiagnosticReport, NumberOrString, Position, Range,
    RelatedFullDocumentDiagnosticReport, Uri,
};
use tree_sitter_gemtext::{Token, TokenType::LinkUrl};

use crate::gemtext::Gemtext;

/// Validate a URL found in a gemtext link line per the Gemini specifications:
///
/// - [Gemini protocol spec](https://geminiprotocol.net/docs/protocol-specification.gmi):
///   Addressing is based on URIs; the `userinfo` portion MUST NOT be used with `gemini://`.
/// - [Gemtext spec](https://geminiprotocol.net/docs/gemtext-specification.gmi):
///   URLs MUST have reserved characters and spaces percent-encoded per RFC 3986.
///   Outcome of URL validation, carrying a human-readable reason on failure.
enum UrlValidation {
    Valid,
    Invalid(&'static str),
}

fn validate_url(url: &str) -> UrlValidation {
    if url.is_empty() {
        return UrlValidation::Invalid("URL must not be empty");
    }

    if url.contains("://") {
        // Absolute URL — must parse as a valid RFC 3986 URI.
        if url::Url::parse(url).is_err() {
            return UrlValidation::Invalid(
                "URL is malformed — check for invalid characters or bad percent-encoding",
            );
        }
        // Gemini protocol: userinfo MUST NOT be used with gemini:// URLs.
        if let Some(after_scheme) = url.strip_prefix("gemini://") {
            let authority_end = after_scheme.find('/').unwrap_or(after_scheme.len());
            if after_scheme[..authority_end].contains('@') {
                return UrlValidation::Invalid(
                    "userinfo (user@host) is not allowed in gemini:// URLs",
                );
            }
        }
        return UrlValidation::Valid;
    }

    // Relative URL — validate via the url crate's join() with a dummy base.
    // This gives us full RFC 3986 validation (including percent-encoding)
    // without needing a custom parser.
    let base = url::Url::parse("gemini://localhost/").unwrap();
    if base.join(url).is_ok() {
        UrlValidation::Valid
    } else {
        UrlValidation::Invalid(
            "Relative URL is malformed — check for invalid characters or bad percent-encoding",
        )
    }
}

fn diagnose_token(rope: &Rope, token: &Token) -> Option<Diagnostic> {
    let (ty, range) = (token.0, &token.1);
    if ty != LinkUrl {
        return None;
    }

    let token_text = rope.get_byte_slice(range.start..range.end)?.to_string();
    let url_text = token_text.trim();
    let UrlValidation::Invalid(reason) = validate_url(url_text) else {
        return None;
    };

    let line = rope.byte_to_line(range.start);
    // tree-sitter-gemtext may include leading/trailing whitespace in the token
    // (see TODO in goto.rs), so adjust the range accordingly.
    let leading = token_text.len() - token_text.trim_start().len();
    let trailing = token_text.len() - token_text.trim_end().len();
    let line_start_byte = rope.line_to_byte(line);
    let start_char = rope.byte_to_char(range.start + leading) - rope.byte_to_char(line_start_byte);
    let end_char = rope.byte_to_char(range.end - trailing) - rope.byte_to_char(line_start_byte);

    Some(Diagnostic {
        range: Range {
            start: Position {
                line: line as u32,
                character: start_char as u32,
            },
            end: Position {
                line: line as u32,
                character: end_char as u32,
            },
        },
        severity: Some(DiagnosticSeverity::ERROR),
        code: Some(NumberOrString::String("invalid_url".to_owned())),
        code_description: Some(CodeDescription {
            href: Uri::from_str("https://geminiprotocol.net/docs/gemtext-specification.gmi")
                .unwrap(),
        }),
        source: Some("text/gemini".to_owned()),
        message: format!("Invalid URL `{url_text}`: {reason}"),
        ..Default::default()
    })
}

pub(crate) fn handle(gemtext: &Gemtext) -> DocumentDiagnosticReportResult {
    let items: Vec<Diagnostic> = gemtext
        .tokens
        .iter()
        .filter_map(|token| diagnose_token(&gemtext.rope, token))
        .collect();

    DocumentDiagnosticReportResult::Report(DocumentDiagnosticReport::Full(
        RelatedFullDocumentDiagnosticReport {
            full_document_diagnostic_report: FullDocumentDiagnosticReport {
                result_id: Some(gemtext.version.to_string()),
                items,
            },
            ..Default::default()
        },
    ))
}
