use crate::lexer::Lexer;
use crate::types::{FieldValue, PlanNode, Token};

pub fn parse_node(lexer: &mut Lexer, id_counter: &mut usize) -> Result<PlanNode, String> {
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
                    let saved_pos = lexer.get_pos();
                    let token = lexer.next_token();
                    lexer.set_pos(saved_pos);
                    token
                }) {
                    // It's a child node
                    let child = parse_node(lexer, id_counter)?;
                    node.fields
                        .push((field_name, FieldValue::ChildNode(vec![child])));
                } else if let Some(Token::LeftParen) = lexer.peek_token() {
                    let pos = lexer.get_pos();
                    lexer.advance();

                    match lexer.peek_token() {
                        Some(Token::LeftBrace) => {
                            let mut child_nodes = Vec::new();
                            while let Some(Token::LeftBrace) = lexer.peek_token() {
                                let node = parse_node(lexer, id_counter)?;
                                child_nodes.push(node);
                            }
                            node.fields
                                .push((field_name, FieldValue::ChildNode(child_nodes)));
                        }
                        _ => {
                            // we take normal () as a string
                            lexer.set_pos(pos);
                            let value = lexer.read_value();
                            node.fields.push((field_name, FieldValue::String(value)));
                        }
                    }
                } else {
                    // It's a value
                    let value = lexer.read_value();
                    node.fields.push((field_name, FieldValue::String(value)));
                }
            }
            None => break,
            _ => {}
        }
    }

    Ok(node)
}
