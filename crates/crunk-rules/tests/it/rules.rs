//! The rule pages of `src/rules/*.md` as an mdtest corpus, and the registry/family checks that
//! need the generated index.

// frob:ticket 01M43ATASM383KB9130JY79XVV

use crunk_rules::family::{CheckTier, FAMILIES, family, is_waivable};
use crunk_rules::registry::{catalog_mismatches, entries, render_markdown, unknown_families};
use crunk_rules::rules::{
    INDEX, a11y001::A11y001, a11y002::A11y002, bp001::Bp001, bp002::Bp002, bp003::Bp003,
    color001::Color001, color002::Color002, comp001::Comp001, comp002::Comp002, comp003::Comp003,
    comp004::Comp004, comp005::Comp005, comp006::Comp006, comp007::Comp007, comp008::Comp008,
    comp009::Comp009, content001::Content001, content002::Content002, content003::Content003,
    content004::Content004, content005::Content005, content006::Content006, content007::Content007,
    contrast001::Contrast001, contrast002::Contrast002, craft001::Craft001, craft002::Craft002,
    craft003::Craft003, craft004::Craft004, craft005::Craft005, craft006::Craft006,
    craft007::Craft007, craft008::Craft008, craft009::Craft009, craft010::Craft010,
    craft011::Craft011, craft012::Craft012, craft013::Craft013, export001::Export001,
    export002::Export002, export003::Export003, gx001::Gx001, gx002::Gx002, gx003::Gx003,
    gx004::Gx004, gx005::Gx005, human001::Human001, human002::Human002, i18n001::I18n001,
    i18n002::I18n002, layer001::Layer001, layout001::Layout001, layout002::Layout002,
    layout003::Layout003, layout004::Layout004, layout005::Layout005, org001::Org001,
    org002::Org002, org003::Org003, org004::Org004, org005::Org005, radius001::Radius001,
    resp001::Resp001, scene001::Scene001, scene002::Scene002, scene003::Scene003,
    scene004::Scene004, scene005::Scene005, scene006::Scene006, size001::Size001, slop001::Slop001,
    slop003::Slop003, slop004::Slop004, slop010::Slop010, slop011::Slop011, slop014::Slop014,
    slop020::Slop020, slop021::Slop021, slop022::Slop022, slop026::Slop026, slop027::Slop027,
    slop028::Slop028, slop029::Slop029, slop040::Slop040, slop060::Slop060, space001::Space001,
    spec001::Spec001, state001::State001, state002::State002, state003::State003,
    state004::State004, state005::State005, state006::State006, state007::State007,
    token002::Token002, token003::Token003, token004::Token004, token005::Token005,
    token006::Token006, token007::Token007, token008::Token008, token009::Token009,
    token010::Token010, tokens001::Tokens001, tw001::Tw001, tw002::Tw002, tw003::Tw003,
    tw004::Tw004, tw005::Tw005, type001::Type001, type002::Type002, type003::Type003,
    waive001::Waive001,
};
use gob_rules::{RuleDecl, Severity, run_file};
use gob_text::FileInterner;

use crate::support;

struct Host;
impl crunk_rules::CrunkHost for Host {}

fn runner(case: &gob_mdtest::Case) -> Vec<gob_rules::Finding> {
    match case.rule.as_str() {
        "WAIVE001" => waive_runner(case),
        _ => project_runner(case),
    }
}

// frob:ticket 01M4PZNN0YRSDAJJEF0XGY7D6P
/// The throwaway project of a case: its primary file plus every extra `file=` block.
fn case_project(case: &gob_mdtest::Case) -> support::Project {
    let extra: Vec<(&str, &str)> = case
        .files
        .iter()
        .skip(1)
        .map(|f| (f.file_name.as_str(), f.text.as_str()))
        .collect();
    support::project_files(&case.file_name, &case.text, &extra, case.config.as_deref())
}

#[allow(clippy::too_many_lines)] // one arm per project rule; a flat dispatch table
fn project_runner(case: &gob_mdtest::Case) -> Vec<gob_rules::Finding> {
    // frob:tests crates/crunk-rules/src/rules/color001.rs::Color001
    // frob:tests crates/crunk-rules/src/rules/color002.rs::Color002
    // frob:tests crates/crunk-rules/src/rules/comp001.rs::Comp001
    // frob:tests crates/crunk-rules/src/rules/comp002.rs::Comp002
    // frob:tests crates/crunk-rules/src/rules/comp003.rs::Comp003
    // frob:tests crates/crunk-rules/src/rules/comp004.rs::Comp004
    // frob:tests crates/crunk-rules/src/rules/comp005.rs::Comp005
    // frob:tests crates/crunk-rules/src/rules/comp006.rs::Comp006
    // frob:tests crates/crunk-rules/src/rules/comp007.rs::Comp007
    // frob:tests crates/crunk-rules/src/rules/comp008.rs::Comp008
    // frob:tests crates/crunk-rules/src/rules/comp009.rs::Comp009
    // frob:tests crates/crunk-rules/src/rules/contrast001.rs::Contrast001
    // frob:tests crates/crunk-rules/src/rules/contrast002.rs::Contrast002
    // frob:tests crates/crunk-rules/src/rules/craft001.rs::Craft001
    // frob:tests crates/crunk-rules/src/rules/craft002.rs::Craft002
    // frob:tests crates/crunk-rules/src/rules/craft003.rs::Craft003
    // frob:tests crates/crunk-rules/src/rules/craft004.rs::Craft004
    // frob:tests crates/crunk-rules/src/rules/craft005.rs::Craft005
    // frob:tests crates/crunk-rules/src/rules/craft006.rs::Craft006
    // frob:tests crates/crunk-rules/src/rules/craft007.rs::Craft007
    // frob:tests crates/crunk-rules/src/rules/craft008.rs::Craft008
    // frob:tests crates/crunk-rules/src/rules/craft009.rs::Craft009
    // frob:tests crates/crunk-rules/src/rules/craft010.rs::Craft010
    // frob:tests crates/crunk-rules/src/rules/craft011.rs::Craft011
    // frob:tests crates/crunk-rules/src/rules/craft012.rs::Craft012
    // frob:tests crates/crunk-rules/src/rules/craft013.rs::Craft013
    // frob:tests crates/crunk-rules/src/rules/space001.rs::Space001
    // frob:tests crates/crunk-rules/src/rules/type001.rs::Type001
    // frob:tests crates/crunk-rules/src/rules/type002.rs::Type002
    // frob:tests crates/crunk-rules/src/rules/type003.rs::Type003
    // frob:tests crates/crunk-rules/src/rules/radius001.rs::Radius001
    // frob:tests crates/crunk-rules/src/rules/size001.rs::Size001
    // frob:tests crates/crunk-rules/src/rules/layer001.rs::Layer001
    // frob:tests crates/crunk-rules/src/rules/layout001.rs::Layout001
    // frob:tests crates/crunk-rules/src/rules/layout002.rs::Layout002
    // frob:tests crates/crunk-rules/src/rules/layout003.rs::Layout003
    // frob:tests crates/crunk-rules/src/rules/layout004.rs::Layout004
    // frob:tests crates/crunk-rules/src/rules/layout005.rs::Layout005
    // frob:tests crates/crunk-rules/src/rules/spec001.rs::Spec001
    // frob:tests crates/crunk-rules/src/rules/state001.rs::State001
    // frob:tests crates/crunk-rules/src/rules/state002.rs::State002
    // frob:tests crates/crunk-rules/src/rules/state003.rs::State003
    // frob:tests crates/crunk-rules/src/rules/state004.rs::State004
    // frob:tests crates/crunk-rules/src/rules/state005.rs::State005
    // frob:tests crates/crunk-rules/src/rules/state006.rs::State006
    // frob:tests crates/crunk-rules/src/rules/state007.rs::State007
    // frob:tests crates/crunk-rules/src/rules/org001.rs::Org001
    // frob:tests crates/crunk-rules/src/rules/org002.rs::Org002
    // frob:tests crates/crunk-rules/src/rules/org003.rs::Org003
    // frob:tests crates/crunk-rules/src/rules/org004.rs::Org004
    // frob:tests crates/crunk-rules/src/rules/org005.rs::Org005
    // frob:tests crates/crunk-rules/src/rules/a11y001.rs::A11y001
    // frob:tests crates/crunk-rules/src/rules/a11y002.rs::A11y002
    // frob:tests crates/crunk-rules/src/rules/bp001.rs::Bp001
    // frob:tests crates/crunk-rules/src/rules/bp002.rs::Bp002
    // frob:tests crates/crunk-rules/src/rules/bp003.rs::Bp003
    // frob:tests crates/crunk-rules/src/rules/token002.rs::Token002
    // frob:tests crates/crunk-rules/src/rules/token003.rs::Token003
    // frob:tests crates/crunk-rules/src/rules/token004.rs::Token004
    // frob:tests crates/crunk-rules/src/rules/token005.rs::Token005
    // frob:tests crates/crunk-rules/src/rules/token006.rs::Token006
    // frob:tests crates/crunk-rules/src/rules/token007.rs::Token007
    // frob:tests crates/crunk-rules/src/rules/token008.rs::Token008
    // frob:tests crates/crunk-rules/src/rules/token009.rs::Token009
    // frob:tests crates/crunk-rules/src/rules/token010.rs::Token010
    // frob:tests crates/crunk-rules/src/rules/export001.rs::Export001
    // frob:tests crates/crunk-rules/src/rules/export002.rs::Export002
    // frob:tests crates/crunk-rules/src/rules/export003.rs::Export003
    // frob:tests crates/crunk-rules/src/rules/tokens001.rs::Tokens001
    // frob:tests crates/crunk-rules/src/rules/tw001.rs::Tw001
    // frob:tests crates/crunk-rules/src/rules/tw002.rs::Tw002
    // frob:tests crates/crunk-rules/src/rules/tw003.rs::Tw003
    // frob:tests crates/crunk-rules/src/rules/tw004.rs::Tw004
    // frob:tests crates/crunk-rules/src/rules/tw005.rs::Tw005
    // frob:tests crates/crunk-rules/src/rules/human001.rs::Human001
    // frob:tests crates/crunk-rules/src/rules/human002.rs::Human002
    // frob:tests crates/crunk-rules/src/rules/gx001.rs::Gx001
    // frob:tests crates/crunk-rules/src/rules/gx002.rs::Gx002
    // frob:tests crates/crunk-rules/src/rules/gx003.rs::Gx003
    // frob:tests crates/crunk-rules/src/rules/gx004.rs::Gx004
    // frob:tests crates/crunk-rules/src/rules/gx005.rs::Gx005
    // frob:tests crates/crunk-rules/src/rules/resp001.rs::Resp001
    // frob:tests crates/crunk-rules/src/rules/scene001.rs::Scene001
    // frob:tests crates/crunk-rules/src/rules/scene002.rs::Scene002
    // frob:tests crates/crunk-rules/src/rules/scene003.rs::Scene003
    // frob:tests crates/crunk-rules/src/rules/scene004.rs::Scene004
    // frob:tests crates/crunk-rules/src/rules/scene005.rs::Scene005
    // frob:tests crates/crunk-rules/src/rules/scene006.rs::Scene006
    // frob:tests crates/crunk-rules/src/rules/content001.rs::Content001
    // frob:tests crates/crunk-rules/src/rules/content002.rs::Content002
    // frob:tests crates/crunk-rules/src/rules/content003.rs::Content003
    // frob:tests crates/crunk-rules/src/rules/content004.rs::Content004
    // frob:tests crates/crunk-rules/src/rules/content005.rs::Content005
    // frob:tests crates/crunk-rules/src/rules/content006.rs::Content006
    // frob:tests crates/crunk-rules/src/rules/content007.rs::Content007
    // frob:tests crates/crunk-rules/src/rules/i18n001.rs::I18n001
    // frob:tests crates/crunk-rules/src/rules/i18n002.rs::I18n002
    // frob:tests crates/crunk-rules/src/rules/slop001.rs::Slop001
    // frob:tests crates/crunk-rules/src/rules/slop003.rs::Slop003
    // frob:tests crates/crunk-rules/src/rules/slop004.rs::Slop004
    // frob:tests crates/crunk-rules/src/rules/slop010.rs::Slop010
    // frob:tests crates/crunk-rules/src/rules/slop011.rs::Slop011
    // frob:tests crates/crunk-rules/src/rules/slop014.rs::Slop014
    // frob:tests crates/crunk-rules/src/rules/slop020.rs::Slop020
    // frob:tests crates/crunk-rules/src/rules/slop021.rs::Slop021
    // frob:tests crates/crunk-rules/src/rules/slop022.rs::Slop022
    // frob:tests crates/crunk-rules/src/rules/slop026.rs::Slop026
    // frob:tests crates/crunk-rules/src/rules/slop027.rs::Slop027
    // frob:tests crates/crunk-rules/src/rules/slop028.rs::Slop028
    // frob:tests crates/crunk-rules/src/rules/slop029.rs::Slop029
    // frob:tests crates/crunk-rules/src/rules/slop040.rs::Slop040
    // frob:tests crates/crunk-rules/src/rules/slop060.rs::Slop060
    let host = case_project(case);
    match case.rule.as_str() {
        "COLOR001" => support::run_case::<Color001>(&host, case),
        "COLOR002" => support::run_case::<Color002>(&host, case),
        "COMP001" => support::run_case::<Comp001>(&host, case),
        "COMP002" => support::run_case::<Comp002>(&host, case),
        "COMP003" => support::run_case::<Comp003>(&host, case),
        "COMP004" => support::run_case::<Comp004>(&host, case),
        "COMP005" => support::run_case::<Comp005>(&host, case),
        "COMP006" => support::run_case::<Comp006>(&host, case),
        "COMP007" => support::run_case::<Comp007>(&host, case),
        "COMP008" => support::run_case::<Comp008>(&host, case),
        "COMP009" => support::run_case::<Comp009>(&host, case),
        "SPEC001" => support::run_case::<Spec001>(&host, case),
        "CONTRAST001" => support::run_case::<Contrast001>(&host, case),
        "CONTRAST002" => support::run_case::<Contrast002>(&host, case),
        "CRAFT001" => support::run_case::<Craft001>(&host, case),
        "CRAFT002" => support::run_case::<Craft002>(&host, case),
        "CRAFT003" => support::run_case::<Craft003>(&host, case),
        "CRAFT004" => support::run_case::<Craft004>(&host, case),
        "CRAFT005" => support::run_case::<Craft005>(&host, case),
        "CRAFT006" => support::run_case::<Craft006>(&host, case),
        "CRAFT007" => support::run_case::<Craft007>(&host, case),
        "CRAFT008" => support::run_case::<Craft008>(&host, case),
        "CRAFT009" => support::run_case::<Craft009>(&host, case),
        "CRAFT010" => support::run_case::<Craft010>(&host, case),
        "CRAFT011" => support::run_case::<Craft011>(&host, case),
        "CRAFT012" => support::run_case::<Craft012>(&host, case),
        "CRAFT013" => support::run_case::<Craft013>(&host, case),
        "SPACE001" => support::run_case::<Space001>(&host, case),
        "TYPE001" => support::run_case::<Type001>(&host, case),
        "TYPE002" => support::run_case::<Type002>(&host, case),
        "TYPE003" => support::run_case::<Type003>(&host, case),
        "RADIUS001" => support::run_case::<Radius001>(&host, case),
        "SIZE001" => support::run_case::<Size001>(&host, case),
        "SLOP001" => support::run_case::<Slop001>(&host, case),
        "SLOP003" => support::run_case::<Slop003>(&host, case),
        "SLOP004" => support::run_case::<Slop004>(&host, case),
        "SLOP010" => support::run_case::<Slop010>(&host, case),
        "SLOP011" => support::run_case::<Slop011>(&host, case),
        "SLOP014" => support::run_case::<Slop014>(&host, case),
        "SLOP020" => support::run_case::<Slop020>(&host, case),
        "SLOP021" => support::run_case::<Slop021>(&host, case),
        "SLOP022" => support::run_case::<Slop022>(&host, case),
        "SLOP026" => support::run_case::<Slop026>(&host, case),
        "SLOP027" => support::run_case::<Slop027>(&host, case),
        "SLOP028" => support::run_case::<Slop028>(&host, case),
        "SLOP029" => support::run_case::<Slop029>(&host, case),
        "SLOP040" => support::run_case::<Slop040>(&host, case),
        "SLOP060" => support::run_case::<Slop060>(&host, case),
        "LAYER001" => support::run_case::<Layer001>(&host, case),
        "LAYOUT001" => support::run_case::<Layout001>(&host, case),
        "LAYOUT002" => support::run_case::<Layout002>(&host, case),
        "LAYOUT003" => support::run_case::<Layout003>(&host, case),
        "LAYOUT004" => support::run_case::<Layout004>(&host, case),
        "LAYOUT005" => support::run_case::<Layout005>(&host, case),
        "STATE001" => support::run_case::<State001>(&host, case),
        "STATE002" => support::run_case::<State002>(&host, case),
        "STATE003" => support::run_case::<State003>(&host, case),
        "STATE004" => support::run_case::<State004>(&host, case),
        "STATE005" => support::run_case::<State005>(&host, case),
        "STATE006" => support::run_case::<State006>(&host, case),
        "STATE007" => support::run_case::<State007>(&host, case),
        "RESP001" => support::run_case::<Resp001>(&host, case),
        "SCENE001" => support::run_case::<Scene001>(&host, case),
        "SCENE002" => support::run_case::<Scene002>(&host, case),
        "SCENE003" => support::run_case::<Scene003>(&host, case),
        "SCENE004" => support::run_case::<Scene004>(&host, case),
        "SCENE005" => support::run_case::<Scene005>(&host, case),
        "SCENE006" => support::run_case::<Scene006>(&host, case),
        "CONTENT001" => support::run_case::<Content001>(&host, case),
        "CONTENT002" => support::run_case::<Content002>(&host, case),
        "CONTENT003" => support::run_case::<Content003>(&host, case),
        "CONTENT004" => support::run_case::<Content004>(&host, case),
        "CONTENT005" => support::run_case::<Content005>(&host, case),
        "CONTENT006" => support::run_case::<Content006>(&host, case),
        "CONTENT007" => support::run_case::<Content007>(&host, case),
        "I18N001" => support::run_case::<I18n001>(&host, case),
        "I18N002" => support::run_case::<I18n002>(&host, case),
        "ORG001" => support::run_case::<Org001>(&host, case),
        "ORG002" => support::run_case::<Org002>(&host, case),
        "ORG003" => support::run_case::<Org003>(&host, case),
        "ORG004" => support::run_case::<Org004>(&host, case),
        "ORG005" => support::run_case::<Org005>(&host, case),
        "A11Y001" => support::run_case::<A11y001>(&host, case),
        "A11Y002" => support::run_case::<A11y002>(&host, case),
        "BP001" => support::run_case::<Bp001>(&host, case),
        "BP002" => support::run_case::<Bp002>(&host, case),
        "BP003" => support::run_case::<Bp003>(&host, case),
        "TOKEN002" => support::run_case::<Token002>(&host, case),
        "TOKEN003" => support::run_case::<Token003>(&host, case),
        "TOKEN004" => support::run_case::<Token004>(&host, case),
        "TOKEN005" => support::run_case::<Token005>(&host, case),
        "TOKEN006" => support::run_case::<Token006>(&host, case),
        "TOKEN007" => support::run_case::<Token007>(&host, case),
        "TOKEN008" => support::run_case::<Token008>(&host, case),
        "TOKEN009" => support::run_case::<Token009>(&host, case),
        "TOKEN010" => support::run_case::<Token010>(&host, case),
        "EXPORT001" => support::run_case::<Export001>(&host, case),
        "EXPORT002" => support::run_case::<Export002>(&host, case),
        "EXPORT003" => support::run_case::<Export003>(&host, case),
        "TOKENS001" => support::run_case::<Tokens001>(&host, case),
        "GX001" => support::run_case::<Gx001>(&host, case),
        "GX002" => support::run_case::<Gx002>(&host, case),
        "GX003" => support::run_case::<Gx003>(&host, case),
        "GX004" => support::run_case::<Gx004>(&host, case),
        "GX005" => support::run_case::<Gx005>(&host, case),
        "HUMAN001" => support::run_case::<Human001>(&host, case),
        "HUMAN002" => support::run_case::<Human002>(&host, case),
        "TW001" => support::run_case::<Tw001>(&host, case),
        "TW002" => support::run_case::<Tw002>(&host, case),
        "TW003" => support::run_case::<Tw003>(&host, case),
        "TW004" => support::run_case::<Tw004>(&host, case),
        "TW005" => support::run_case::<Tw005>(&host, case),
        other => unreachable!("no runner for {other}"),
    }
}

fn waive_runner(case: &gob_mdtest::Case) -> Vec<gob_rules::Finding> {
    // frob:tests crates/crunk-rules/src/rules/waive001.rs::Waive001
    let mut files = FileInterner::new();
    let file = files.intern(&case.file_name);
    run_file::<Waive001, Host>(&Waive001, &Host, &case.text)
        .into_iter()
        .map(|e| e.into_finding(Waive001::DEF, Some(file), &case.file_name))
        .collect()
}

gob_mdtest::mdtest!(dir = "src/rules", runner = runner);

// frob:tests crates/crunk-rules/src/registry.rs::entries
#[test]
#[allow(clippy::too_many_lines, reason = "one assertion per registry row")]
fn the_registry_lists_id_family_severity_fixable_and_doc() {
    let listed = entries(&[&INDEX]);
    let ids: Vec<&str> = listed.iter().map(|e| e.id).collect();
    assert_eq!(
        ids,
        [
            "A11Y001",
            "A11Y002",
            "BP001",
            "BP002",
            "BP003",
            "COLOR001",
            "COLOR002",
            "COMP001",
            "COMP002",
            "COMP003",
            "COMP004",
            "COMP005",
            "COMP006",
            "COMP007",
            "COMP008",
            "COMP009",
            "CONTENT001",
            "CONTENT002",
            "CONTENT003",
            "CONTENT004",
            "CONTENT005",
            "CONTENT006",
            "CONTENT007",
            "CONTRAST001",
            "CONTRAST002",
            "CRAFT001",
            "CRAFT002",
            "CRAFT003",
            "CRAFT004",
            "CRAFT005",
            "CRAFT006",
            "CRAFT007",
            "CRAFT008",
            "CRAFT009",
            "CRAFT010",
            "CRAFT011",
            "CRAFT012",
            "CRAFT013",
            "EXPORT001",
            "EXPORT002",
            "EXPORT003",
            "GX001",
            "GX002",
            "GX003",
            "GX004",
            "GX005",
            "HUMAN001",
            "HUMAN002",
            "I18N001",
            "I18N002",
            "LAYER001",
            "LAYOUT001",
            "LAYOUT002",
            "LAYOUT003",
            "LAYOUT004",
            "LAYOUT005",
            "ORG001",
            "ORG002",
            "ORG003",
            "ORG004",
            "ORG005",
            "RADIUS001",
            "RESP001",
            "SCENE001",
            "SCENE002",
            "SCENE003",
            "SCENE004",
            "SCENE005",
            "SCENE006",
            "SIZE001",
            "SLOP001",
            "SLOP003",
            "SLOP004",
            "SLOP010",
            "SLOP011",
            "SLOP014",
            "SLOP020",
            "SLOP021",
            "SLOP022",
            "SLOP026",
            "SLOP027",
            "SLOP028",
            "SLOP029",
            "SLOP040",
            "SLOP060",
            "SPACE001",
            "SPEC001",
            "STATE001",
            "STATE002",
            "STATE003",
            "STATE004",
            "STATE005",
            "STATE006",
            "STATE007",
            "TOKEN002",
            "TOKEN003",
            "TOKEN004",
            "TOKEN005",
            "TOKEN006",
            "TOKEN007",
            "TOKEN008",
            "TOKEN009",
            "TOKEN010",
            "TOKENS001",
            "TW001",
            "TW002",
            "TW003",
            "TW004",
            "TW005",
            "TYPE001",
            "TYPE002",
            "TYPE003",
            "WAIVE001"
        ]
    );
    let e = listed
        .iter()
        .find(|e| e.id == "WAIVE001")
        .expect("WAIVE001");
    assert_eq!(
        (e.id, e.slug, e.family),
        ("WAIVE001", "waiver-without-reason", "WAIVE")
    );
    assert_eq!(e.severity, Severity::Error);
    assert!(!e.fixable);
    assert_eq!(e.tiers, [CheckTier::T0]);
    assert!(
        e.summary.starts_with("Flags a `crunk:waive` comment"),
        "{}",
        e.summary
    );
}

// frob:tests crates/crunk-rules/src/registry.rs::unknown_families
#[test]
fn every_declared_family_has_a_metadata_row() {
    assert_eq!(unknown_families(&[&INDEX]), Vec::<&str>::new());
}

// frob:tests crates/crunk-rules/src/registry.rs::catalog_mismatches
#[test]
fn declared_severities_agree_with_the_spec_catalog() {
    assert!(catalog_mismatches(&[&INDEX]).is_empty());
}

// frob:tests crates/crunk-rules/src/family.rs::family
#[test]
fn family_prefixes_are_unique_and_every_catalog_prefix_has_a_row() {
    let mut seen = std::collections::BTreeSet::new();
    for f in FAMILIES {
        assert!(seen.insert(f.prefix), "duplicate family {}", f.prefix);
    }
    for row in crunk_spec::catalog::CATALOG {
        assert!(
            family(row.prefix).is_some(),
            "catalog family {} has no row",
            row.prefix
        );
    }
}

// frob:tests crates/gob-rules/src/gate.rs::gates_of
#[test]
fn human_rules_declare_release_only_gates_and_others_run_everywhere() {
    use gob_rules::{Gate, RuleSettings, gates_of, rule_in_gate};
    let settings = RuleSettings::default();
    for id in ["HUMAN001", "HUMAN002"] {
        let def = crunk_rules::rules::INDEX
            .metas
            .iter()
            .find(|d| d.id == id)
            .expect("rule");
        assert_eq!(
            gates_of(def, &settings).into_iter().collect::<Vec<_>>(),
            vec![Gate::Release]
        );
        assert!(!rule_in_gate(def, &settings, Gate::Local));
        assert!(!rule_in_gate(def, &settings, Gate::Ci));
        assert!(rule_in_gate(def, &settings, Gate::Release));
    }
    let waive = waive_def();
    assert!(rule_in_gate(waive, &settings, Gate::Local));
}

// frob:tests crates/crunk-rules/src/family.rs::is_waivable
#[test]
fn only_declaration_level_families_are_waivable() {
    assert!(is_waivable("COLOR001"));
    assert!(is_waivable("SPACE001"));
    assert!(!is_waivable("ORG002"));
    assert!(!is_waivable("WAIVE001"));
    assert!(!is_waivable("NOPE001"));
}

// frob:tests crates/crunk-rules/src/registry.rs::render_markdown
#[test]
fn the_registry_page_names_every_rule_and_family() {
    let page = render_markdown(&[&INDEX]);
    assert!(page.contains(
        "| COLOR001 | color-off-palette | COLOR | error | local, ci, release | yes | T0, T2 |"
    ));
    assert!(page.contains(
        "| WAIVE001 | waiver-without-reason | WAIVE | error | local, ci, release | no | T0 |"
    ));
    assert!(page.contains("| HUMAN | T0 | no |"));
    assert!(page.contains("| HUMAN001 | human-review-stale | HUMAN | error | release |"));
}

fn waive_def() -> &'static gob_rules::RuleDef {
    INDEX
        .metas
        .iter()
        .copied()
        .find(|d| d.id == "WAIVE001")
        .expect("WAIVE001 is declared")
}

fn spec_with(lint: &str) -> crunk_spec::DesignSpec {
    let text = crunk_spec::presets::preset("default")
        .expect("default preset")
        .replace("[lint]", &format!("[lint]\n{lint}"));
    crunk_spec::parse_spec(
        &text,
        std::path::Path::new("crunk.toml"),
        std::path::Path::new("."),
    )
    .expect("spec")
}

// frob:tests crates/crunk-rules/src/lint.rs::severity_of
#[test]
fn lint_levels_map_onto_pipeline_severities() {
    let waive = waive_def();
    assert_eq!(
        crunk_rules::lint::severity_of(&spec_with(""), waive),
        Some(Severity::Error)
    );
    assert_eq!(
        crunk_rules::lint::severity_of(&spec_with("WAIVE001 = \"warn\""), waive),
        Some(Severity::Error)
    );
    assert_eq!(
        crunk_rules::lint::severity_of(&spec_with("WAIVE001 = \"off\""), waive),
        None
    );
}

// frob:ticket 01M8MMBWYDB4VEVTWET7T6962H
// frob:tests crates/crunk-rules/src/lint.rs::severity_of
// frob:tests crates/crunk-rules/src/lint.rs::apply
#[test]
fn lint_turns_off_a_rule_or_family_outside_the_catalog_and_keeps_other_severities() {
    let gx002 = INDEX
        .metas
        .iter()
        .copied()
        .find(|d| d.id == "GX002")
        .expect("GX002 is declared");
    assert_eq!(
        crunk_rules::lint::severity_of(&spec_with(""), gx002),
        Some(Severity::Error)
    );
    for lint in ["GX002 = \"off\"", "GX = \"off\""] {
        assert_eq!(
            crunk_rules::lint::severity_of(&spec_with(lint), gx002),
            None,
            "{lint}"
        );
    }
    // Every family crunk knows is a valid [lint] key, so no family is unconfigurable.
    for fam in crunk_rules::family::FAMILIES {
        assert!(crunk_spec::catalog::is_family(fam.prefix), "{}", fam.prefix);
    }
}

// frob:tests crates/crunk-rules/src/rules/mod.rs::bind
#[test]
fn bind_yields_one_bound_rule_per_declaration() {
    let bound = crunk_rules::rules::bind::<dyn crunk_rules::CrunkHost>();
    let ids: Vec<&str> = bound.iter().map(|b| b.def.id).collect();
    assert_eq!(ids.len(), 113);
    assert!(ids.contains(&"SPACE001"));
}

// frob:ticket 01M4CXRHCPXFBNQDX85QY70Q62
// frob:tests crates/crunk-rules/src/host.rs::missing_scene_inputs
// frob:tests crates/crunk-rules/src/host.rs::scene_subjects
// frob:tests crates/crunk-rules/src/host.rs::CrunkHost.scenes
// frob:tests crates/crunk-rules/src/scene_files.rs::SceneFile.is_content
// frob:tests crates/crunk-rules/src/scene_files.rs::rect
#[test]
fn scene_host_accessors_report_inputs_and_subjects() {
    use crunk_rules::host::{missing_scene_inputs, scene_subjects};

    let without = support::project("css/a.css", "a { color: red; }", None);
    assert!(missing_scene_inputs(&without).is_some());
    assert_eq!(scene_subjects(&without), 0);
}

// frob:ticket 01M4CXRHCPXFBNQDX85QY70Q62
// frob:tests crates/crunk-rules/src/host.rs::missing_scene_inputs
// frob:tests crates/crunk-rules/src/host.rs::scene_subjects
// frob:tests crates/crunk-rules/src/host.rs::CrunkHost.scenes
// frob:tests crates/crunk-rules/src/scene_files.rs::SceneFile.is_content
// frob:tests crates/crunk-rules/src/scene_files.rs::rect
#[test]
fn scene_host_accessors_report_inputs_and_subjects_part_2() {
    use crunk_rules::CrunkHost as _;
    use crunk_rules::host::{missing_scene_inputs, scene_subjects};
    use crunk_rules::scene_files::rect;

    let with = support::project("css/a.css", "a { color: red; }", Some("breakpoints-scenes"));
    assert!(missing_scene_inputs(&with).is_none());
    let facts = with.scenes().expect("scenes loaded");
    assert_eq!(scene_subjects(&with), facts.files.len());
    let file = &facts.files[0];
    let node = &file.solve.nodes[0];
    let (left, top, right, bottom) = rect(node);
    assert!(right >= left && bottom >= top);
    assert!(!file.is_content(node));
}

// frob:ticket 01M4CXR89ERNB60CEDG60E2DXH
// frob:tests crates/crunk-rules/src/host.rs::CrunkHost.screens
// frob:tests crates/crunk-rules/src/host.rs::missing_screen_inputs
// frob:tests crates/crunk-rules/src/host.rs::screen_subjects
#[test]
fn screen_host_accessors_report_inputs_and_subjects() {
    use crunk_rules::CrunkHost as _;
    use crunk_rules::host::{missing_screen_inputs, screen_subjects};

    let without = support::project("css/a.css", "a { color: red; }", None);
    let reason = missing_screen_inputs(&without).expect("no screen files");
    assert!(reason.contains("screen.toml"));
    assert_eq!(screen_subjects(&without), 0);
    let facts = without.screens().expect("screens loaded");
    assert!(facts.files.is_empty());
}

// frob:ticket 01M6Z2SXMWBKP1SS1NPE0MT1GQ
// frob:tests crates/crunk-rules/src/scene_docs.rs::SceneDocFile.solve_at
#[test]
fn scene_doc_solve_at_follows_the_requested_viewport() {
    use crunk_rules::CrunkHost as _;

    let host = support::project(
        "design/scenes/home.scene.html",
        "<div data-id=\"root\" style=\"width:100%;height:50px\"></div>\n",
        None,
    );
    let file = &host.scene_docs().expect("scene docs").files[0];
    let narrow = file.solve_at((375.0, 667.0)).expect("solves");
    let wide = file.solve_at((1280.0, 800.0)).expect("solves");
    assert!((narrow.nodes[0].width - 375.0).abs() < 1.0);
    assert!((wide.nodes[0].width - 1280.0).abs() < 1.0);
    let bad = support::project("design/scenes/bad.scene.html", "<div></div>\n", None);
    assert!(
        bad.scene_docs().expect("scene docs").files[0]
            .solve_at((375.0, 667.0))
            .is_err()
    );
}

// frob:ticket 01M5EF4A7DQJQ2SHXYAYCAB73X
// frob:tests crates/crunk-rules/src/host.rs::CrunkHost.renders
#[test]
fn renders_host_accessor_reports_the_ledger_only_for_render_cases() {
    use crunk_rules::CrunkHost as _;

    let plain = support::project("css/a.css", "a { color: red; }", None);
    assert!(plain.renders().is_none());
    let rendered = support::project("css/a.css", "a { color: red; }", Some("render-complete"));
    assert!(
        rendered
            .renders()
            .is_some_and(|l| l.has("home", "default", "desk"))
    );
}

// frob:ticket 01M5EF4A9VM42NW2805KJJ86Q4
// frob:tests crates/crunk-rules/src/render_ledger.rs::ledger_inapplicable
#[test]
fn ledger_inapplicable_reports_a_missing_ledger_only() {
    let plain = support::project("css/a.css", "a { color: red; }", None);
    assert_eq!(
        crunk_rules::render_ledger::ledger_inapplicable(&plain).as_deref(),
        Some("no render ledger was gathered")
    );
    let rendered = support::project("css/a.css", "a { color: red; }", Some("render-complete"));
    assert!(crunk_rules::render_ledger::ledger_inapplicable(&rendered).is_none());
}

// frob:tests crates/crunk-rules/src/rules/mod.rs::BindPart.push_all
#[test]
fn a_part_appends_only_its_own_rules() {
    use crunk_rules::rules::{BindPart, Part0};
    let mut rules: Vec<gob_rules::BoundRule<dyn crunk_rules::CrunkHost>> = Vec::new();
    Part0::push_all(&mut rules);
    assert!(!rules.is_empty());
    assert!(rules.len() < 100);
}

// frob:ticket 01M5XCVZFESE41V1GVEYC5VP5X
// frob:tests crates/crunk-rules/src/export_figma.rs::plan_findings
#[test]
fn figma_plan_findings_are_empty_without_a_figma_table() {
    use crunk_rules::CrunkHost;
    let none = support::project("css/a.css", "a { color: red; }", None);
    let spec = none.spec().expect("spec");
    assert!(
        crunk_rules::export_figma::plan_findings(spec)
            .expect("tokens")
            .is_empty()
    );
}

// frob:ticket 01M5XCVZFESE41V1GVEYC5VP5X
// frob:tests crates/crunk-rules/src/export_figma.rs::plan_findings
#[test]
fn figma_plan_findings_name_the_limit_when_exceeded() {
    use crunk_rules::CrunkHost;
    let tiny = support::project("css/a.css", "a { color: red; }", Some("figma-tiny"));
    let spec = tiny.spec().expect("spec");
    let found = crunk_rules::export_figma::plan_findings(spec).expect("tokens");
    assert!(found.iter().any(|m| m.contains('1')));
}
