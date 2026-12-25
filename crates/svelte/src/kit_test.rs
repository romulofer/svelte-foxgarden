use super::*;

const MANIFEST: &str = r#"{"devDependencies": {"@sveltejs/kit": "^2.0.0"}}"#;
const KIT_2: &str = "declare module '@sveltejs/kit' {\n}\ndeclare module '$app/environment' {\n}\n\tdeclare module \"$app/types\" {\ndeclare module '$app/types' {\ndeclare module '$service-worker' {\n// declare module '$no'\n";

fn project(files: &[(&str, &str)]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    for (name, text) in files {
        let path = dir.path().join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    dir
}

fn names(root: &Path, file: &str, typed: &str) -> Vec<String> {
    targets(&root.join(file), typed).names.into_iter().map(|name| name.text).collect()
}

#[test]
fn the_modules_the_installed_version_declares_are_offered() {
    let dir = project(&[
        ("package.json", MANIFEST),
        ("node_modules/@sveltejs/kit/types/index.d.ts", "declare module '$app/env' {\ndeclare module '$app/state' {\n"),
    ]);
    assert_eq!(names(dir.path(), "src/routes/+page.svelte", ""), ["$app/env", "$app/state"]);
    assert_eq!(names(dir.path(), "src/routes/+page.svelte", "$app/"), ["env", "state"]);
    assert!(names(dir.path(), "src/routes/+page.svelte", "react/").is_empty());
}

#[test]
fn version_2_has_the_environment_and_its_library_before_they_are_generated() {
    let dir = project(&[
        ("package.json", MANIFEST),
        ("node_modules/@sveltejs/kit/types/index.d.ts", KIT_2),
        ("src/lib/ui/Card.svelte", ""),
    ]);
    let all = ["$app/environment", "$app/types", "$service-worker"].into_iter().chain(ENV_MODULES.iter().copied());
    assert_eq!(names(dir.path(), "src/a.ts", ""), all.chain(["$lib/"]).collect::<Vec<_>>());
    assert_eq!(names(dir.path(), "src/a.ts", "$env/static/"), ["private", "public"]);
    let library = ModulePathFolder { path: dir.path().join("src/lib/ui/"), ending: None };
    assert_eq!(targets(&dir.path().join("src/a.ts"), "$lib/ui/").folders, [library]);

    // From then on the `tsconfig.json` it generates tells.
    std::fs::create_dir(dir.path().join(".svelte-kit")).unwrap();
    std::fs::write(dir.path().join(".svelte-kit/tsconfig.json"), "{}").unwrap();
    assert_eq!(targets(&dir.path().join("src/a.ts"), "$lib/"), ModulePathTargets::default());
}

#[test]
fn a_project_with_nothing_installed_has_its_library() {
    let dir = project(&[("package.json", MANIFEST), ("src/lib/a.ts", "")]);
    assert_eq!(names(dir.path(), "src/a.ts", ""), ["$lib/"]);
}

#[test]
fn a_project_with_routes_may_leave_its_packages_to_the_repository() {
    let dir = project(&[
        (".git/HEAD", ""),
        ("package.json", MANIFEST),
        ("dashboard/package.json", "{}"),
        ("dashboard/src/routes/+page.svelte", ""),
    ]);
    assert_eq!(names(dir.path(), "dashboard/src/routes/+page.svelte", "./"), ["$types"]);
}

#[test]
fn a_routes_own_files_have_types_beside_them() {
    let dir = project(&[("package.json", MANIFEST)]);
    assert_eq!(names(dir.path(), "src/routes/+page.server.ts", "./"), ["$types"]);
    assert!(names(dir.path(), "src/routes/+page.server.ts", "../").is_empty());
    assert!(names(dir.path(), "src/lib/a.ts", "./").is_empty());
}

#[test]
fn another_project_has_none_of_it() {
    let dir = project(&[
        ("package.json", MANIFEST),
        ("node_modules/@sveltejs/kit/types/index.d.ts", KIT_2),
        ("server/package.json", "{}"),
    ]);
    assert_eq!(targets(&dir.path().join("server/a.ts"), ""), ModulePathTargets::default());
    assert_eq!(targets(&dir.path().join("server/+page.ts"), "./"), ModulePathTargets::default());
}
