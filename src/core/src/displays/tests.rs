//! Displays as niri names them, and where each of them can go.

use super::*;
use crate::{json, kdl};

const ANSWER: &str = r#"{"Outputs":{
  "HDMI-A-1":{"name":"HDMI-A-1","make":"Acme","model":"Wide \"27\"","serial":"A1","physical_size":[600,340],
    "modes":[{"width":3840,"height":2160,"refresh_rate":59997,"is_preferred":true},
             {"width":1920,"height":1080,"refresh_rate":60000,"is_preferred":false}],
    "current_mode":0,"is_custom_mode":false,"vrr_supported":false,"vrr_enabled":false,
    "logical":{"x":1920,"y":0,"width":2560,"height":1440,"scale":1.5,"transform":"90"}},
  "eDP-1":{"name":"eDP-1","make":"Unknown","model":"Unknown","serial":null,"modes":[],
    "current_mode":null,"logical":null}}}"#;

fn displays() -> Vec<Display> {
    read(&json::parse(ANSWER).unwrap()).unwrap()
}

#[test]
fn reads_displays_from_left_to_right() {
    let all = displays();
    assert_eq!(all[0].title, "Built-in display");
    assert_eq!(all[1].title, "Wide \"27\"");
    assert_eq!(all[0].identity, "eDP-1");
    assert_eq!(all[0].mode, None);
    assert_eq!(all[1].identity, "Acme Wide \"27\" A1");
    assert_eq!(
        (all[1].scale, all[1].turn, all[1].position),
        (1.5, 1, (1920, 0))
    );
    assert!(all[1].modes[0].preferred && !all[1].modes[1].preferred);
}

#[test]
fn requests_are_the_ones_niri_reads() {
    let all = displays();
    assert_eq!(
        all[0].requests(),
        [r#"{"Output":{"output":"eDP-1","action":"Off"}}"#]
    );
    let actions: Vec<_> = all[1]
        .requests()
        .iter()
        .map(|r| json::parse(r).unwrap())
        .collect();
    let action = |i: usize| {
        actions[i]
            .get("Output")
            .unwrap()
            .get("action")
            .unwrap()
            .clone()
    };
    assert_eq!(action(0).text(), Some("On"));
    let mode = action(1)
        .get("Mode")
        .unwrap()
        .get("mode")
        .unwrap()
        .get("Specific")
        .unwrap()
        .clone();
    assert_eq!(mode.get("refresh").unwrap().number(), Some(59.997));
    let scale = action(2)
        .get("Scale")
        .unwrap()
        .get("scale")
        .unwrap()
        .clone();
    assert_eq!(scale.get("Specific").unwrap().number(), Some(1.5));
    assert_eq!(
        action(3)
            .get("Transform")
            .unwrap()
            .get("transform")
            .unwrap()
            .text(),
        Some("90")
    );
    let place = action(4)
        .get("Position")
        .unwrap()
        .get("position")
        .unwrap()
        .clone();
    assert_eq!(
        place.get("Specific").unwrap().get("x").unwrap().number(),
        Some(1920.0)
    );
}

#[test]
fn a_change_tells_the_others_their_place_first() {
    let all = [
        screen("A", (1920, 1080), 1.0, (0, 0)),
        screen("B", (1280, 800), 1.0, (-1280, 0)),
        Display {
            mode: None,
            ..screen("C", (800, 600), 1.0, (9, 9))
        },
    ];
    let told = requests(&all, 1);
    assert_eq!(
        told[0],
        r#"{"Output":{"output":"A","action":{"Position":{"position":{"Specific":{"x":0,"y":0}}}}}}"#
    );
    assert_eq!(
        told[1..],
        all[1].requests(),
        "and one that is off hears nothing"
    );
}

#[test]
fn saving_replaces_these_displays_and_keeps_the_others() {
    let old = "output \"eDP-1\" { scale 3; }\noutput \"Other\" { off; }\n\
        layout { row-across-screens false; }";
    let nodes = save(&displays(), &kdl::parse(old).unwrap());
    let names: Vec<_> = nodes[..3].iter().map(|n| n.args[0].as_str()).collect();
    assert_eq!(names, ["eDP-1", "Acme Wide \"27\" A1", "Other"]);
    assert!(!crate::one_row::is_on(&nodes), "the choice stays");
    assert!(nodes[0].child("off").is_some() && nodes[0].child("scale").is_none());
    assert_eq!(nodes[1].value("mode"), Some("3840x2160@59.997"));
    assert_eq!(nodes[1].child("position").unwrap().prop("x"), Some("1920"));
    assert_eq!(save(&displays(), &nodes), nodes);
}

fn screen(title: &str, size: (u32, u32), scale: f64, position: (i64, i64)) -> Display {
    Display {
        connector: title.into(),
        identity: title.into(),
        lasting: title.into(),
        title: title.into(),
        modes: vec![Mode {
            width: size.0,
            height: size.1,
            refresh: 60_000,
            preferred: true,
        }],
        mode: Some(0),
        scale,
        turn: 0,
        position,
    }
}

#[test]
fn a_display_goes_beside_another_one_edge_to_edge() {
    let mut all = vec![
        screen("Laptop", (2880, 1800), 1.5, (0, 0)),
        screen("Desk", (3840, 2160), 2.0, (1920, 0)),
    ];
    let wanted = [
        ("Left of Laptop", (-1920, 0)),
        ("Right of Laptop", (1920, 0)),
        ("Above Laptop", (0, -1080)),
        ("Below Laptop", (0, 1200)),
    ]
    .map(|(name, place)| (name.to_owned(), place));
    assert_eq!(places(&all, 1), wanted);
    // On its side it is as wide as it was high.
    all[1].turn = 1;
    assert_eq!(places(&all, 1)[0].1, (-1080, 0));
    all[0].mode = None;
    assert!(places(&all, 1).is_empty() && places(&all, 0).is_empty());
}

#[test]
fn two_displays_of_one_model_are_told_apart() {
    let mut all = vec![
        screen("Desk", (1000, 1000), 1.0, (0, 0)),
        screen("Desk", (1000, 1000), 1.0, (1000, 0)),
    ];
    all[0].connector = "DP-1".into();
    all[1].connector = "DP-2".into();
    assert_eq!(places(&all, 1)[0].0, "Left of Desk (DP-1)");
    assert_eq!(places(&all, 0)[0].0, "Left of Desk (DP-2)");
    all[0].title = "Laptop".into();
    assert_eq!(places(&all, 1)[0].0, "Left of Laptop");
}

#[test]
fn a_place_that_covers_a_third_display_is_not_offered() {
    let all = [
        screen("A", (1000, 1000), 1.0, (0, 0)),
        screen("B", (1000, 1000), 1.0, (1000, 0)),
        screen("C", (1000, 1000), 1.0, (2000, 0)),
    ];
    let names: Vec<_> = places(&all, 2).into_iter().map(|(name, _)| name).collect();
    let wanted = [
        "Left of A",
        "Above A",
        "Below A",
        "Right of B",
        "Above B",
        "Below B",
    ];
    assert_eq!(names, wanted);
}

#[test]
fn an_answer_it_does_not_know_is_an_error() {
    for text in [
        "{}",
        r#"{"Outputs":{"a":{}}}"#,
        r#"{"Outputs":{"a":{"name":"a","make":"b","model":"c","modes":[{}]}}}"#,
    ] {
        assert!(read(&json::parse(text).unwrap()).is_err(), "{text}");
    }
}

#[test]
fn a_current_mode_that_is_not_in_the_list_counts_as_none() {
    let text =
        r#"{"Outputs":{"a":{"name":"a","make":"b","model":"c","modes":[],"current_mode":3}}}"#;
    assert_eq!(read(&json::parse(text).unwrap()).unwrap()[0].mode, None);
}
