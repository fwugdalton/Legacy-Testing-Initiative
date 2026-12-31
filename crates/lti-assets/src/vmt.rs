//! Valve Material Type: finds the texture a material uses.

/// What matters to us in a material.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Material {
    /// Value of `$basetexture`, relative to the `materials` folder.
    pub base_texture: Option<String>,
    /// Material this one extends, when it is a `patch`.
    pub include: Option<String>,
    /// The engine refuses portals on it.
    pub no_portal: bool,
    /// The alpha of the texture tells what can be seen through. In other materials it
    /// means something else.
    pub see_through: bool,
}

/// Reads a material.
///
/// Only the outermost block matters. The inner ones hold variations for other
/// graphics settings, except in a patch, whose values live in `insert` or
/// `replace`.
pub fn parse(text: &str) -> Material {
    let mut material = Material::default();
    let mut depth = 0;
    // A word waiting to become a key (before a value) or a block name.
    let mut key: Option<String> = None;
    let mut relevant_block = false;
    for token in tokens(text) {
        match token {
            Token::Open => {
                depth += 1;
                if depth == 2 {
                    relevant_block = matches!(key.as_deref(), Some("insert" | "replace"));
                }
                key = None;
            }
            Token::Close => {
                depth -= 1;
                key = None;
            }
            Token::Word(word) => {
                let Some(name) = key.take() else {
                    key = Some(word.to_lowercase());
                    continue;
                };
                if depth != 1 && !(depth == 2 && relevant_block) {
                    continue;
                }
                match name.as_str() {
                    "$basetexture" => material.base_texture = Some(normalize(word)),
                    "include" => material.include = Some(normalize(word)),
                    "%noportal" => material.no_portal = word.trim() != "0",
                    "$translucent" | "$alphatest" => material.see_through |= word.trim() != "0",
                    _ => {}
                }
            }
        }
    }
    material
}

/// Converts a path to the form used by the packages.
pub fn normalize(path: &str) -> String {
    path.trim().replace('\\', "/").to_lowercase()
}

/// Pieces of the KeyValues text format.
enum Token<'a> {
    Open,
    Close,
    Word(&'a str),
}

/// Splits the text, skipping spaces and `//` comments.
fn tokens(text: &str) -> impl Iterator<Item = Token<'_>> {
    let mut rest = text;
    std::iter::from_fn(move || {
        loop {
            rest = rest.trim_start();
            if rest.starts_with("//") {
                rest = rest.split_once('\n').map_or("", |(_, after)| after);
                continue;
            }
            let first = rest.chars().next()?;
            return Some(match first {
                '{' | '}' => {
                    rest = &rest[1..];
                    if first == '{' {
                        Token::Open
                    } else {
                        Token::Close
                    }
                }
                '"' => {
                    // A missing closing quote takes the rest of the text.
                    let (word, after) = rest[1..].split_once('"').unwrap_or((&rest[1..], ""));
                    rest = after;
                    Token::Word(word)
                }
                _ => {
                    let end = rest
                        .find(|c: char| c.is_whitespace() || "{}\"".contains(c))
                        .unwrap_or(rest.len());
                    let (word, after) = rest.split_at(end);
                    rest = after;
                    Token::Word(word)
                }
            });
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_outer_block_counts() {
        let text = r#"
            "LightmappedGeneric" // a comment with "quotes" and {
            {
                "$BaseTexture" "Metal\Wall048b"
                "%noportal" 1
                "$alphatest" "1"
                $envmaptint "[ 0.6 0.5 0.5 ]"
                "LightmappedGeneric_NoBump_DX8"
                {
                    "$basetexture" "metal/other"
                }
            }"#;
        assert_eq!(
            parse(text),
            Material {
                base_texture: Some("metal/wall048b".into()),
                include: None,
                no_portal: true,
                see_through: true,
            }
        );
    }

    #[test]
    fn patches_point_to_another_material() {
        let text = r#"patch { include "materials/a/b.vmt" insert { "$basetexture" "c" } }"#;
        let material = parse(text);
        assert_eq!(material.include.as_deref(), Some("materials/a/b.vmt"));
        assert_eq!(material.base_texture.as_deref(), Some("c"));
    }

    #[test]
    fn broken_text_does_not_panic() {
        for text in ["", "{{{", "}}}}", "\"open", "a { \"$basetexture\"", "ç {ã}"] {
            assert_eq!(parse(text).base_texture, None);
        }
    }
}
