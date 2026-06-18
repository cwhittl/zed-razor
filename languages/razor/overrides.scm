; Scope overrides — ensure these nodes get proper treatment
; regardless of their position in the tree

(razor_comment) @comment
(html_comment) @comment
(comment) @comment

[
  (string_literal)
  (raw_string_literal)
  (verbatim_string_literal)
  (interpolated_string_expression)
] @string
