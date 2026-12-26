//! What a new `.svelte` file starts with: a component, or the page or layout
//! SvelteKit takes a file of that name for.

use std::path::Path;

const COMPONENT: &str = "<script{lang}>\n  let {} = $props()\n</script>\n";
/// Its content is what it is given.
const LAYOUT: &str = "<script{lang}>\n  let { children } = $props()\n</script>\n\n{@render children()}\n";
const ERROR: &str = "<script{lang}>\n  import { page } from '$app/state'\n</script>\n\n<h1>{page.status}: {page.error?.message}</h1>\n";
/// Before version 5 there were no runes.
const OLD_COMPONENT: &str = "<script{lang}>\n</script>\n";
const OLD_LAYOUT: &str = "<slot />\n";

pub(crate) fn template(project_root: &Path, file: &Path) -> Option<String> {
    if file.extension()?.to_str()? != "svelte" {
        return None;
    }
    let folders = || file.ancestors().skip(1).take_while(|folder| folder.starts_with(project_root));
    let has_runes = folders().find_map(|folder| svelte_major(&std::fs::read_to_string(folder.join("package.json")).ok()?)).is_none_or(|major| major >= 5);
    let name = file.file_stem()?.to_str()?;
    let text = match (name, has_runes) {
        (_, true) if name.starts_with("+layout") => LAYOUT,
        (_, false) if name.starts_with("+layout") => OLD_LAYOUT,
        ("+error", true) => ERROR,
        (_, true) => COMPONENT,
        (_, false) => OLD_COMPONENT,
    };
    let is_typed = folders().any(|folder| folder.join("tsconfig.json").is_file());
    Some(text.replace("{lang}", if is_typed { " lang=\"ts\"" } else { "" }))
}

/// Of the version a `package.json` asks for: 5 for `"svelte": "^5.62.0"`.
fn svelte_major(manifest: &str) -> Option<u32> {
    let (_, after) = manifest.split_once("\"svelte\"")?;
    let version = after.split('"').nth(1)?;
    let digits = version.trim_start_matches(|c: char| !c.is_ascii_digit());
    digits.split(|c: char| !c.is_ascii_digit()).next()?.parse().ok()
}

#[cfg(test)]
#[path = "components_test.rs"]
mod components_test;
