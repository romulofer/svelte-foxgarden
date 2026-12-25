//! The tags and blocks of a component's markup: where a tag, an attribute, its
//! value or a block is being typed, names spelled with `-` in its styles, and
//! what a just-typed `>`, `</` or `{/` calls for.

use fg_extension::emmet::{Abbreviation, MarkupStyle};
use fg_extension::{
    AttributeQuotes, CompletionSite, MarkupNames, TagBraces, TagClose, TagKinds, TagPart, TagPartKind, Walk, abbreviation_at,
    end_typed, entity_names, entity_start, html_names, is_in_tag, names_of_part, tag_part_at, walk_tree,
};
use tree_sitter::{Node, Tree};

const TAGS: TagKinds = TagKinds {
    start: "start_tag",
    // The second is one that closes nothing: the parser takes it so where an
    // end tag before it is missing.
    end: &["end_tag", "erroneous_end_tag"],
    void_elements: html_names::VOID_TAGS,
    // `<Link>` is a component, `<link>` is not.
    ignores_case: false,
    has_fragments: false,
};

/// The nodes that open and close a block, by its name.
const BLOCKS: &[(&str, &str, &str)] = &[
    ("if", "if_start", "if_end"),
    ("each", "each_start", "each_end"),
    ("await", "await_start", "await_end"),
    ("key", "key_start", "key_end"),
    ("snippet", "snippet_start", "snippet_end"),
];

pub(crate) fn completion_site(tree: &Tree, source: &str, byte: usize) -> Option<CompletionSite> {
    let before = source.get(..byte)?;
    match text_around(tree, byte) {
        Some("style_element") => {
            let word = before.trim_end_matches(|c: char| c.is_alphanumeric() || c == '_' || c == '-');
            return Some(CompletionSite { word_start: word.len(), server_only: false });
        }
        Some("script_element" | "comment") => return None,
        _ => {}
    }
    if let Some(word_start) = block_name(before) {
        return Some(CompletionSite { word_start, server_only: true });
    }
    let Some(part) = part_at(tree, before) else {
        return entity_at(tree, before).map(|word_start| CompletionSite { word_start, server_only: true });
    };
    let server_only = match part.kind {
        TagPartKind::TagName | TagPartKind::Attribute => true,
        // The values the server knows, asked for at the quote. It knows none
        // for a class list, where the file's own words are of use.
        TagPartKind::QuotedValue => before.ends_with(['"', '\'']),
        TagPartKind::BareValue => return None,
    };
    Some(CompletionSite { word_start: part.start, server_only })
}

fn part_at(tree: &Tree, before: &str) -> Option<TagPart> {
    tag_part_at(before, TagBraces::CodeInQuotes, |at| text_around(tree, at + 1).is_none())
}

fn is_tag_open(tree: &Tree, before: &str) -> bool {
    is_in_tag(before, TagBraces::CodeInQuotes, |at| text_around(tree, at + 1).is_none())
}

/// Where the entity being typed in an element's text starts.
fn entity_at(tree: &Tree, before: &str) -> Option<usize> {
    let start = entity_start(before)?;
    (text_around(tree, start + 1).is_none() && !is_tag_open(tree, before)).then_some(start)
}

pub(crate) fn markup_names(tree: &Tree, source: &str, byte: usize) -> Option<MarkupNames> {
    let before = source.get(..byte)?;
    if text_around(tree, byte).is_some() {
        return None;
    }
    let names = match part_at(tree, before) {
        Some(part) => names_of_part(before, part, MarkupStyle::Svelte),
        None => entity_at(tree, before).map(|_| entity_names())?,
    };
    Some(MarkupNames { names, beside_server: false })
}

pub(crate) fn abbreviation(tree: &Tree, source: &str, byte: usize) -> Option<Abbreviation> {
    abbreviation_at(source, byte, MarkupStyle::Svelte, |start| {
        let is_markup = text_around(tree, start + 1).is_none() && !is_tag_open(tree, &source[..start]);
        is_markup.then(|| TAGS.innermost_open(tree, source, start).map(|(name, _)| name))
    })
}

pub(crate) fn attribute_quotes(tree: &Tree, source: &str, byte: usize) -> Option<AttributeQuotes> {
    let before = source.get(..byte)?.strip_suffix('=')?;
    let part = part_at(tree, before)?;
    (part.kind == TagPartKind::Attribute && part.start < before.len()).then_some(AttributeQuotes { or_braces: true })
}

pub(crate) fn closing_tag(tree: &Tree, source: &str, byte: usize) -> Option<TagClose> {
    let before = source.get(..byte)?;
    // Before the parser's word on it: an unfinished `{/` may pass for code.
    if before.ends_with("{/") {
        let holds_code = matches!(text_around(tree, byte - 1), Some("script_element" | "style_element" | "comment"));
        // An attribute's value may be a regular expression: `match={/a/}`.
        if holds_code || tag_part_at(&before[..byte - 2], TagBraces::CodeInQuotes, |_| true).is_some() {
            return None;
        }
        let name = innermost_open_block(tree, source, byte - 2)?;
        return Some(end_typed(source, byte - 2..byte, &format!("{{/{name}}}"), '}'));
    }
    text_around(tree, byte).is_none().then(|| TAGS.closing_tag(tree, source, byte)).flatten()
}

/// What holds the character before `byte` when it is not markup: a
/// `script_element`, a `style_element`, a `comment`, or the code in `{...}`.
fn text_around(tree: &Tree, byte: usize) -> Option<&'static str> {
    let leaf = tree.root_node().descendant_for_byte_range(byte.checked_sub(1)?, byte)?;
    match leaf.kind() {
        "comment" => Some("comment"),
        "raw_text" => leaf.parent().map(|element| element.kind()),
        "svelte_raw_text" => Some("svelte_raw_text"),
        _ => None,
    }
}

/// Where the name after the `{#`, `{:` or `{@` at the end of `before` starts.
fn block_name(before: &str) -> Option<usize> {
    let word = before.trim_end_matches(|c: char| c.is_ascii_lowercase());
    ["{#", "{:", "{@"].iter().any(|sign| word.ends_with(sign)).then_some(word.len())
}

/// The name of the last block before `byte` still waiting for its end.
fn innermost_open_block(tree: &Tree, source: &str, byte: usize) -> Option<&'static str> {
    let mut open: Vec<&'static str> = Vec::new();
    walk_tree(tree.root_node(), |node, _| {
        if node.start_byte() >= byte {
            return Walk::Stop;
        }
        if let Some((name, ..)) = BLOCKS.iter().find(|(_, start, _)| node.kind() == *start) {
            open.push(name);
            return Walk::Skip;
        }
        if let Some(name) = ended_block(node, source)
            && let Some(at) = open.iter().rposition(|other| *other == name)
        {
            open.truncate(at);
        }
        Walk::Descend
    });
    open.pop()
}

/// The name of the block that `node` ends. Where a tag inside of the block is
/// not closed, the parser takes `{/if}` for an expression.
fn ended_block(node: Node, source: &str) -> Option<&'static str> {
    if let Some((name, ..)) = BLOCKS.iter().find(|(_, _, end)| node.kind() == *end) {
        return Some(name);
    }
    let text = source.get(node.byte_range()).filter(|_| node.kind() == "expression")?;
    let written = text.strip_prefix("{/").map(|rest| rest.trim_end_matches('}').trim());
    BLOCKS.iter().find(|(name, ..)| Some(*name) == written).map(|(name, ..)| *name)
}

#[cfg(test)]
#[path = "markup_test.rs"]
mod markup_test;
