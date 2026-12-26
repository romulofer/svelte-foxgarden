use super::*;

fn project(files: &[(&str, &str)]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    for (name, text) in files {
        std::fs::write(dir.path().join(name), text).unwrap();
    }
    dir
}

#[test]
fn a_file_starts_as_what_its_name_stands_for() {
    let dir = project(&[("package.json", r#"{ "devDependencies": { "svelte": "^5.62.0" } }"#), ("tsconfig.json", "{}")]);
    let of = |name: &str| template(dir.path(), &dir.path().join("src/routes").join(name));
    assert_eq!(of("Counter.svelte").unwrap(), "<script lang=\"ts\">\n  let {} = $props()\n</script>\n");
    assert!(of("+layout.svelte").unwrap().ends_with("{@render children()}\n"));
    assert!(of("+error.svelte").unwrap().contains("page.status"));
    assert_eq!(of("notes.ts"), None);
}

#[test]
fn a_project_of_an_older_version_gets_no_runes() {
    let dir = project(&[("package.json", r#"{ "devDependencies": { "svelte": "~4.2.0" } }"#)]);
    assert_eq!(template(dir.path(), &dir.path().join("A.svelte")).unwrap(), "<script>\n</script>\n");
    assert_eq!(template(dir.path(), &dir.path().join("+layout.svelte")).unwrap(), "<slot />\n");
}

#[test]
fn a_version_is_read_with_its_range() {
    assert_eq!(svelte_major(r#"{ "svelte": ">=5" }"#), Some(5));
    assert_eq!(svelte_major(r#"{ "svelte": "latest" }"#), None);
    assert_eq!(svelte_major(r#"{ "svelte-check": "^4.0.0" }"#), None);
}
