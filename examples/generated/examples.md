# Mermaid Renderer Examples

## Flowchart

```mermaid
flowchart LR
  request[HTTP request] -->|validate| auth{Authorized?}
  auth -->|yes| handler[Route handler]
  auth -->|no| reject[Return 401]
```

```text

                                           yes       ┌───────────────┐
                                          ┌─────────▶│ Route handler │
┌──────────────┐ validate  ╭─────────────╮│          └───────────────┘
│ HTTP request ├──────────▶│ Authorized? ├┤
└──────────────┘           ╰─────────────╯│no        ┌────────────┐
                                          └─────────▶│ Return 401 │
                                                     └────────────┘
```

## Graph with subgraph

```mermaid
graph TD
  subgraph Pipeline
    parse[Parse source] --> layout[Place nodes]
  end
  layout --> draw[Draw output]
```

```text
┌ Pipeline ──────┐
│┌──────────────┐│
││ Parse source ││
│└───────┬──────┘│
│        │       │
│        ▼       │
│ ┌─────────────┐│
│ │ Place nodes ││
│ └─────────────┘│
└────────┬───────┘
         │
         ▼
  ┌─────────────┐
  │ Draw output │
  └─────────────┘
```

## State diagram

```mermaid
stateDiagram-v2
  [*] --> Ready
  Ready --> Rendering: render request
  Rendering --> Complete: success
  Rendering --> Failed: error
  Complete --> [*]
  Failed --> Ready: retry
```

```text
           ╭───╮
           │ ● │
           ╰─┬─╯
             │
             ▼
         ╭───────╮        retry
         │ Ready │◄─────────────┐
         ╰───┬───╯              │
             │                  │
             ▼render request    │
       ╭───────────╮            │
       │ Rendering │            │
       ╰─────┬─────╯            │
      ┌──────┴──────┐           │
      ▼success      ▼error      │
╭──────────╮   ╭────────╮       │
│ Complete │   │ Failed ├───────┘
╰─────┬────╯   ╰────────╯
      │
      ▼
    ╭───╮
    │ ● │
    ╰───╯
```

## Class diagram

```mermaid
classDiagram
  class Renderer {
    +render(source)
    +max_width
  }
  class Diagram {
    +nodes
    +edges
  }
  Renderer --> Diagram: creates
```

```text
 ┌─────────────────┐
 │    Renderer     │
 ├─────────────────┤
 │ +max_width      │
 ├─────────────────┤
 │ +render(source) │
 └────────┬────────┘
          │
          ▼creates
     ┌─────────┐
     │ Diagram │
     ├─────────┤
     │ +nodes  │
     │ +edges  │
     └─────────┘
```

## ER diagram

```mermaid
erDiagram
  USER ||--o{ SESSION : starts
  SESSION ||--|{ EVENT : contains
  USER {
    string email
    string display_name
  }
  SESSION {
    int id
    date started_at
  }
```

```text
 ┌─────────────────────┐
 │        USER         │
 ├─────────────────────┤
 │ string email        │
 │ string display_name │
 └──────────┬──────────┘
            │
            │1 starts 0..*
   ┌─────────────────┐
   │     SESSION     │
   ├─────────────────┤
   │ int id          │
   │ date started_at │
   └────────┬────────┘
            │
            │1 contains 1..*
        ┌───────┐
        │ EVENT │
        └───────┘
```

## Sequence diagram

```mermaid
sequenceDiagram
  participant CLI as Command line
  participant Renderer
  CLI->>Renderer: render(source)
  Renderer-->>CLI: Unicode diagram
  CLI->>Renderer: render again
  Renderer-->>CLI: cached-free result
```

```text
┌──────────────┐      ┌──────────┐
│ Command line │      │ Renderer │
└───────┬──────┘      └─────┬────┘
        │                   │
        │  render(source)   │
        ├──────────────────▶│
        │                   │
        │  Unicode diagram  │
        │◄╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┤
        │                   │
        │   render again    │
        ├──────────────────▶│
        │                   │
        │cached-free result │
        │◄╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┤
        │                   │
┌───────┴──────┐      ┌─────┴────┐
│ Command line │      │ Renderer │
└──────────────┘      └──────────┘
```

