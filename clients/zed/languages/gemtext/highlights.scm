; Gemtext highlights.scm
; Syntax highlighting rules for the Gemini text format (gemtext)

; Headings (lines starting with #, ##, or ###)
(heading) @keyword
(heading_text) @title

; Links (=> URL [label])
(link) @keyword
(link_url) @link_uri
(link_label) @string.special

; Blockquotes (> text)
(blockquote) @comment
(blockquote_text) @comment

; List items (* text)
(list) @punctuation.list_marker
(list_text) @string

; Preformatted/code blocks (``` ... ```)
(preformatted_begin) @keyword
(preformatted_text) @text.literal
(preformatted_end) @keyword

; Plain text
(text) @none
