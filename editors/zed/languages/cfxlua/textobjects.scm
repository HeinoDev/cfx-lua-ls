; From github.com/zed-extensions/lua (commit ce3fde1), Apache-2.0: see LICENSE-APACHE in this folder.
(function_definition
  body: (_) @function.inside) @function.around

(function_declaration
  body: (_) @function.inside) @function.around

(comment)+ @comment.around
