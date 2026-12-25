use super::*;

/// The source without its `|` caret marker, the marker's byte, and the parse.
fn parsed(marked: &str) -> (String, usize, Tree) {
    let byte = marked.find('|').expect("a caret marker");
    let source = marked.replacen('|', "", 1);
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&tree_sitter_svelte_ng::LANGUAGE.into()).unwrap();
    let tree = parser.parse(&source, None).unwrap();
    (source, byte, tree)
}

fn site_at(marked: &str) -> Option<(String, bool)> {
    let (source, byte, tree) = parsed(marked);
    completion_site(&tree, &source, byte).map(|site| (source[site.word_start..byte].to_string(), site.server_only))
}

/// The source after what is open is closed, with the caret marked.
fn closed(marked: &str) -> Option<String> {
    let (mut source, byte, tree) = parsed(marked);
    let close = closing_tag(&tree, &source, byte)?;
    source.replace_range(close.range, &close.text);
    source.insert(close.caret, '|');
    Some(source)
}

#[test]
fn a_tag_name_an_attribute_and_a_block_are_the_servers() {
    for (marked, typed) in [
        ("<|>", ""),
        ("<Bu|>", "Bu"),
        ("{#if a}<Bu|>{/if}", "Bu"),
        ("<p>{a}</p><svelte:he|", "svelte:he"),
        ("<button |>x</button>", ""),
        ("<button onclick={() => a > b} on:cl|>x</button>", "on:cl"),
        ("<button class=\"a {b ? 'c' : ''}\" aria-la|>x</button>", "aria-la"),
        ("<input type=\"|\">", ""),
        ("{#|}", ""),
        ("<p>{#ea|}</p>", "ea"),
        ("{#if a}b{:el|}{/if}", "el"),
        ("{@ht|}", "ht"),
    ] {
        assert_eq!(site_at(marked), Some((typed.to_string(), true)), "{marked}");
    }
}

#[test]
fn a_class_and_a_style_keep_their_dashes_and_the_files_words() {
    assert_eq!(site_at("<p class=\"a {b} card-ti|\">x</p>"), Some(("card-ti".to_string(), false)));
    assert_eq!(site_at("<style>a { font-si| }</style>"), Some(("font-si".to_string(), false)));
}

#[test]
fn text_and_code_are_no_tag() {
    for marked in [
        "<p>he|</p>",
        "<p>{fo|}</p>",
        "<p onclick={() => fo|}>x</p>",
        "<p class=\"a {fo|}\">x</p>",
        "{#if a <b|}x{/if}",
        "<p title=|>x</p>",
        "<p>x</p|>",
        "<!-- <di| -->",
        "<script>a <b|</script>",
    ] {
        assert_eq!(site_at(marked), None, "{marked}");
    }
}

#[test]
fn a_start_tag_gets_its_end_tag() {
    for (marked, expected) in [
        ("<div>|", "<div>|</div>"),
        ("<Link>|", "<Link>|</Link>"),
        ("<svelte:head>|", "<svelte:head>|</svelte:head>"),
        ("<Menu.Item>|", "<Menu.Item>|</Menu.Item>"),
        ("<script>|", "<script>|</script>"),
        ("{#if a}\n<div>|\n{/if}\n<p>x</p>", "{#if a}\n<div>|</div>\n{/if}\n<p>x</p>"),
        ("<ul>{#each a as b}<li>|{/each}</ul>", "<ul>{#each a as b}<li>|</li>{/each}</ul>"),
        ("<div><div>|</div>", "<div><div>|</div></div>"),
        ("<button onclick={() => a > b}>|", "<button onclick={() => a > b}>|</button>"),
    ] {
        assert_eq!(closed(marked).as_deref(), Some(expected), "{marked}");
    }
}

#[test]
fn a_tag_already_closed_or_void_and_code_get_nothing() {
    for marked in [
        "<div>|</div>",
        "<Link>|</Link>",
        "{#if a}<div>|</div>{/if}",
        "{#if a}<div>|</div><p>{/if}",
        "<br>|",
        "<Link />|",
        "<div></div>|",
        "<p onclick={() =>|}>x</p>",
        "<p>{a >| b}</p>",
        "{#if a >| b}x{/if}",
        "<!-- <div>| -->",
        "<script>a >| b</script>",
    ] {
        assert_eq!(closed(marked), None, "{marked}");
    }
}

#[test]
fn an_end_tag_being_typed_is_named_after_the_innermost_open_element() {
    for (marked, expected) in [
        ("<div><p>x</|></div>", "<div><p>x</p>|</div>"),
        ("{#if a}\n<p>x</|>\n{/if}", "{#if a}\n<p>x</p>|\n{/if}"),
        ("{#if a}<Link>x</|{/if}", "{#if a}<Link>x</Link>|{/if}"),
        ("<p>x</|></p>", "<p>x</p>|"),
    ] {
        assert_eq!(closed(marked).as_deref(), Some(expected), "{marked}");
    }
    assert_eq!(closed("<p></p></|>"), None);
}

#[test]
fn a_blocks_end_being_typed_is_named_after_the_innermost_open_block() {
    for (marked, expected) in [
        ("{#if a}<p>b</p>{/|}", "{#if a}<p>b</p>{/if}|"),
        ("{#if a}{#each b as c}<p>c</p>{/|}\n<div>x</div>", "{#if a}{#each b as c}<p>c</p>{/each}|\n<div>x</div>"),
        ("{#if a}{#each b as c}<p>c</p>{/each}{:else}x{/|}", "{#if a}{#each b as c}<p>c</p>{/each}{:else}x{/if}|"),
        ("{#if a}<p>{/if}{#key b}x{/|}", "{#if a}<p>{/if}{#key b}x{/key}|"),
        ("{#snippet a(b)}x{/|", "{#snippet a(b)}x{/snippet}|"),
        ("{#await a}x{:then b}y{/|}{/await}", "{#await a}x{:then b}y{/await}|"),
    ] {
        assert_eq!(closed(marked).as_deref(), Some(expected), "{marked}");
    }
    for marked in ["{/|}", "{#if a}x{/if}{/|}", "{#if a}x{/if}<script>{/|</script>", "{#if a}<b c={/|}>x</b>{/if}"] {
        assert_eq!(closed(marked), None, "{marked}");
    }
}

#[test]
fn an_abbreviation_is_expanded_in_markup_alone() {
    let expanded = |marked: &str| {
        let (mut source, byte, tree) = parsed(marked);
        let found = abbreviation(&tree, &source, byte)?;
        source.replace_range(found.start..byte, &found.text);
        Some(source)
    };
    for (marked, expected) in [
        ("<script>\nimport Card from './Card.svelte';\n</script>\n\nCard.b|\n", "<script>\nimport Card from './Card.svelte';\n</script>\n\n<Card class=\"b\">${cursor}</Card>\n"),
        ("{#if a}\n  p{b}|\n{/if}", "{#if a}\n  <p>b</p>${cursor}\n{/if}"),
        ("<ul>\n  .a|\n</ul>", "<ul>\n  <li class=\"a\">${cursor}</li>\n</ul>"),
    ] {
        assert_eq!(expanded(marked).as_deref(), Some(expected), "{marked}");
    }
    for marked in ["<script>\na.b|\n</script>", "<style>\na.b|\n</style>", "<p>{\na.b|}</p>", "<p\n title|>"] {
        assert_eq!(expanded(marked), None, "{marked}");
    }
}

#[test]
fn names_entities_and_quotes_are_told() {
    let names = |marked: &str| {
        let (source, byte, tree) = parsed(marked);
        Some(markup_names(&tree, &source, byte)?.names.into_iter().map(|name| name.label).collect::<Vec<_>>())
    };
    assert!(names("<a |>").unwrap().iter().any(|name| name == "href"));
    assert!(names("<p>a &nb|</p>").unwrap().iter().any(|name| name == "&nbsp;"));
    assert_eq!(names("<p>{a &b|}</p>"), None);
    assert_eq!(site_at("<p>{a &b|}</p>"), None);
    assert_eq!(site_at("<p>a &nb|</p>"), Some(("&nb".to_string(), true)));

    let quotes = |marked: &str| {
        let (source, byte, tree) = parsed(marked);
        attribute_quotes(&tree, &source, byte).is_some()
    };
    assert!(quotes("<a class=|>") && quotes("<input bind:value=|>"));
    assert!(!quotes("<p>{a=|}</p>") && !quotes("<script>a=|</script>") && !quotes("<p on={() => a=|}>"));
}
