use std::collections::VecDeque;
use std::env;
use std::fs::File;
use std::io::{self, Read, Write};

#[derive(Debug, Clone)]
enum Token {
    LeftBrace,
    RightBrace,
    LeftParen,
    RightParen,
    Colon,
    Identifier(String),
    Empty, // <>
}
#[derive(Debug, Clone)]
enum FiledValue {
    String(String),
    ChildNode(Vec<PlanNode>),
}

#[derive(Debug, Clone)]
struct PlanNode {
    id: usize,
    node_type: String,
    fields: Vec<(String, FiledValue)>,
}

#[derive(Clone)]
struct Lexer {
    chars: Vec<char>,
    pos: usize,
}

impl Lexer {
    fn new(input: &str) -> Self {
        Lexer {
            chars: input.chars().collect(),
            pos: 0,
        }
    }

    fn peek(&self) -> Option<char> {
        if self.pos < self.chars.len() {
            Some(self.chars[self.pos])
        } else {
            None
        }
    }

    fn advance(&mut self) -> Option<char> {
        if self.pos < self.chars.len() {
            let c = self.chars[self.pos];
            self.pos += 1;
            Some(c)
        } else {
            None
        }
    }

    fn skip_whitespace(&mut self) {
        while let Some(c) = self.peek() {
            if c.is_whitespace() {
                self.advance();
            } else {
                break;
            }
        }
    }

    fn read_identifier(&mut self) -> String {
        let mut s = String::new();
        while let Some(c) = self.peek() {
            if c.is_alphanumeric() || c == '_' || c == '.' || c == '-' {
                s.push(c);
                self.advance();
            } else {
                break;
            }
        }
        s
    }

    fn read_value(&mut self) -> String {
        let mut s = String::new();
        let mut depth = 0;

        while let Some(c) = self.peek() {
            match c {
                '(' | '<' | '{' => {
                    depth += 1;
                    s.push(c);
                    self.advance();
                }
                ')' | '>' | '}' => {
                    if depth > 0 {
                        depth -= 1;
                        s.push(c);
                        self.advance();
                    } else {
                        break;
                    }
                }
                ':' if depth == 0 => break,
                '\n' if depth == 0 => {
                    self.advance();
                    self.skip_whitespace();
                    if let Some(next) = self.peek() {
                        if next == ':' || next == '}' {
                            break;
                        }
                    }
                    s.push(' ');
                }
                _ => {
                    s.push(c);
                    self.advance();
                }
            }
        }
        s.trim().to_string()
    }

    fn next_token(&mut self) -> Option<Token> {
        self.skip_whitespace();
        match self.peek()? {
            '{' => {
                self.advance();
                Some(Token::LeftBrace)
            }
            '}' => {
                self.advance();
                Some(Token::RightBrace)
            }
            '(' => {
                self.advance();
                Some(Token::LeftParen)
            }
            ')' => {
                self.advance();
                Some(Token::RightParen)
            }
            ':' => {
                self.advance();
                Some(Token::Colon)
            }
            '<' => {
                self.advance();
                if let Some('>') = self.peek() {
                    self.advance();
                    Some(Token::Empty)
                } else {
                    Some(Token::Identifier("<".to_string()))
                }
            }
            _ => {
                let id = self.read_identifier();
                if id.is_empty() {
                    None
                } else {
                    Some(Token::Identifier(id))
                }
            }
        }
    }

    fn peek_token(&self) -> Option<Token> {
        let mut temp_lexer = self.clone();
        temp_lexer.next_token()
    }
}

fn parse_node(lexer: &mut Lexer, id_counter: &mut usize) -> Result<PlanNode, String> {
    // Expect {
    match lexer.next_token() {
        Some(Token::LeftBrace) => {}
        _ => return Err("Expected '{'".to_string()),
    }

    // Read node type
    let node_type = match lexer.next_token() {
        Some(Token::Identifier(s)) => s,
        _ => return Err("Expected node type".to_string()),
    };

    *id_counter += 1;
    let mut node = PlanNode {
        id: *id_counter,
        node_type: node_type.clone(),
        fields: Vec::new(),
    };

    // Read fields and child nodes
    loop {
        match lexer.next_token() {
            Some(Token::RightBrace) => break,
            Some(Token::Colon) => {
                // Read field name
                let field_name = match lexer.next_token() {
                    Some(Token::Identifier(s)) => s,
                    _ => continue,
                };

                lexer.skip_whitespace();

                // Check if next token is a child node or a value
                if let Some(Token::LeftBrace) = lexer.peek().and_then(|_| {
                    let saved_pos = lexer.pos;
                    let token = lexer.next_token();
                    lexer.pos = saved_pos;
                    token
                }) {
                    // It's a child node
                    let child = parse_node(lexer, id_counter)?;

                    node.fields
                        .push((field_name, FiledValue::ChildNode(vec![child])))
                } else if let Some(Token::LeftParen) = lexer.peek_token() {
                    let pos = lexer.pos;
                    lexer.advance();

                    match lexer.peek_token() {
                        Some(Token::LeftBrace) => {
                            let mut child_nodes = Vec::new();
                            while let Some(Token::LeftBrace) = lexer.peek_token() {
                                let node = parse_node(lexer, id_counter)?;
                                child_nodes.push(node);
                            }

                            node.fields
                                .push((field_name, FiledValue::ChildNode(child_nodes)))
                        }
                        _ => {
                            // we take normal () as a string
                            lexer.pos = pos;
                            let value = lexer.read_value();
                            node.fields.push((field_name, FiledValue::String(value)));
                        }
                    }
                } else {
                    // It's a value
                    let value = lexer.read_value();
                    node.fields.push((field_name, FiledValue::String(value)));
                }
            }
            None => break,
            _ => {}
        }
    }

    Ok(node)
}

fn get_node_color(node_type: &str) -> &'static str {
    match node_type {
        "AGG" | "WINDOWAGG" => "#FFD700",
        "SORT" => "#87CEEB",
        "SEQSCAN" | "INDEXSCAN" | "BITMAPSCAN" => "#90EE90",
        "NESTLOOP" | "HASHJOIN" | "MERGEJOIN" => "#FFB6C1",
        "HASH" => "#DDA0DD",
        "LIMIT" => "#F0E68C",
        _ => "#E0E0E0",
    }
}

fn truncate_value(value: &str, max_len: usize) -> String {
    if value.len() > max_len {
        format!("{}...", &value[..max_len])
    } else {
        value.to_string()
    }
}

fn escape_html(s: &str) -> String {
    s.replace("&", "&amp;")
        .replace("<", "&lt;")
        .replace(">", "&gt;")
        .replace("\"", "&quot;")
}

fn write_dot(node: &PlanNode, out: &mut dyn Write) -> io::Result<()> {
    writeln!(out, "digraph plan {{")?;
    writeln!(out, "  rankdir=TB;")?;
    writeln!(out, "  node [shape=plaintext];")?;
    writeln!(out)?;

    // Collect all nodes using BFS
    let mut all_nodes = Vec::new();
    let mut queue = VecDeque::new();
    queue.push_back(node);

    while let Some(n) = queue.pop_front() {
        all_nodes.push(n);

        // Add all child nodes from fields to the queue
        for (_, value) in &n.fields {
            if let FiledValue::ChildNode(children) = value {
                for child in children {
                    queue.push_back(child);
                }
            }
        }
    }

    // Write all node definitions
    for n in &all_nodes {
        let color = get_node_color(&n.node_type);

        // Build HTML table
        writeln!(out, "  node{} [label=<", n.id)?;
        writeln!(
            out,
            "    <TABLE BORDER=\"1\" CELLBORDER=\"1\" CELLSPACING=\"0\" CELLPADDING=\"4\" BGCOLOR=\"{}\">",
            color
        )?;
        writeln!(
            out,
            "      <TR><TD COLSPAN=\"2\"><B>{}</B></TD></TR>",
            escape_html(&n.node_type)
        )?;

        // Display all fields with ports for child nodes
        let mut field_index = 0;
        for (name, value) in &n.fields {
            match value {
                FiledValue::String(s) => {
                    let display_value = truncate_value(s, 80);
                    writeln!(
                        out,
                        "      <TR><TD ALIGN=\"LEFT\"><B>{}</B></TD><TD ALIGN=\"LEFT\">{}</TD></TR>",
                        escape_html(name),
                        escape_html(&display_value)
                    )?;
                }
                FiledValue::ChildNode(children) => {
                    // Create a port for this field so we can draw edges from it
                    let child_refs: Vec<String> =
                        children.iter().map(|c| format!("node{}", c.id)).collect();
                    let child_str = child_refs.join(", ");
                    writeln!(
                        out,
                        "      <TR><TD ALIGN=\"LEFT\" PORT=\"f{}\"><B>{}</B></TD><TD ALIGN=\"LEFT\">&rarr; {}</TD></TR>",
                        field_index,
                        escape_html(name),
                        escape_html(&child_str)
                    )?;
                    field_index += 1;
                }
            }
        }

        writeln!(out, "    </TABLE>")?;
        writeln!(out, "  >];")?;
        writeln!(out)?;
    }

    // Write all edges from field ports to child nodes
    for n in &all_nodes {
        let mut field_index = 0;
        for (_, value) in &n.fields {
            if let FiledValue::ChildNode(children) = value {
                for child in children {
                    // Draw edge from the field port to the child node
                    writeln!(out, "  node{}:f{} -> node{};", n.id, field_index, child.id)?;
                }
                field_index += 1;
            }
        }
    }

    writeln!(out, "}}")?;
    Ok(())
}

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();

    let input_data = if args.len() > 1 {
        std::fs::read_to_string(&args[1])?
    } else {
        let mut buffer = String::new();
        io::stdin().read_to_string(&mut buffer)?;
        buffer
    };

    let output_file = if args.len() > 2 { &args[2] } else { "plan.dot" };

    let mut lexer = Lexer::new(&input_data);
    let mut id_counter = 0;

    match parse_node(&mut lexer, &mut id_counter) {
        Ok(root) => {
            let mut file = File::create(output_file)?;
            write_dot(&root, &mut file)?;
            println!("Graphviz DOT file written to {}", output_file);
            println!("Render with: dot -Tpng {} -o plan.png", output_file);
        }
        Err(e) => {
            eprintln!("Parse error: {}", e);
            std::process::exit(1);
        }
    }

    Ok(())
}
