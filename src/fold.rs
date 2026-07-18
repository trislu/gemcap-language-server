use tower_lsp_server::ls_types::{FoldingRange, FoldingRangeKind};
use tree_sitter_gemtext::TokenType::{PreformattedBegin, PreformattedEnd};

use crate::gemtext::Gemtext;

pub(crate) fn parse_from(gemtext: &Gemtext) -> Vec<FoldingRange> {
    let rope = &gemtext.rope;
    let mut folding_ranges = vec![];

    for token in &gemtext.tokens {
        let range = &token.1;
        match token.0 {
            PreformattedBegin => {
                let start_line = rope.byte_to_line(range.start) as u32;
                folding_ranges.push(FoldingRange {
                    start_line,
                    end_line: start_line,
                    ..Default::default()
                });
            }
            PreformattedEnd => {
                if let Some(last) = folding_ranges.last_mut() {
                    last.end_line = rope.byte_to_line(range.start) as u32;
                    last.kind = Some(FoldingRangeKind::Region)
                }
            }
            _ => {}
        }
    }

    if let Some(last) = folding_ranges.last_mut()
        && last.kind.is_none()
    {
        last.end_line = rope.len_lines() as u32;
        last.kind = Some(FoldingRangeKind::Region);
    }

    folding_ranges
}
