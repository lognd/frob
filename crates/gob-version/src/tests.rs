use super::*;

fn v(s: &str) -> Version {
    parse(s).unwrap_or_else(|e| panic!("{s}: {e}"))
}

#[test]
fn a_plain_version_has_its_core_raw_text_and_span() {
    let x = v("0.533.7");
    assert_eq!((x.major, x.minor, x.patch), (0, 533, Some(7)));
    assert_eq!(x.raw, "0.533.7");
    assert_eq!(x.span, 0..7);
}

#[test]
fn a_v_prefix_prerelease_and_build_are_read() {
    let x = v("v1.2.3-rc.1+abc");
    assert_eq!(x.pre, vec![PreId::Alpha("rc".into()), PreId::Num(1)]);
    assert_eq!(x.build.as_deref(), Some("abc"));
    assert_eq!(v("0.533.7+lognd").build.as_deref(), Some("lognd"));
    assert_eq!(v("1.0.0-alpha-1").pre, vec![PreId::Alpha("alpha-1".into())]);
}

#[test]
fn tag_partial_and_pep440() {
    for t in ["frob", "grimble", "crunk"] {
        let x = v(&format!("{t}-v0.533.7"));
        assert_eq!(x.product.as_deref(), Some(t));
        assert_eq!(x.core(), [0, 533, 7]);
    }
    let p = v("0.533");
    assert_eq!(p.patch, None);
    assert_eq!(p.core(), [0, 533, 0]);
    assert_eq!(
        v("0.533.7.dev1").pre,
        vec![PreId::Alpha("dev".into()), PreId::Num(1)]
    );
    assert_eq!(
        v("0.533.7rc1").cmp_precedence(&v("0.533.7-rc.1")),
        Ordering::Equal
    );
}

#[test]
fn rejects() {
    for t in [
        "10.0.0.1",
        "2026-12-15",
        "1",
        "01.2.3",
        "1.2.3 x",
        "",
        "1.2.",
        "a.b.c",
    ] {
        assert!(parse(t).is_err(), "{t}");
    }
}

#[test]
fn precedence() {
    assert_eq!(v("1.0.0-alpha").cmp_precedence(&v("1.0.0")), Ordering::Less);
    assert_eq!(
        v("1.0.0-alpha.1").cmp_precedence(&v("1.0.0-alpha.beta")),
        Ordering::Less
    );
    assert_eq!(
        v("1.0.0-rc.2").cmp_precedence(&v("1.0.0-rc.10")),
        Ordering::Less
    );
    assert_eq!(v("1.0.0+a").cmp_precedence(&v("1.0.0+b")), Ordering::Equal);
    assert_eq!(v("0.9.0").cmp_precedence(&v("0.10.0")), Ordering::Less);
}

#[test]
fn scan_finds_with_span_and_word() {
    let t = "frob 0.533.7+lognd and grimble-v0.1.2, also v1.2.3-rc.1.";
    let f = scan(t);
    assert_eq!(f.len(), 3, "{f:?}");
    assert_eq!(f[0].preceding_word.as_deref(), Some("frob"));
    assert_eq!(&t[f[0].version.span.clone()], "0.533.7+lognd");
    assert_eq!(f[1].version.product.as_deref(), Some("grimble"));
    assert_eq!(&t[f[1].version.span.clone()], "grimble-v0.1.2");
    assert_eq!(f[2].preceding_word.as_deref(), Some("also"));
    assert_eq!(&t[f[2].version.span.clone()], "v1.2.3-rc.1");
}

#[test]
fn scan_skips_non_versions() {
    for t in [
        "host 10.0.0.1 up",
        "on 2026-12-15 we",
        "abc1.2.3 and 1.2.3abc",
        "1.2.3.4 here",
        "costs 3.5 dollars",
        "id_1.2.3",
    ] {
        assert!(scan(t).is_empty(), "{t}: {:?}", scan(t));
    }
}

#[test]
fn parse_semver_reads_strict_semver_and_names_the_broken_rule() {
    let x = parse_semver("1.2.3-rc.1+b.5").unwrap();
    assert_eq!((x.major, x.minor, x.patch), (1, 2, Some(3)));
    assert_eq!(x.pre, vec![PreId::Alpha("rc".into()), PreId::Num(1)]);
    assert_eq!(x.build.as_deref(), Some("b.5"));
    assert_eq!(x.span, 0..14);
    for (t, why) in [
        ("1.2", "expected MAJOR.MINOR.PATCH"),
        ("v1.2.3", "MAJOR, MINOR and PATCH must be plain numbers"),
        ("1.2.3.4", "expected MAJOR.MINOR.PATCH"),
        ("01.2.3", "numbers must not have leading zeros"),
        (
            "1.2.3-01",
            "numeric pre-release identifiers must not have leading zeros",
        ),
        (
            "1.2.3-",
            "pre-release identifiers must be non-empty ASCII letters, digits or `-`",
        ),
        (
            "1.2.3+",
            "build identifiers must be non-empty ASCII letters, digits or `-`",
        ),
        ("99999999999999999999.0.0", "number too large"),
        ("0.533.7rc1", "MAJOR, MINOR and PATCH must be plain numbers"),
    ] {
        assert_eq!(parse_semver(t), Err(VersionError(why)), "{t}");
    }
}

#[test]
fn req_matches_like_semver() {
    let r = Req::parse(">=1.2.3, <2.0.0").unwrap();
    assert_eq!(r.matches_text("1.2.3"), Ok(true));
    assert_eq!(r.matches_text("1.2.2"), Ok(false));
    assert_eq!(r.matches_text("2.0.0"), Ok(false));
    assert_eq!(Req::parse("^1.2").unwrap().matches_text("1.9.0"), Ok(true));
    assert_eq!(
        Req::parse("<0.5.0").unwrap().matches_text("0.4.9"),
        Ok(true)
    );
    assert_eq!(r.to_string(), ">=1.2.3, <2.0.0");
}

#[test]
fn a_req_without_a_prerelease_refuses_a_prerelease() {
    let r = Req::parse(">=1.2.3").unwrap();
    assert_eq!(r.matches_text("1.3.0-rc.1"), Ok(false));
}

#[test]
fn a_req_with_a_prerelease_admits_a_later_prerelease() {
    let p = Req::parse(">=1.3.0-rc.1").unwrap();
    assert_eq!(p.matches_text("1.3.0-rc.2"), Ok(true));
}

#[test]
fn unparseable_req_or_version_is_an_error_not_a_miss() {
    assert!(Req::parse("not a req").is_err());
    assert!(Req::parse(">=").is_err());
    let r = Req::parse(">=1.0.0").unwrap();
    assert!(r.matches_text("garbage").is_err());
    assert!(r.matches_text("1.0").is_err());
}
