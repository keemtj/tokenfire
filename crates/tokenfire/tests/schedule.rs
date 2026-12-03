use std::path::Path;

use chrono::{Local, TimeZone};
use quick_xml::events::Event;
use quick_xml::Reader;
use tokenfire::schedule::{next_run, path_env, plist_xml, LABEL};

fn sample() -> String {
    plist_xml(
        Path::new("/Users/u/.cargo/bin/tokenfire"),
        "/opt/homebrew/bin:/usr/bin:/bin",
        Path::new("/Users/u/.tokenfire/logs/sync.log"),
    )
}

#[test]
fn plist_has_schedule_path_and_label() {
    let x = sample();
    assert_eq!(LABEL, "local.tokenfire.sync");
    assert!(x.contains("<string>local.tokenfire.sync</string>"));
    assert!(x.contains("/opt/homebrew/bin:/usr/bin:/bin"));
    assert!(x.contains("<string>--non-interactive</string>"));
    assert!(x.contains("<string>sync</string>"));
    assert!(x.contains("<string>/Users/u/.cargo/bin/tokenfire</string>"));
    assert!(x.contains("<key>RunAtLoad</key>\n    <false/>"));
    assert_eq!(
        x.matches("<string>/Users/u/.tokenfire/logs/sync.log</string>")
            .count(),
        2
    );
    let mut reader = Reader::from_str(&x);
    loop {
        if reader.read_event().expect("올바른 XML이어야 한다") == Event::Eof {
            break;
        }
    }
}

#[test]
fn plist_has_four_times() {
    let x = sample();
    let (_, intervals) = x.split_once("<key>StartCalendarInterval</key>").unwrap();
    let (intervals, _) = intervals.split_once("</array>").unwrap();
    assert!(intervals.trim_start().starts_with("<array>"));
    assert_eq!(intervals.matches("<dict>").count(), 4);
    let intervals = intervals
        .lines()
        .map(str::trim)
        .collect::<Vec<_>>()
        .join("");
    for hour in [6, 12, 18, 22] {
        assert!(intervals.contains(&format!(
            "<dict><key>Hour</key><integer>{hour}</integer><key>Minute</key><integer>0</integer></dict>"
        )));
    }
    assert!(!x.contains("<integer>4</integer>"));
}

#[test]
fn next_run_cases() {
    for ((hour, minute), (next_day, next_hour)) in [
        ((5, 59), (2, 6)),
        ((6, 0), (2, 12)),
        ((21, 30), (2, 22)),
        ((22, 0), (3, 6)),
        ((23, 10), (3, 6)),
    ] {
        let now = Local
            .with_ymd_and_hms(2026, 12, 2, hour, minute, 0)
            .unwrap();
        let expected = Local
            .with_ymd_and_hms(2026, 12, next_day, next_hour, 0, 0)
            .unwrap();
        assert_eq!(next_run(now), expected);
    }
}

#[test]
fn plist_escapes_special_characters() {
    let x = plist_xml(Path::new("/a&b/<x>"), "/p", Path::new("/l"));
    assert!(x.contains("/a&amp;b/&lt;x&gt;"));
    let mut reader = Reader::from_str(&x);
    while !matches!(
        reader.read_event().expect("올바른 XML이어야 한다"),
        Event::Eof
    ) {}
}

#[test]
fn path_env_puts_gh_dir_first() {
    assert_eq!(
        path_env(Path::new("/opt/homebrew/bin/gh")),
        "/opt/homebrew/bin:/usr/bin:/bin"
    );
}
