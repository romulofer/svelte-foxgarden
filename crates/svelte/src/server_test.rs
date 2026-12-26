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
fn the_server_serves_svelte_over_stdio() {
    let server = contribution();
    assert_eq!(server.language_ids, ["svelte"]);
    assert_eq!(server.binary_name, "svelteserver");
    assert_eq!(server.args, ["--stdio"]);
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
    let bin: PathBuf = home.path().join(".nvm/versions/node/v22.14.0/bin").components().collect();
    std::fs::create_dir_all(&bin).unwrap();
    std::fs::write(bin.join("node"), "").unwrap();
    std::fs::write(bin.join("svelteserver"), "").unwrap();
    let env = NodeEnv { home: Some(home.path().to_path_buf()), ..NodeEnv::default() };

    let started = resolve_in(SVELTE_SERVER, &context(dir.path(), ""), &env).unwrap();

    assert_eq!(started.binary, bin.join("node"));
    assert_eq!(started.args, [bin.join("svelteserver").display().to_string(), "--stdio".to_string()]);
}

/// The copy installed in Settings goes after the project's own; it is a script,
/// so it is started through Node.
#[test]
fn an_installed_copy_goes_before_the_path_and_after_the_projects() {
    let dir = tempfile::tempdir().unwrap();
    let context = ServerStartContext { installed_launcher: Some(PathBuf::from("/cache/server.js")), ..context(dir.path(), "") };
    let started = resolve(SVELTE_SERVER, &context).unwrap();
    assert_eq!(started.binary, PathBuf::from("node"));
    assert_eq!(started.args, ["/cache/server.js", "--stdio"]);

    let own = dir.path().join("node_modules/.bin/svelteserver");
    std::fs::create_dir_all(own.parent().unwrap()).unwrap();
    std::fs::write(&own, "").unwrap();
    assert_eq!(resolve(SVELTE_SERVER, &context).unwrap().binary, own);
}

#[test]
fn a_module_with_packages_of_its_own_is_served_from_them() {
    let dir = tempfile::tempdir().unwrap();
    let web = dir.path().join("web");
    let program = |root: &Path| {
        let file = root.join("node_modules").join(".bin").join(if cfg!(windows) { "svelteserver.cmd" } else { "svelteserver" });
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, "").unwrap();
        file
    };
    let of_project = program(dir.path());
    let started = |web: &Path| {
        let context = ServerStartContext { server_root: Some(web.to_path_buf()), ..context(dir.path(), "") };
        resolve(SVELTE_SERVER, &context).unwrap().binary
    };
    std::fs::create_dir_all(&web).unwrap();
    assert_eq!(started(&web), of_project);
    let own = program(&web);
    assert_eq!(started(&web), own);
}
