; From github.com/zed-extensions/lua (commit ce3fde1), Apache-2.0: see LICENSE-APACHE in this folder.
(if_statement
  "end" @end) @indent

(do_statement
  "end" @end) @indent

(while_statement
  "end" @end) @indent

(for_statement
  "end" @end) @indent

(repeat_statement
  "until" @end) @indent

(function_declaration
  "end" @end) @indent

(function_definition
  "end" @end) @indent

(_
  "["
  "]" @end) @indent

(_
  "{"
  "}" @end) @indent

(_
  "("
  ")" @end) @indent
