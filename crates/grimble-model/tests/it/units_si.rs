//! QZ8: the opt-in `std.units.si` pack (SI rows, `Hz`, `baud`, `degC`, `K`) and UNIT015 for log units
//! (types-quartzite.md 7, slice QZ8).

// frob:ticket 01MBBCHND9ZSG5HWNHEYZXQ6KF

use grimble_model::ast::Quantity;
use grimble_model::units::{Rational, builtin, si};
use grimble_model::{ModelFiles, check_model};

const HEAD: &str = "grimble = \"2\";\nmodule m;\n";
const PACK: &str = "pack si { version \"1.0.0\"; ref \"std.units.si\"; }\n";

/// The (rule, message) pairs of every UNIT, DECL and MDL finding of `body` under the module header.
fn run(body: &str) -> Vec<(String, String)> {
    let text = format!("{HEAD}{body}");
    let model = ModelFiles::new().with_file("design/model.grmb", text.as_bytes());
    check_model(&model)
        .into_iter()
        .filter(|f| {
            let r = f.rule.to_string();
            r != "DECL002"
                && (r.starts_with("DECL") || r.starts_with("UNIT") || r.starts_with("MDL"))
        })
        .map(|f| (f.rule.to_string(), f.message))
        .collect()
}

fn node(attrs: &str) -> String {
    format!("node n : trusted {{\n  clearance Secret;\n{attrs}}}\n")
}

fn codes(body: &str) -> Vec<String> {
    run(body).into_iter().map(|r| r.0).collect()
}

fn q(number: &str, unit: &str) -> Quantity {
    Quantity {
        number: number.to_owned(),
        unit: unit.to_owned(),
        span: Default::default(),
    }
}

// frob:tests crates/grimble-model/src/units.rs::si
#[test]
fn qz8_without_the_pack_hz_is_unit001_and_with_it_it_resolves() {
    let body = node("  attr f = 5Hz;\n");
    assert_eq!(codes(&body), ["UNIT001"]);
    assert!(
        codes(&format!("{PACK}{body}")).is_empty(),
        "{:?}",
        run(&format!("{PACK}{body}"))
    );
    assert!(builtin().resolve("Hz").is_err());
    assert!(si().resolve("kHz").is_ok());
}

// frob:tests crates/grimble-model/src/units.rs::load_with
#[test]
fn qz8_the_si_rows_are_exact_and_the_core_rows_keep_their_dimensions() {
    let t = si();
    assert_eq!(
        t.resolve("kg").unwrap().scale,
        Rational::new(1000, 1).unwrap()
    );
    assert_eq!(
        t.resolve("N").unwrap().scale,
        Rational::new(1000, 1).unwrap()
    );
    assert_eq!(t.resolve("V").unwrap().dim, t.resolve("W/A").unwrap().dim);
    assert_eq!(
        t.resolve("km").unwrap().scale,
        Rational::new(1000, 1).unwrap()
    );
    // a core dimension is the same value in both tables
    assert_eq!(
        t.resolve("ms").unwrap().dim,
        builtin().resolve("s").unwrap().dim
    );
    // min is still the minute, never milli-inch, and T is tesla while Ti stays binary
    assert_eq!(
        t.resolve("min").unwrap().dim,
        builtin().resolve("s").unwrap().dim
    );
    assert_eq!(
        t.resolve("GiB").unwrap().scale,
        builtin().resolve("GiB").unwrap().scale
    );
}

// frob:tests crates/grimble-model/src/check/decl/kind_mismatch.rs::kind_clash
#[test]
fn qz8_baud_against_hz_is_unit011_in_both_directions() {
    let body = format!(
        "{PACK}declare attr line_rate: [baud];\n{}",
        node("  attr line_rate = 115200Hz;\n")
    );
    let got = run(&body);
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got[0].0, "UNIT011");
    for label in ["wants", "got", "fix", "see"] {
        assert!(got[0].1.contains(label), "{label} in {}", got[0].1);
    }
    assert!(
        got[0].1.contains("declare attr line_rate: [Hz];"),
        "{}",
        got[0].1
    );
    let ok = format!(
        "{PACK}declare attr line_rate: [baud];\n{}",
        node("  attr line_rate = 115200baud;\n")
    );
    assert!(run(&ok).is_empty(), "{:?}", run(&ok));
    let back = format!(
        "{PACK}declare attr clock: [Hz];\n{}",
        node("  attr clock = 9600baud;\n")
    );
    assert_eq!(codes(&back), ["UNIT011"]);
}

// frob:tests crates/grimble-model/src/check/decl/kind_mismatch.rs::kind_clash
#[test]
fn qz8_a_temperature_literal_in_a_delta_slot_is_a_delta_and_in_another_kind_is_not() {
    let delta = format!(
        "{PACK}declare attr rise: [K]<delta>;\n{}",
        node("  attr rise = 20K;\n")
    );
    assert!(run(&delta).is_empty(), "{:?}", run(&delta));
    let wrong = format!(
        "{PACK}declare attr rise: [K]<frequency>;\n{}",
        node("  attr rise = 20K;\n")
    );
    assert_eq!(codes(&wrong), ["UNIT011"]);
    assert_eq!(codes(&node("  attr rise = 20K;\n")), ["UNIT001"]);
}

// frob:tests crates/grimble-model/src/units.rs::Quantity.to_base
#[test]
fn qz8_degc_applies_its_offset_exactly() {
    let t = si();
    let c = q("80", "degC").to_base(t).unwrap();
    let k = q("353.15", "K").to_base(t).unwrap();
    assert_eq!(c.value, k.value);
    assert_eq!(c.dim, k.dim);
    assert_eq!(
        q("0", "degC").to_base(t).unwrap().value,
        Rational::parse("5463/20").unwrap()
    );
    // a linear unit is unchanged
    assert_eq!(
        q("5", "K").to_base(t).unwrap().value,
        Rational::new(5, 1).unwrap()
    );
    assert_eq!(t.unit_kind("degC"), Some("temperature"));
    assert_eq!(t.unit_kind("mK"), Some("temperature"));
}

// frob:tests crates/grimble-model/src/units.rs::kind_op
#[test]
fn qz8_the_position_rule_reads_the_pack_rows() {
    let t = si();
    assert_eq!(
        t.kind_op(Some("temperature"), '-', Some("temperature")),
        Ok(Some("delta".to_owned()))
    );
    assert_eq!(
        t.kind_op(Some("temperature"), '+', Some("delta")),
        Ok(Some("temperature".to_owned()))
    );
    assert!(
        t.kind_op(Some("temperature"), '+', Some("temperature"))
            .is_err()
    );
    assert!(t.kind_op(Some("temperature"), '*', None).is_err());
    assert_eq!(
        t.kind_op(Some("delta"), '+', Some("delta")),
        Ok(Some("delta".to_owned()))
    );
}

// frob:tests crates/grimble-model/src/quantity_check.rs::unknown_rule
#[test]
fn qz8_a_log_unit_is_unit015_with_or_without_the_pack() {
    for pack in ["", PACK] {
        let body = format!(
            "{pack}{}",
            node("  attr gain = 3dB;\n  attr level = 20dBm;\n")
        );
        let got = run(&body);
        assert_eq!(
            got.iter().map(|g| g.0.as_str()).collect::<Vec<_>>(),
            ["UNIT015", "UNIT015"]
        );
        for label in ["wants", "got", "fix", "see"] {
            assert!(got[0].1.contains(label), "{label} in {}", got[0].1);
        }
        assert!(got[0].1.contains("frob explain UNIT015"), "{}", got[0].1);
    }
    assert!(builtin().resolve("dB").is_err());
    assert!(builtin().resolve("dBm").is_err());
}
