use tokenfire_core::render::mascot::{Mascot, MascotKind};

#[test]
fn both_mascots_have_eleven_levels_of_32_grid_frames() {
    for kind in [MascotKind::Tochi, MascotKind::Burnie] {
        let m = Mascot::builtin(kind);
        assert_eq!(m.levels.len(), 11);
        for (i, lv) in m.levels.iter().enumerate() {
            assert_eq!(lv.id as usize, i);
            assert!(!lv.frames.is_empty());
            for f in lv.frames.iter().chain(std::iter::once(&lv.blink)) {
                assert_eq!(f.len(), 32);
                assert!(f.iter().all(|r| r.chars().count() == 32));
            }
        }
        assert_eq!(m.levels[6].name, "Beaconfire");
        assert_eq!(m.levels[0].name, "Cold Cinder");
    }
}

#[test]
fn kind_parses_case_insensitively() {
    assert_eq!("BURNIE".parse::<MascotKind>().unwrap(), MascotKind::Burnie);
    assert_eq!("tochi".parse::<MascotKind>().unwrap(), MascotKind::Tochi);
    assert!("foo".parse::<MascotKind>().is_err());
    assert_eq!(MascotKind::Tochi.name(), "TOCHI");
    assert_eq!(MascotKind::Burnie.name(), "BURNIE");
}
