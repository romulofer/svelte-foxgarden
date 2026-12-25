//! The modules SvelteKit has for a project's scripts that no file of the
//! project has: `$app/state`, `$env/static/private`, and the `./$types` of a
//! route. Asked on a keystroke, so only the few files that tell are read.

use std::path::Path;

use fg_extension::{ModulePathFolder, ModulePathName, ModulePathTargets};

const PACKAGE: &str = "@sveltejs/kit";
/// Declared only in files SvelteKit generates, up to version 2.
const ENV_MODULES: &[&str] = &["$env/dynamic/private", "$env/dynamic/public", "$env/static/private", "$env/static/public"];

/// What an import in `file` may go on with after `typed`, all of it up to its
/// last `/`.
pub(crate) fn targets(file: &Path, typed: &str) -> ModulePathTargets {
    let mut targets = ModulePathTargets::default();
    let is_relative = typed.starts_with('.');
    if is_relative && (typed != "./" || !is_route_file(file)) {
        return targets;
    }
    // A package's path is not SvelteKit's.
    if !is_relative && !typed.is_empty() && !typed.starts_with('$') {
        return targets;
    }
    let Some(project) = project_of(file) else { return targets };
    let mut add = |module: &str, detail: Option<&str>| {
        if let Some(rest) = module.strip_prefix(typed).filter(|rest| !rest.is_empty()) {
            targets.names.push(ModulePathName { text: rest.to_string(), detail: detail.map(str::to_string) });
        }
    };
    if is_relative {
        add("./$types", Some("SvelteKit"));
        return targets;
    }
    let types = file.ancestors().skip(1).map(|folder| folder.join("node_modules").join(PACKAGE).join("types/index.d.ts"));
    let declarations = types.into_iter().find_map(|path| std::fs::read_to_string(path).ok()).unwrap_or_default();
    let modules = declared_modules(&declarations);
    for module in &modules {
        add(module, Some("SvelteKit"));
    }
    let is_version_2 = modules.contains(&"$app/environment");
    if is_version_2 {
        for module in ENV_MODULES {
            add(module, Some("SvelteKit"));
        }
    }
    // The configuration that names `$lib` is written by the first
    // `svelte-kit sync`, and version 3 has none of that name.
    if is_version_2 || modules.is_empty() {
        let library = project.join("src/lib");
        if library.is_dir() && !project.join(".svelte-kit/tsconfig.json").is_file() {
            add("$lib/", Some("src/lib"));
            if let Some(inside) = typed.strip_prefix("$lib/") {
                targets.folders.push(ModulePathFolder { path: library.join(inside), ending: None });
            }
        }
    }
    targets
}

/// A route's own files, which have a `./$types` beside them: `+page.svelte`,
/// `+layout.server.ts`.
fn is_route_file(file: &Path) -> bool {
    file.file_name().and_then(|name| name.to_str()).is_some_and(|name| name.starts_with('+'))
}

/// The folder of the SvelteKit project `file` is in: that of its nearest
/// `package.json`, which names SvelteKit, or has routes and leaves the packages
/// to one further up in the repository.
fn project_of(file: &Path) -> Option<&Path> {
    let mut folders = file.ancestors().skip(1).skip_while(|folder| !folder.join("package.json").is_file());
    let project = folders.next()?;
    let names_it = |folder: &Path| {
        std::fs::read_to_string(folder.join("package.json")).is_ok_and(|manifest| manifest.contains(&format!("\"{PACKAGE}\"")))
    };
    if names_it(project) {
        return Some(project);
    }
    if !project.join("src/routes").is_dir() || project.join(".git").exists() {
        return None;
    }
    for folder in folders {
        if names_it(folder) {
            return Some(project);
        }
        if folder.join(".git").exists() {
            break;
        }
    }
    None
}

/// The modules named `$...` that `declarations` declare, each once.
fn declared_modules(declarations: &str) -> Vec<&str> {
    let mut modules: Vec<&str> = declarations
        .lines()
        .filter_map(|line| line.trim_start().strip_prefix("declare module ")?.strip_prefix(['\'', '"'])?.split(['\'', '"']).next())
        .filter(|module| module.starts_with('$'))
        .collect();
    modules.sort_unstable();
    modules.dedup();
    modules
}

#[cfg(test)]
#[path = "kit_test.rs"]
mod kit_test;
