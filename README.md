# 🦀 Parsola: A SQL Parser in Rust

Parsola is a lightweight, zero-copy SQL parser written in Rust, built as part of a hands-on learning journey into database systems and systems programming. 

It currently compiles SQL query strings into a structured Abstract Syntax Tree (AST) and prints it using a custom-designed ASCII tree formatter.

---

## 🚀 Key Features

*   **Zero-Copy Lexer:** Scans SQL query strings into token streams without allocating new strings, borrowing lifespans directly from the input text (`Token<'a>`).
*   **Recursive Descent Parser:** Handles statement structures for:
    *   `SELECT` (columns projection, table source, and optional filtering conditions).
    *   `CREATE TABLE` (schema definitions with column types like `INT` and `TEXT`).
    *   `INSERT INTO` (inserting literals: numbers, strings, booleans, and nulls).
*   **Pratt Parsing:** Implements Top-Down Operator Precedence parsing to guarantee correct grouping of expressions based on logical operator binding power (e.g., `AND` binding tighter than `OR` or comparisons like `>=` and `!=`).
*   **ASCII Tree Visualizer:** Formats the AST into a beautiful hierarchical directory-like ASCII tree structure inside the CLI.

---

## 🛠️ Getting Started

### Prerequisites

Make sure you have Rust and Cargo installed:
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### Running the Demo

To run the built-in test suite which parses `SELECT`, `CREATE TABLE`, and `INSERT` examples:

```bash
cargo run
```

### Sample CLI Tree Output

When you run the project, the parser processes SQL inputs and outputs representations like the following:

```text
Query: SELECT id, title FROM tasks WHERE priority >= 2 AND status != 'pending';
-----------------------------------------
Parsed AST Tree:
Select
├── Projection: [id, title]
├── From: tasks
└── Where
    └── Binary: And
        ├── Binary: GreaterThanOrEqual
        │   ├── Identifier: priority
        │   └── Literal: Integer(2)
        └── Binary: NotEquals
            ├── Identifier: status
            └── Literal: Text("pending")
```
