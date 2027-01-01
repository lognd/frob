// frob:ticket 01M3ZX7VYSYT45N8ZKZJQ2DY5D
//! Effect class and grant tests (security.md 2.6).
use gob_trust::effects::{
    EffectClass, EffectError, Grant, classify, is_control_path, is_secret_path, permitted,
};

#[test]
fn glob_read_does_not_cover_dotenv() {
    let g = Grant::parse("fs.read", "**", None).unwrap();
    assert!(permitted(
        std::slice::from_ref(&g),
        "fs.read",
        "src/a.rs",
        0
    ));
    assert!(!permitted(&[g], "fs.read", ".env", 0));
    let s = Grant::parse("fs.read.secret-shaped", ".env*", None).unwrap();
    assert!(permitted(&[s], "fs.read", ".env", 0));
}

#[test]
fn git_control_grant_is_refused() {
    assert_eq!(
        Grant::parse("fs.write.control", ".git/**", None),
        Err(EffectError::NotGrantable(".git/**".into()))
    );
}

#[test]
fn control_write_needs_control_effect_and_expiry_holds() {
    let w = Grant::parse("fs.write", "**", None).unwrap();
    assert!(!permitted(&[w], "fs.write", "frob.toml", 0));
    let c = Grant::parse("fs.write.control", "frob.toml", Some(10)).unwrap();
    assert!(permitted(
        std::slice::from_ref(&c),
        "fs.write",
        "frob.toml",
        5
    ));
    assert!(!permitted(&[c], "fs.write", "frob.toml", 10));
}

// frob:tests crates/gob-trust/src/effects/mod.rs::is_secret_env
#[test]
fn secret_shaped_env_names_are_flagged() {
    for name in [
        "GITHUB_TOKEN",
        "DB_PASSWORD",
        "API_KEY",
        "AWS_REGION",
        "NPM_CONFIG",
        "CARGO_REGISTRY_TOKEN",
        "SSH_AUTH_SOCK",
    ] {
        assert!(gob_trust::effects::is_secret_env(name), "{name}");
    }
    for name in ["PATH", "HOME", "RUST_LOG"] {
        assert!(!gob_trust::effects::is_secret_env(name), "{name}");
    }
}

// frob:ticket 01MA2TQ46M03BZSRYP9HGEKVVD
// frob:tests crates/gob-trust/src/effects/mod.rs::Grant.effect
#[test]
fn a_grant_names_the_effect_it_covers() {
    let g = Grant::parse("fs.read", "src/**", None).unwrap();
    assert_eq!(g.effect(), "fs.read");
}

// frob:ticket 01MB8CHCV1F1KKWAR8G93VK3KC
// frob:tests crates/gob-trust/src/effects/mod.rs::classify
#[test]
fn an_ordinary_effect_name_is_classed_ordinary() {
    assert_eq!(classify("fs.read"), Some(EffectClass::Ordinary));
}

// frob:ticket 01MB8CHCV1F1KKWAR8G93VK3KC
// frob:tests crates/gob-trust/src/effects/mod.rs::classify
#[test]
fn the_control_write_effect_is_classed_control_plane() {
    assert_eq!(
        classify("fs.write.control"),
        Some(EffectClass::ControlPlane)
    );
}

// frob:ticket 01MB8CHCV1F1KKWAR8G93VK3KC
// frob:tests crates/gob-trust/src/effects/mod.rs::classify
#[test]
fn an_unknown_effect_name_has_no_class() {
    assert_eq!(classify("fs.teleport"), None);
}

// frob:ticket 01MB8CHCV1F1KKWAR8G93VK3KC
// frob:tests crates/gob-trust/src/effects/mod.rs::is_secret_path
#[test]
fn dotenv_and_key_files_are_secret_paths() {
    for path in [".env", "app/.env.local", "certs/site.PEM", "id_ed25519"] {
        assert!(is_secret_path(path), "{path}");
    }
}

// frob:ticket 01MB8CHCV1F1KKWAR8G93VK3KC
// frob:tests crates/gob-trust/src/effects/mod.rs::is_secret_path
#[test]
fn ordinary_source_files_are_not_secret_paths() {
    assert!(!is_secret_path("src/main.rs"));
}

// frob:ticket 01MB8CHCV1F1KKWAR8G93VK3KC
// frob:tests crates/gob-trust/src/effects/mod.rs::is_control_path
#[test]
fn git_workflow_and_manifest_paths_are_control_paths() {
    for path in [
        ".git/config",
        ".github/workflows/ci.yml",
        "a/frob.toml",
        "Cargo.lock",
    ] {
        assert!(is_control_path(path), "{path}");
    }
}

// frob:ticket 01MB8CHCV1F1KKWAR8G93VK3KC
// frob:tests crates/gob-trust/src/effects/mod.rs::is_control_path
#[test]
fn ordinary_source_files_are_not_control_paths() {
    assert!(!is_control_path("src/main.rs"));
}

// frob:ticket 01MB8CHCV1F1KKWAR8G93VK3KC
// frob:tests crates/gob-trust/src/effects/mod.rs::Grant.expired
#[test]
fn a_grant_is_expired_from_its_expiry_second_on() {
    let g = Grant::parse("fs.read", "**", Some(10)).unwrap();
    assert!(!g.expired(9));
    assert!(g.expired(10));
}

// frob:ticket 01MB8CHCV1F1KKWAR8G93VK3KC
// frob:tests crates/gob-trust/src/effects/mod.rs::Grant.expired
#[test]
fn a_grant_without_expiry_never_expires() {
    let g = Grant::parse("fs.read", "**", None).unwrap();
    assert!(!g.expired(u64::MAX));
}

// frob:ticket 01MB8CHCV1F1KKWAR8G93VK3KC
// frob:tests crates/gob-trust/src/effects/mod.rs::Grant.permits
#[test]
fn an_expired_grant_permits_nothing() {
    let g = Grant::parse("fs.read", "**", Some(5)).unwrap();
    assert!(!g.permits("fs.read", "src/a.rs", 5));
}

// frob:ticket 01MB8CHCV1F1KKWAR8G93VK3KC
// frob:tests crates/gob-trust/src/effects/mod.rs::Grant.permits
#[test]
fn a_live_grant_permits_a_path_inside_its_scope() {
    let g = Grant::parse("fs.read", "src/**", None).unwrap();
    assert!(g.permits("fs.read", "src/a.rs", 0));
}

// frob:ticket 01MB8CHCV1F1KKWAR8G93VK3KC
// frob:tests crates/gob-trust/src/effects/mod.rs::Grant.permits
#[test]
fn a_live_grant_refuses_a_path_outside_its_scope() {
    let g = Grant::parse("fs.read", "src/**", None).unwrap();
    assert!(!g.permits("fs.read", "docs/a.md", 0));
}
