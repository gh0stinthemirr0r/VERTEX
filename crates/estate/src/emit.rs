//! Configuration-mode commands for any part of a configuration.

use vertex_xml::NodeRef;

/// Quotes a value the way the PAN-OS CLI expects it.
pub fn quote(value: &str) -> String {
    let plain = !value.is_empty()
        && value.chars().all(|c| {
            c.is_alphanumeric()
                || matches!(c, '-' | '_' | '.' | '/' | ':' | '@' | '$' | ',' | '+' | '*' | '=')
        });
    if plain { value.to_owned() } else { format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\"")) }
}

/// The words after `set` that lead to `node`, without the node's own value.
pub fn set_path(node: NodeRef<'_>) -> Vec<String> {
    let mut chain = vec![node];
    while let Some(parent) = chain.last().and_then(|n| n.parent()) {
        chain.push(parent);
    }
    chain.reverse();
    // Start below the outermost <config>, wherever the document wraps it.
    let start = chain.iter().position(|n| n.tag() == "config").map_or(0, |i| i + 1);
    let mut out = Vec::new();
    let mut i = start;
    while i < chain.len() {
        let n = chain[i];
        let under_config = i > 0 && chain[i - 1].tag() == "config";
        let hidden = match n.tag() {
            // `devices/localhost.localdomain` is implied everywhere.
            "devices" => under_config,
            // So is the virtual system, on a firewall that has only one.
            "vsys" => i >= 2 && chain[i - 2].tag() == "devices" && n.entries().count() == 1,
            _ => false,
        };
        if hidden {
            i += 2;
            continue;
        }
        out.push(word(n));
        i += 1;
    }
    out
}

fn word(n: NodeRef<'_>) -> String {
    match n.name() {
        Some(name) if n.tag() == "entry" => quote(name),
        _ => n.tag().to_owned(),
    }
}

/// `set` commands that recreate `node` and everything under it.
pub fn set_commands(node: NodeRef<'_>) -> Vec<String> {
    let mut path = set_path(node);
    path.insert(0, "set".to_owned());
    let mut out = Vec::new();
    walk(node, &mut path, &mut out);
    out
}

fn walk(node: NodeRef<'_>, path: &mut Vec<String>, out: &mut Vec<String>) {
    if !node.has_children() {
        let mut line = path.join(" ");
        if !node.text().is_empty() {
            line.push(' ');
            line.push_str(&quote(node.text()));
        }
        out.push(line);
        return;
    }
    let members: Vec<String> = node.members().map(quote).collect();
    match members.as_slice() {
        [] => {}
        [one] => out.push(format!("{} {one}", path.join(" "))),
        many => out.push(format!("{} [ {} ]", path.join(" "), many.join(" "))),
    }
    for child in node.children().filter(|c| c.tag() != "member") {
        path.push(word(child));
        walk(child, path, out);
        path.pop();
    }
}
