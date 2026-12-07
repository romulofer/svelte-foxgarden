use super::*;

/// The server's resolution with no global Node folders, so a server installed
/// on this machine does not change what the tests see.
fn resolve(server_id: &str, context: &ServerStartContext) -> Option<ResolvedServerStart> {
    resolve_in(server_id, context, &NodeEnv::default())
}

fn context(root: &Path, configured: &str) -> ServerStartContext {
    ServerStartContext {
        configured_binary: configured.to_string(),
        project_root: Some(root.to_path_buf()),
        ..ServerStartContext::default()
    }
}

#[test]
fn the_server_serves_svelte_over_stdio_and_is_not_installed_for_the_user() {
    let server = contribution();
    assert_eq!(server.language_ids, ["svelte"]);
    assert_eq!(server.binary_name, "svelteserver");
    assert_eq!(server.args, ["--stdio"]);
    assert!(server.install.is_none());
}

#[test]
fn without_an_install_in_the_project_the_server_is_looked_up_on_the_path() {
    let dir = tempfile::tempdir().unwrap();
    let started = resolve(SVELTE_SERVER, &context(dir.path(), "")).unwrap();
    assert_eq!(started.binary, PathBuf::from("svelteserver"));
    assert_eq!(started.args, ["--stdio"]);
}

#[test]
fn a_server_installed_in_the_project_is_preferred_to_the_path() {
    let dir = tempfile::tempdir().unwrap();
    let program = dir.path().join("node_modules/.bin/svelteserver");
    std::fs::create_dir_all(program.parent().unwrap()).unwrap();
    std::fs::write(&program, "").unwrap();
    assert_eq!(resolve(SVELTE_SERVER, &context(dir.path(), "")).unwrap().binary, program);
}

#[test]
fn a_path_configured_in_settings_wins() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(resolve(SVELTE_SERVER, &context(dir.path(), "/opt/svelteserver")).unwrap().binary, PathBuf::from("/opt/svelteserver"));
}

#[test]
fn another_extensions_server_is_not_answered() {
    let dir = tempfile::tempdir().unwrap();
    assert!(resolve("typescript-language-server", &context(dir.path(), "")).is_none());
}

#[test]
fn a_server_installed_globally_under_nvm_runs_through_that_versions_node() {
    let dir = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    let bin = home.path().join(".nvm/versions/node/v22.14.0/bin");
    std::fs::create_dir_all(&bin).unwrap();
    std::fs::write(bin.join("node"), "").unwrap();
    std::fs::write(bin.join("svelteserver"), "").unwrap();
    let env = NodeEnv { home: Some(home.path().to_path_buf()), ..NodeEnv::default() };

    let started = resolve_in(SVELTE_SERVER, &context(dir.path(), ""), &env).unwrap();

    assert_eq!(started.binary, bin.join("node"));
    assert_eq!(started.args, [bin.join("svelteserver").display().to_string(), "--stdio".to_string()]);
}
