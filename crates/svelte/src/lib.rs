//! Svelte support for FoxGarden, as an extension.
//!
//! Contributes the `svelte` language (`.svelte`) with its tree-sitter grammar,
//! a highlight query, node kinds for folding, a file icon, and the Svelte
//! language server (found in the project's `node_modules`, on `PATH`, or in a
//! Node version manager's or npm's global folder).
//!
//! A component embeds JavaScript or TypeScript in `<script>` and CSS in
//! `<style>`, which are highlighted as the languages they are.

use std::path::Path;

use fg_extension::emmet::Abbreviation;
use fg_extension::{
    AttributeQuotes, MarkupNames,
    CommandSpec,
    CURRENT_SCHEMA_VERSION, Capability, Contributions, Extension, ExtensionManifest, FileIcon, GrammarContribution, GrammarSource,
    CommentTokens, CompletionSite, InjectionContribution, LanguageContribution, LanguageId, ModulePathTargets, NodeKinds, ResolvedServerStart, ServerStartContext, TagClose,
};

mod components;
mod kit;
mod markup;
mod node_global;
mod npm_install;
mod server;

use node_global::NodeEnv;

/// Named the way the Language Server Protocol names it, since the id is also the
/// `languageId` a server is told a document has.
pub const SVELTE: &str = "svelte";

pub struct SvelteExtension;

impl Extension for SvelteExtension {
    fn manifest(&self) -> ExtensionManifest {
        ExtensionManifest {
            id: "svelte".to_string(),
            name: "Svelte".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            schema_version: CURRENT_SCHEMA_VERSION,
        }
    }

    /// The language server is a program this extension starts.
    fn capabilities(&self) -> Vec<Capability> {
        vec![Capability::ProcessExec, Capability::DownloadFile]
    }

    fn check_server_prerequisites(&self, _server_id: &str) -> Result<(), String> {
        server::check_prerequisites()
    }

    fn server_install_commands(&self, _server_id: &str, folder: &Path) -> Result<Vec<CommandSpec>, String> {
        Ok(vec![npm_install::command(folder, &NodeEnv::current())])
    }

    fn resolve_server_start(&self, server_id: &str, context: &ServerStartContext) -> Option<Result<ResolvedServerStart, String>> {
        server::resolve(server_id, context).map(Ok)
    }

    /// Scripts are the web extension's; SvelteKit's modules are named here, for
    /// a component's as for any other.
    fn module_path_targets(&self, language_id: &str, file: &Path, typed: &str) -> ModulePathTargets {
        if ["javascript", "typescript", "typescriptreact"].contains(&language_id) {
            kit::targets(file, typed)
        } else {
            ModulePathTargets::default()
        }
    }

    fn new_file_template(&self, _language_id: &str, project_root: &Path, file: &Path) -> Option<String> {
        components::template(project_root, file)
    }

    fn completion_site(&self, language_id: &str, tree: &tree_sitter::Tree, source: &str, byte: usize) -> Option<CompletionSite> {
        (language_id == SVELTE).then(|| markup::completion_site(tree, source, byte)).flatten()
    }

    fn markup_names(&self, language_id: &str, tree: &tree_sitter::Tree, source: &str, byte: usize) -> Option<MarkupNames> {
        (language_id == SVELTE).then(|| markup::markup_names(tree, source, byte)).flatten()
    }

    fn abbreviation(&self, language_id: &str, tree: &tree_sitter::Tree, source: &str, byte: usize) -> Option<Abbreviation> {
        (language_id == SVELTE).then(|| markup::abbreviation(tree, source, byte)).flatten()
    }

    fn attribute_quotes(&self, language_id: &str, tree: &tree_sitter::Tree, source: &str, byte: usize) -> Option<AttributeQuotes> {
        (language_id == SVELTE).then(|| markup::attribute_quotes(tree, source, byte)).flatten()
    }

    fn closing_tag(&self, language_id: &str, tree: &tree_sitter::Tree, source: &str, byte: usize) -> Option<TagClose> {
        (language_id == SVELTE).then(|| markup::closing_tag(tree, source, byte)).flatten()
    }

    fn contributions(&self) -> Contributions {
        Contributions {
            languages: vec![LanguageContribution {
                id: LanguageId::from(SVELTE),
                display_name: "Svelte".to_string(),
                file_extensions: vec!["svelte".to_string()],
                filename_patterns: Vec::new(),
                // The template is HTML; `<script>` and `<style>` lines get
                // HTML's comment too, which Svelte accepts anywhere.
                comments: CommentTokens::block("<!--", "-->"),
            }],
            grammars: vec![GrammarContribution {
                language_id: SVELTE.to_string(),
                source: GrammarSource::Builtin(tree_sitter_svelte_ng::LANGUAGE),
                highlight_query: Some(highlight_query()),
                node_kinds: node_kinds(),
            }],
            injections: vec![InjectionContribution { language_id: LanguageId::from(SVELTE), query: INJECTIONS.to_string() }],
            language_servers: vec![server::contribution()],
            // The Nerd Fonts seti Svelte glyph.
            file_icons: vec![FileIcon { language_id: SVELTE.to_string(), glyph: '\u{e697}' }],
            ..Contributions::default()
        }
    }
}

/// A `<script>` is JavaScript, or TypeScript with `lang="ts"`; a `<style>` is
/// CSS (PostCSS too), or SCSS or Less with a `lang` that says so; the expression in `{...}` is JavaScript. The general pattern comes
/// first because the last one to capture a range wins.
const INJECTIONS: &str = r#"
((script_element (raw_text) @injection.content)
 (#set! injection.language "javascript"))

((script_element
   (start_tag (attribute (attribute_name) @_name (quoted_attribute_value (attribute_value) @_value)))
   (raw_text) @injection.content)
 (#eq? @_name "lang")
 (#any-of? @_value "ts" "typescript")
 (#set! injection.language "typescript"))

((style_element (raw_text) @injection.content)
 (#set! injection.language "css"))

((style_element
   (start_tag (attribute (attribute_name) @_name (quoted_attribute_value (attribute_value) @_value)))
   (raw_text) @injection.content)
 (#eq? @_name "lang")
 (#eq? @_value "scss")
 (#set! injection.language "scss"))

((style_element
   (start_tag (attribute (attribute_name) @_name (quoted_attribute_value (attribute_value) @_value)))
   (raw_text) @injection.content)
 (#eq? @_name "lang")
 (#eq? @_value "less")
 (#set! injection.language "less"))

((expression (svelte_raw_text) @injection.content)
 (#set! injection.language "javascript"))
"#;

/// Svelte's grammar extends HTML's and its own query only covers what Svelte
/// adds (blocks and their keywords), so HTML's comes first.
fn highlight_query() -> String {
    [tree_sitter_html::HIGHLIGHTS_QUERY, tree_sitter_svelte_ng::HIGHLIGHTS_QUERY].join("\n")
}

/// An element, a script or style block, and each `{#...}` block fold from its
/// opening to its closing tag; nothing is pinned, as in HTML.
fn node_kinds() -> NodeKinds {
    NodeKinds {
        scopes: Vec::new(),
        foldable: [
            "element",
            "script_element",
            "style_element",
            "if_statement",
            "each_statement",
            "await_statement",
            "key_statement",
            "snippet_statement",
            "comment",
        ]
        .map(str::to_string)
        .to_vec(),
        import: None,
    }
}

#[cfg(test)]
#[path = "lib_test.rs"]
mod lib_test;
