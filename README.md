# svelte-foxgarden

Svelte support for [FoxGarden](../foxgarden), as an extension rather than as
part of the editor.

It reaches the editor only through `fg-extension`, like
[`spring-foxgarden`](../spring-foxgarden), [`kmp-foxgarden`](../kmp-foxgarden),
[`python-foxgarden`](../python-foxgarden) and [`ts-foxgarden`](../ts-foxgarden).
This checkout must sit beside `foxgarden`.

## What it contributes

| | |
|---|---|
| Language | `svelte` (`.svelte`) |
| Grammar | [`tree-sitter-svelte-ng`](https://crates.io/crates/tree-sitter-svelte-ng); highlights are HTML's query followed by Svelte's (blocks and their keywords) |
| Folding | Elements, `<script>` / `<style>`, and `{#if}` / `{#each}` / `{#await}` / `{#key}` / `{#snippet}` blocks |
| Language server | `svelte-language-server` (`svelteserver --stdio`), not bundled: found in the project's `node_modules/.bin`, else installed in Settings ▸ Language Servers… (npm, every package pinned by hash), else on `PATH`; a path set there wins |
| Formatting | The language server's, or the project's Prettier with `prettier-plugin-svelte` (`ts-foxgarden`) |

```bash
npm install --save-dev svelte-language-server typescript
```

| Injections | `<script>` is JavaScript (TypeScript with `lang="ts"`), `<style>` is CSS (SCSS or Less with `lang`) and the expression in `{...}` is JavaScript, each highlighted as that language |

## Typing a component

Tags, attributes, their values and the names of blocks (`{#`, `{:`, `{@`) are
listed from the first character by the language server; in a `class` it is the
file's own names, dashes included. Typing `<Card>` writes `</Card>` after the
caret, `</` completes the innermost open tag, and `{/` the innermost open block
(`{/if}`). Those three need no server, nor do the quotes an attribute's `=` writes and
Emmet abbreviations (`ul>li.item*3` and `Tab`).

## SvelteKit

An import's path is completed with the modules the installed SvelteKit declares
(`$app/state`, `$env/static/private`), in any script of the project, with a
route's `./$types`, and with `$lib` before `svelte-kit sync` has written the
configuration that names it.

## New files

A new `.svelte` starts as a component, and as a page or a layout where SvelteKit's routes
expect one. The template of a new Svelte project is `ts-foxgarden`'s.

## Development

```sh
cargo test --workspace
```

The real-server test lives in `foxgarden`
(`svelte_completion_against_a_real_server_offers_html_tags`, ignored by
default; point `FOXGARDEN_NODE_MODULES` at an npm install of
`svelte-language-server` and `typescript`).
