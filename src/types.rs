#[derive(Debug, Clone)]
pub enum Token {
    LeftBrace,
    RightBrace,
    LeftParen,
    RightParen,
    Colon,
    Identifier(String),
    Empty, // <>
}

#[derive(Debug, Clone)]
pub enum FieldValue {
    String(String),
    ChildNode(Vec<PlanNode>),
}

#[derive(Debug, Clone)]
pub struct PlanNode {
    pub id: usize,
    pub node_type: String,
    pub fields: Vec<(String, FieldValue)>,
}
