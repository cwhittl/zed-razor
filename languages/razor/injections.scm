; JavaScript inside <script> elements
((script_element (raw_text) @injection.content)
  (#set! injection.language "javascript"))

; CSS inside <style> elements
((style_element (raw_text) @injection.content)
  (#set! injection.language "css"))

; Delegate HTML element highlighting to the HTML tree-sitter grammar.
; Requires the Zed HTML extension to be installed (ships by default).
; We avoid injection.combined so each element is parsed independently —
; this prevents Razor expressions inside elements from poisoning the
; HTML parse of sibling elements.
((element) @injection.content
  (#set! injection.language "html"))
