use super::*;
use std::fs;

fn fixture(label: &str, bytes: &[u8]) -> (PathBuf, PathBuf) {
    let dir = std::env::temp_dir().join(format!(
        "jetblade_rc_{}_{}_{}",
        label,
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&dir).unwrap();
    let path = dir.join("Jetblade").join(FILE);
    fs::create_dir(path.parent().unwrap()).unwrap();
    fs::write(&path, bytes).unwrap();
    (dir, path)
}

#[test]
fn old_progress_ghost_and_presentation_survive_disk_roundtrip() {
    let (dir,path)=fixture("legacy",br#"{"music":0.2,"reduced_motion":true,"craft":[12,12],"cups":{"0-2":1},"records":{"A":{"race":93.1,"lap":28.0,"ghost_craft":12,"ghost":[[1,2,3,4],[5,6,7,8]]}}}"#);
    let mut s = read(&dir).unwrap();
    assert_eq!(s.presentation, Presentation::default());
    for profile in 0..4 {
        s.presentation = Presentation::preset(profile);
        if profile == 3 {
            s.presentation.awards = Length::Short;
        }
        let expected = s.presentation;
        write_atomic(&path, &s).unwrap();
        s = read(&dir).unwrap();
        assert_eq!(s.presentation, expected);
        assert!(s.reduced_motion);
        assert_eq!((s.craft, s.music, s.cups["0-2"]), ([12, 12], 0.2, 1));
        let r = &s.records["A"];
        assert_eq!(
            (r.race, r.lap, r.time_trial, r.ghost_craft),
            (Some(93.1), Some(28.), None, 12)
        );
        assert_eq!(r.ghost, [[1., 2., 3., 4.], [5., 6., 7., 8.]]);
        assert!(!s.preserve_source);
    }
    assert_eq!(fs::read_dir(path.parent().unwrap()).unwrap().count(), 1);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn malformed_fields_preserve_other_records_and_the_original_bytes() {
    let data=br#"{"music":"bad","level":2,"records":{"bad":false,"good":{"lap":55,"ghost":[[1,2,3,4],[5,6,7,8]]}},"cups":{"0-1":1}}"#;
    let (dir, path) = fixture("damage", data);
    let s = read(&dir).unwrap();
    assert!(s.preserve_source);
    assert_eq!(s.music, Save::default().music);
    assert_eq!((s.level, s.cups["0-1"]), (2, 1));
    assert_eq!(s.records.len(), 1);
    assert_eq!(s.records["good"].lap, Some(55.));
    assert_eq!(s.records["good"].ghost[1], [5., 6., 7., 8.]);
    assert_eq!(fs::read(&path).unwrap(), data);
    write_atomic(&path, &s).unwrap();
    write_atomic(&path, &s).unwrap();
    let backups = fs::read_dir(path.parent().unwrap())
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().unwrap() == "bak")
        .collect::<Vec<_>>();
    assert_eq!(backups.len(), 1);
    assert_eq!(fs::read(&backups[0]).unwrap(), data);
    assert_eq!(read(&dir).unwrap().records["good"].lap, Some(55.));
    assert!(
        serde_json::to_value(&s)
            .unwrap()
            .get("preserve_source")
            .is_none()
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn truncated_primary_falls_back_without_clobbering_files() {
    let (dir, path) = fixture("broken", b"{");
    let old = dir.join("Glassturm");
    fs::create_dir(&old).unwrap();
    let good = br#"{"records":{"A":{"race":100}}}"#;
    fs::write(old.join(FILE), good).unwrap();
    let s = read(&dir).unwrap();
    assert_eq!(s.records["A"].race, Some(100.));
    assert!(s.preserve_source);
    let collision = path.with_extension("42.bak");
    fs::write(&collision, b"keep").unwrap();
    assert!(protect_invalid(&path, 42).is_err());
    assert_eq!(fs::read(&collision).unwrap(), b"keep");
    assert_eq!(fs::read(&path).unwrap(), b"{");
    write_atomic(&path, &s).unwrap();
    assert_eq!(fs::read(old.join(FILE)).unwrap(), good);
    assert!(!read(&dir).unwrap().preserve_source);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn repeated_record_does_not_replace_the_winning_ghost() {
    let mut r = Record::default();
    let ghost = vec![[1., 2., 3., 4.]; 4];
    assert!(r.record_time_trial(81., 7, ghost.clone()));
    for t in [81., 82., f32::NAN, -1.] {
        assert!(!r.record_time_trial(t, 8, vec![]));
        assert_eq!((r.time_trial, r.ghost_craft), (Some(81.), 7));
        assert_eq!(r.ghost, ghost);
    }
}
