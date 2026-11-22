# mermaid-utf8

Render supported Mermaid diagrams as Unicode box-drawing text. The renderer is
adapted from the Apache-2.0-licensed implementation in
[xai-org/grok-build](https://github.com/xai-org/grok-build).

Plain rendering is available by default:

```rust
let diagram = mermaid_utf8::render_plain("graph TD\n  A[Start] --> B[End]", Some(80));
```

Enable the `html` feature to use `mermaid_utf8::render_html`. HTML output uses
the CSS classes `b` (border), `n` (node text), `e` (edge), `el` (edge label),
and `t` (title); italic runs also receive `i`.

## Rendered examples

Examples covering each supported diagram type, including both `flowchart` and
`graph` headers, are available as [HTML](examples/generated/examples.html) and
[Markdown](examples/generated/examples.md).
