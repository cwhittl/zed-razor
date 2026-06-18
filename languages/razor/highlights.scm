; Razor Zed Plugin — Syntax Highlights
; Written against tris203/tree-sitter-razor node types.
;
; HTML element internals (tag names, attribute names/values) are anonymous
; in this grammar, so they cannot be captured here. HTML highlighting is
; handled via injection to the HTML tree-sitter grammar (injections.scm).
; The patterns below cover the Razor directives and embedded C# code.

; ---------------------------------------------------------------------------
; HTML fallback — structural punctuation within element nodes.
; These apply only if the HTML injection doesn't take over.
; ---------------------------------------------------------------------------

(element "<" @punctuation.bracket)
(element ">" @punctuation.bracket)
(element "</" @punctuation.bracket)
(element "/>" @punctuation.bracket)
(element "\"" @string)
(element "=" @punctuation.delimiter)

(script_element "<" @punctuation.bracket)
(script_element ">" @punctuation.bracket)
(script_element "</" @punctuation.bracket)
(script_element "/>" @punctuation.bracket)
(script_element "script" @tag)
(script_element "\"" @string)
(script_element "=" @punctuation.delimiter)

(style_element "<" @punctuation.bracket)
(style_element ">" @punctuation.bracket)
(style_element "</" @punctuation.bracket)
(style_element "/>" @punctuation.bracket)
(style_element "style" @tag)
(style_element "\"" @string)
(style_element "=" @punctuation.delimiter)

; ---------------------------------------------------------------------------
; Razor directives
; ---------------------------------------------------------------------------

[
  "at_page"
  "at_using"
  "at_model"
  "at_inject"
  "at_implements"
  "at_layout"
  "at_inherits"
  "at_attribute"
  "at_typeparam"
  "at_namespace"
  "at_rendermode"
  "at_preservewhitespace"
  "at_addtaghelper"
  "at_removetaghelper"
  "at_taghelperprefix"
  "at_block"
  "at_section"
  "at_lock"
  "at_if"
  "at_switch"
  "at_for"
  "at_foreach"
  "at_while"
  "at_do"
  "at_try"
  "at_implicit"
  "at_explicit"
] @keyword

(razor_rendermode) @constant
(razor_attribute_name) @attribute
(razor_attribute_modifier) @attribute

; ---------------------------------------------------------------------------
; Comments
; ---------------------------------------------------------------------------

(razor_comment) @comment
(html_comment) @comment
(comment) @comment

; ---------------------------------------------------------------------------
; C# — identifiers, types, functions
; ---------------------------------------------------------------------------

(identifier) @variable

; Functions and methods
(method_declaration name: (identifier) @function)
(local_function_statement name: (identifier) @function)
(invocation_expression
  (member_access_expression name: (identifier) @function))
(invocation_expression
  (identifier) @function)

; Type declarations
(class_declaration name: (identifier) @type)
(interface_declaration name: (identifier) @type)
(enum_declaration name: (identifier) @type)
(struct_declaration (identifier) @type)
(record_declaration (identifier) @type)
(namespace_declaration name: (identifier) @type)

; Type references
(generic_name (identifier) @type)
(type_argument_list (identifier) @type)
(parameter type: (identifier) @type)
(base_list (identifier) @type)
(as_expression right: (identifier) @type)
(is_expression right: (identifier) @type)
(_ type: (identifier) @type)
(predefined_type) @type.builtin

; Constructors
(constructor_declaration name: (identifier) @constructor)
(destructor_declaration name: (identifier) @constructor)

; Parameters and type parameters
(parameter name: (identifier) @variable.parameter)
(type_parameter (identifier) @property.definition)
(type_parameter_constraints_clause (identifier) @property.definition)

; Enum members
(enum_member_declaration (identifier) @property.definition)

; Attributes
(attribute name: (identifier) @attribute)

; ---------------------------------------------------------------------------
; C# — literals
; ---------------------------------------------------------------------------

[
  (integer_literal)
  (real_literal)
] @number

[
  (character_literal)
  (string_literal)
  (raw_string_literal)
  (verbatim_string_literal)
  (interpolated_string_expression)
  (interpolation_start)
  (interpolation_quote)
] @string

(escape_sequence) @string.escape

[
  (boolean_literal)
  (null_literal)
] @constant.builtin

; ---------------------------------------------------------------------------
; C# — keywords
; ---------------------------------------------------------------------------

[
  (modifier)
  (implicit_type)
  "this"
] @keyword

[
  "as"
  "base"
  "break"
  "case"
  "catch"
  "checked"
  "class"
  "continue"
  "default"
  "delegate"
  "do"
  "else"
  "enum"
  "event"
  "explicit"
  "extern"
  "finally"
  "for"
  "foreach"
  "goto"
  "if"
  "implicit"
  "in"
  "interface"
  "is"
  "lock"
  "namespace"
  "new"
  "operator"
  "out"
  "params"
  "record"
  "ref"
  "return"
  "sizeof"
  "stackalloc"
  "static"
  "struct"
  "switch"
  "throw"
  "try"
  "typeof"
  "unchecked"
  "using"
  "while"
  "await"
  "yield"
  "get"
  "set"
  "init"
  "add"
  "remove"
  "when"
  "where"
  "from"
  "select"
  "with"
  "let"
  "global"
  "alias"
  "notnull"
] @keyword

; ---------------------------------------------------------------------------
; C# — punctuation and operators
; ---------------------------------------------------------------------------

[";" "." ","] @punctuation.delimiter

[
  "+" "-" "*" "/" "%"
  "++" "--"
  "+=" "-=" "*=" "/=" "%="
  "==" "!=" "<=" ">="
  "&&" "||" "!"
  "&" "|" "^" "~"
  "&=" "|=" "^="
  "<<" ">>" ">>>"
  "<<=" ">>=" ">>>="
  "=>"
  "?" "??" "??="
  ":"
] @operator

[
  "(" ")"
  "[" "]"
  "{" "}"
  (interpolation_brace)
] @punctuation.bracket
