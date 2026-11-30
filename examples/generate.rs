use std::error::Error;
use std::fs;
use std::path::Path;

const OUTPUT_DIR: &str = "examples/generated";
const MAX_WIDTH: usize = 100;
const EXAMPLES: &[(&str, &str)] = &[
    (
        "Flowchart",
        "flowchart LR\n  request[HTTP request] -->|validate| auth{Authorized?}\n  auth -->|yes| handler[Route handler]\n  auth -->|no| reject[Return 401]",
    ),
    (
        "Graph with subgraph",
        "graph TD\n  subgraph Pipeline\n    parse[Parse source] --> layout[Place nodes]\n  end\n  layout --> draw[Draw output]",
    ),
    (
        "State diagram",
        "stateDiagram-v2\n  [*] --> Ready\n  Ready --> Rendering: render request\n  Rendering --> Complete: success\n  Rendering --> Failed: error\n  Complete --> [*]\n  Failed --> Ready: retry",
    ),
    (
        "Class diagram",
        "classDiagram\n  class Renderer {\n    +render(source)\n    +max_width\n  }\n  class Diagram {\n    +nodes\n    +edges\n  }\n  Renderer --> Diagram: creates",
    ),
    (
        "ER diagram",
        "erDiagram\n  USER ||--o{ SESSION : starts\n  SESSION ||--|{ EVENT : contains\n  USER {\n    string email\n    string display_name\n  }\n  SESSION {\n    int id\n    date started_at\n  }",
    ),
    (
        "Sequence diagram",
        "sequenceDiagram\n  participant CLI as Command line\n  participant Renderer\n  CLI->>Renderer: render(source)\n  Renderer-->>CLI: Unicode diagram\n  CLI->>Renderer: render again\n  Renderer-->>CLI: cached-free result",
    ),
];

fn main() -> Result<(), Box<dyn Error>> {
    let output_dir = Path::new(OUTPUT_DIR);
    if output_dir.exists() {
        fs::remove_dir_all(output_dir)?;
    }
    fs::create_dir_all(output_dir)?;

    generate_markdown(output_dir)?;
    #[cfg(feature = "html")]
    generate_html(output_dir)?;

    println!("generated examples");
    Ok(())
}

fn generate_markdown(output_dir: &Path) -> Result<(), Box<dyn Error>> {
    let mut markdown = String::from("# Mermaid Renderer Examples\n\n");
    for (name, source) in EXAMPLES {
        let plain = mermaid_utf8::render_plain(source, Some(MAX_WIDTH))
            .ok_or_else(|| format!("empty Mermaid input for {name}"))?;

        markdown.push_str(&format!(
            "## {name}\n\n```mermaid\n{source}\n```\n\n```text\n{plain}\n```\n\n"
        ));
    }

    fs::write(output_dir.join("examples.md"), markdown)?;
    Ok(())
}

#[cfg(feature = "html")]
fn generate_html(output_dir: &Path) -> Result<(), Box<dyn Error>> {
    fn html_document(sections: &str) -> String {
        format!(
            "<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<title>Mermaid Renderer Examples</title>\n<style>\nbody {{ margin: 2rem; background: #f5f7fa; color: #17212b; font: 16px/1.5 ui-monospace, SFMono-Regular, Menlo, monospace; }}\nsection {{ padding: 1rem 0 2rem; border-bottom: 1px solid #cbd5df; }}\nh2 {{ font: 600 1.1rem/1.4 system-ui, sans-serif; }}\npre {{ overflow-x: auto; width: fit-content; max-width: 100%; padding: 1rem; border: 1px solid #cbd5df; background: #fff; }}\npre.diagram {{ padding: 1.5rem; }}\ndetails {{ margin-bottom: 1rem; font: 14px/1.5 system-ui, sans-serif; }}\n.b, .e {{ color: #536273; }}\n.n {{ color: #075985; font-weight: 600; }}\n.el {{ color: #9a3412; font-style: italic; }}\n.t {{ font-weight: 700; }}\n.i {{ font-style: italic; }}\n@media (max-width: 600px) {{ body {{ margin: 1rem; }} pre.diagram {{ padding: 1rem; }} }}\n</style>\n</head>\n<body>\n<h1>Mermaid Renderer Examples</h1>\n{sections}</body>\n</html>\n"
        )
    }

    fn escape_html(source: &str) -> String {
        source
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
    }

    let mut html_sections = String::new();
    for (name, source) in EXAMPLES {
        let html = mermaid_utf8::render_html(source, Some(MAX_WIDTH))
            .ok_or_else(|| format!("empty Mermaid input for {name}"))?;

        html_sections.push_str(&format!(
            "<section>\n<h2>{name}</h2>\n<details>\n<summary>Mermaid source</summary>\n<pre><code>{}</code></pre>\n</details>\n<pre class=\"diagram\">{html}</pre>\n</section>\n",
            escape_html(source)
        ));
    }

    fs::write(
        output_dir.join("examples.html"),
        html_document(&html_sections),
    )?;
    Ok(())
}
