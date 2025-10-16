use crate::types::{FieldValue, PlanNode};
use std::collections::VecDeque;
use std::io::{self, Write};

fn get_node_color(node_type: &str) -> &'static str {
    match node_type {
        "AGG" | "WINDOWAGG" => "#FFD700",
        "SORT" => "#87CEEB",
        "SEQSCAN" | "INDEXSCAN" | "BITMAPSCAN" => "#90EE90",
        "NESTLOOP" | "HASHJOIN" | "MERGEJOIN" => "#FFB6C1",
        "HASH" => "#DDA0DD",
        "LIMIT" => "#F0E68C",
        "PLANNEDSTMT" => "#B0C4DE",
        "TARGETENTRY" => "#F5DEB3",
        "VAR" | "CONST" => "#E6E6FA",
        "AGGREF" => "#FFDAB9",
        "RANGETBLENTRY" | "ALIAS" => "#D3D3D3",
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

pub fn write_dot(node: &PlanNode, out: &mut dyn Write) -> io::Result<()> {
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
            if let FieldValue::ChildNode(children) = value {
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
                FieldValue::String(s) => {
                    let display_value = truncate_value(s, 80);
                    writeln!(
                        out,
                        "      <TR><TD ALIGN=\"LEFT\"><B>{}</B></TD><TD ALIGN=\"LEFT\">{}</TD></TR>",
                        escape_html(name),
                        escape_html(&display_value)
                    )?;
                }
                FieldValue::ChildNode(children) => {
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
            if let FieldValue::ChildNode(children) = value {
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
