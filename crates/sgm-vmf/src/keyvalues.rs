//! Minimal writer for the text format shared by Valve tools.

use std::fmt::Write;

/// A named block with properties and nested blocks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
    name: &'static str,
    properties: Vec<(&'static str, String)>,
    children: Vec<Node>,
}

impl Node {
    /// Creates an empty block.
    #[must_use]
    pub const fn new(name: &'static str) -> Self {
        Self {
            name,
            properties: Vec::new(),
            children: Vec::new(),
        }
    }

    /// Adds a property and returns the block, for chaining.
    #[must_use]
    pub fn with(mut self, key: &'static str, value: impl ToString) -> Self {
        self.properties.push((key, sanitize(&value.to_string())));
        self
    }

    /// Changes a property that was already added.
    #[must_use]
    pub fn replace(mut self, key: &'static str, value: impl ToString) -> Self {
        self.properties.retain(|(other, _)| *other != key);
        self.with(key, value)
    }

    /// Tells whether a property has the given value.
    pub fn has(&self, key: &str, value: &str) -> bool {
        self.properties
            .iter()
            .any(|(other, found)| *other == key && found == value)
    }

    /// Adds nested blocks and returns the block, for chaining.
    #[must_use]
    pub fn with_children(mut self, children: impl IntoIterator<Item = Self>) -> Self {
        self.children.extend(children);
        self
    }

    /// Appends the block to `out`, indented with tabs like Hammer does.
    pub fn write(&self, out: &mut String) {
        self.write_indented(out, 0);
    }

    /// Recursive part of [`Node::write`].
    fn write_indented(&self, out: &mut String, depth: usize) {
        let indent = "\t".repeat(depth);
        // Writing to a String cannot fail, so the results are ignored.
        let _ = writeln!(out, "{indent}{}\n{indent}{{", self.name);
        for (key, value) in &self.properties {
            let _ = writeln!(out, "{indent}\t\"{key}\" \"{value}\"");
        }
        for child in &self.children {
            child.write_indented(out, depth + 1);
        }
        let _ = writeln!(out, "{indent}}}");
    }
}

/// Replaces the characters that would end a value early.
///
/// The format has no escape sequence that every Valve tool understands.
fn sanitize(value: &str) -> String {
    value
        .chars()
        .map(|c| match c {
            '"' => '\'',
            c if c.is_control() => ' ',
            c => c,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_nested_blocks() {
        let node = Node::new("world")
            .with("id", 1)
            .with_children([Node::new("solid").with("id", 2)]);
        let mut out = String::new();
        node.write(&mut out);
        assert_eq!(
            out,
            "world\n{\n\t\"id\" \"1\"\n\tsolid\n\t{\n\t\t\"id\" \"2\"\n\t}\n}\n"
        );
    }

    #[test]
    fn values_cannot_break_out_of_their_quotes() {
        let mut out = String::new();
        Node::new("a").with("k", "x\"\n}\ny").write(&mut out);
        assert_eq!(out, "a\n{\n\t\"k\" \"x' } y\"\n}\n");
    }
}
