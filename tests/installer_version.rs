//! The installer downloads the prebuilt binary of its own VERSION, so it must
//! match Cargo.toml or hosts keep getting the previous release.
#[test]
fn installer_version_matches_cargo() {
    let sh = include_str!("../install.sh");
    let v = sh
        .lines()
        .find_map(|l| l.strip_prefix("VERSION=\""))
        .and_then(|l| l.strip_suffix('"'))
        .expect("install.sh has a VERSION=\"...\" line");
    assert_eq!(v, env!("CARGO_PKG_VERSION"), "install.sh VERSION");
}
