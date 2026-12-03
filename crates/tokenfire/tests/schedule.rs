use std::path::Path;

use quick_xml::events::Event;
use quick_xml::Reader;
use tokenfire::schedule::{path_env, plist_xml, LABEL};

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
    assert!(x.contains("<key>Hour</key>") && x.contains("<integer>4</integer>"));
    assert!(x.contains("<key>Minute</key>") && x.contains("<integer>0</integer>"));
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
