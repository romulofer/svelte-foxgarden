//! The Svelte language server (`svelte-language-server`, whose program is
//! `svelteserver`).
//!
//! Not bundled: it is an npm package the user installs, in the project
//! (`npm install --save-dev svelte-language-server typescript`), in Settings >
//! Language Servers… (`npm_install`) or globally. It is found in the project's
//! `node_modules/.bin` first, then where Settings installed it, then on `PATH`,
//! then in a Node version manager's or npm's global folder (`node_global`), and a
//! path configured in Settings wins over all of them.

use std::path::{Path, PathBuf};

use fg_extension::{
    InstallMethod, LanguageServerContribution, LatestVersionSource, ResolvedServerStart, ServerInstall, ServerStartContext,
};

use crate::SVELTE;
use crate::node_global::{self, NodeEnv};
use crate::npm_install;

pub const SVELTE_SERVER: &str = "svelte-language-server";
const PROGRAM: &str = "svelteserver";

/// The server, with a Svelte and a TypeScript for the projects that have none of
/// their own.
fn install() -> ServerInstall {
    ServerInstall {
        version: "0.19.3".to_string(),
        method: InstallMethod::Packages {
            name: SVELTE_SERVER.to_string(),
            files: npm_install::files(include_str!("servers/svelte/package.json"), include_str!("servers/svelte/package-lock.json")),
        },
        launcher: ["node_modules", SVELTE_SERVER, "bin", "server.js"].map(str::to_string).to_vec(),
        github_repo: "sveltejs/language-tools".to_string(),
        latest_version_source: LatestVersionSource::Npm(SVELTE_SERVER.to_string()),
        note: "Installs the server with npm (58 MB on disk), each package checked against a pinned checksum. \
               Needs Node.js 18 or newer. A project's own server goes before it."
            .to_string(),
    }
}

/// Whether the Node here runs the server.
pub(crate) fn check_prerequisites() -> Result<(), String> {
    npm_install::check_node(SVELTE_SERVER, (18, 0, 0), &NodeEnv::current())
}

pub(crate) fn contribution() -> LanguageServerContribution {
    LanguageServerContribution {
        id: SVELTE_SERVER.to_string(),
        display_name: "Svelte Language Server".to_string(),
        language_ids: vec![SVELTE.to_string()],
        binary_name: PROGRAM.to_string(),
        args: vec!["--stdio".to_string()],
        initialization_options: None,
        install: Some(install()),
        virtual_documents: None,
        host_runtime: None,
    }
}

/// A program installed into the project (`node_modules/.bin/<name>`, with the
/// `.cmd` shim npm writes on Windows).
fn project_program(project_root: &Path, name: &str) -> Option<PathBuf> {
    let bin = project_root.join("node_modules").join(".bin");
    [name.to_string(), format!("{name}.cmd")].into_iter().map(|file| bin.join(file)).find(|candidate| candidate.is_file())
}

/// How to start `server_id` for the project in `context`, or `None` for a server
/// this extension does not own.
pub(crate) fn resolve(server_id: &str, context: &ServerStartContext) -> Option<ResolvedServerStart> {
    resolve_in(server_id, context, &NodeEnv::current())
}

/// `resolve`, with the environment the global folders are searched in.
/// Where the project's packages are: in the folder the server is started on, if
/// it has any, else in the project's.
fn modules_root(context: &ServerStartContext) -> Option<&Path> {
    let own = context.server_root.as_deref().filter(|root| root.join("node_modules").is_dir());
    own.or(context.project_root.as_deref())
}

fn resolve_in(server_id: &str, context: &ServerStartContext, env: &NodeEnv) -> Option<ResolvedServerStart> {
    if server_id != SVELTE_SERVER {
        return None;
    }
    let configured = context.configured_binary.trim();
    let mut args = contribution().args;
    let binary = if !configured.is_empty() {
        PathBuf::from(configured)
    } else if let Some(installed) = modules_root(context).and_then(|root| project_program(root, PROGRAM)) {
        installed
    } else if let Some(installed) = &context.installed_launcher {
        args.insert(0, installed.display().to_string());
        npm_install::node(env)
    } else if let Some(global) = node_global::find(PROGRAM, env) {
        args.splice(0..0, global.leading_args);
        global.binary
    } else {
        PathBuf::from(PROGRAM)
    };
    Some(ResolvedServerStart { binary, args, env: Vec::new(), initialization_options: None, restart_key: String::new() })
}

#[cfg(test)]
#[path = "server_test.rs"]
mod server_test;
