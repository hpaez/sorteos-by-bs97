use sorteo_core::models::HistoryItem;
use sorteo_core::rules::DEFAULT_BOTS;
use sorteo_core::settings::DistMode;

use super::*;

fn store() -> (tempfile::TempDir, JsonStore) {
    let dir = tempfile::tempdir().unwrap();
    let store = JsonStore::open(dir.path().join("data")).unwrap();
    (dir, store)
}

fn put(store: &JsonStore, doc: Document, bytes: &[u8]) {
    fs::write(store.path(doc), bytes).unwrap();
}

#[test]
fn a_fresh_folder_loads_defaults_with_the_known_bots() {
    let (_tmp, store) = store();
    let loaded = store.load();
    assert_eq!(loaded.errors, Vec::<StoreError>::new());
    assert_eq!(loaded.state, SavedState::default());
    assert_eq!(loaded.state.blacklist.len(), DEFAULT_BOTS.len());
}

#[test]
fn reads_files_written_by_the_csharp_version() {
    let (_tmp, store) = store();
    // JavaScriptSerializer output, written with a UTF-8 BOM; version 1 "split + repeats".
    let mut settings = UTF8_BOM.to_vec();
    settings.extend_from_slice(
        br#"{"Channel":"bassote97","Entry":1,"Keyword":"!gane","Prizes":3,"Dist":1,"Repeat":true,"Luck":2}"#,
    );
    put(&store, Document::Settings, &settings);
    put(&store, Document::Blacklist, br#"["nightbot","zbot"]"#);
    put(
        &store,
        Document::Manual,
        br#"[{"Login":"ana","Display":"Ana"}]"#,
    );
    put(
        &store,
        Document::History,
        r#"[{"At":1800000000000,"Channel":"bassote97","Items":[{"Prize":"Skin","Display":"Ana"}]}]"#
            .as_bytes(),
    );

    let Loaded { state, errors } = store.load();
    assert_eq!(errors, Vec::<StoreError>::new());
    assert_eq!(state.settings.channel, "bassote97");
    assert_eq!(state.settings.keyword, "!gane");
    assert_eq!((state.settings.prizes, state.settings.luck), (3, 2));
    assert_eq!(state.settings.dist, DistMode::Chaotic);
    assert_eq!(state.blacklist, ["nightbot", "zbot"]);
    assert_eq!(state.manual[0].display, "Ana");
    assert_eq!(
        state.history[0].items,
        [HistoryItem {
            prize: "Skin".into(),
            display: "Ana".into(),
            login: String::new(),
        }]
    );
}

#[test]
fn a_damaged_file_is_set_aside_and_the_rest_still_loads() {
    let (_tmp, store) = store();
    put(&store, Document::Settings, b"{ not json");
    put(&store, Document::Manual, br#"[{"Login":"ana"}]"#);
    let loaded = store.load();
    assert_eq!(
        loaded.errors,
        [StoreError {
            document: Document::Settings,
            kind: StoreErrorKind::Corrupt
        }]
    );
    assert_eq!(loaded.state.settings, Settings::default());
    assert_eq!(loaded.state.manual.len(), 1);
    assert!(store.dir().join("settings.json.corrupt").exists());
    assert!(!store.path(Document::Settings).exists());
}

#[test]
fn saves_round_trip_and_leave_no_temporary_files() {
    let (_tmp, store) = store();
    let settings = Settings {
        channel: "bassote97".into(),
        prizes: 4,
        ..Settings::default()
    };
    store.save_settings(&settings).unwrap();
    store
        .save_blacklist(&["zbot".into(), "abot".into(), "zbot".into()])
        .unwrap();
    store
        .save_manual(&[ManualUser {
            login: "ana".into(),
            display: "Ana".into(),
        }])
        .unwrap();
    store.save_history(&[HistoryEntry::default()]).unwrap();
    store.save_settings(&settings).unwrap(); // replacing an existing file works too

    let state = store.load().state;
    assert_eq!(state.settings, settings);
    assert_eq!(state.blacklist, ["abot", "zbot"]);
    assert_eq!(state.manual.len(), 1);
    assert_eq!(state.history.len(), 1);
    let names: Vec<String> = fs::read_dir(store.dir())
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|n| {
            Path::new(n)
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("tmp"))
        })
        .collect();
    assert_eq!(names, Vec::<String>::new());
}

#[test]
fn saved_settings_use_the_csharp_field_names() {
    let (_tmp, store) = store();
    store.save_settings(&Settings::default()).unwrap();
    let text = fs::read_to_string(store.path(Document::Settings)).unwrap();
    assert!(text.contains(r#""Keyword":"!sorteo""#), "{text}");
    assert!(text.contains(r#""Dist":0"#), "{text}");
    assert!(!text.contains("Repeat"), "{text}");
}

#[test]
fn first_run_copies_the_version_1_folder_once() {
    let base = tempfile::tempdir().unwrap();
    let legacy = base.path().join(LEGACY_FOLDER);
    fs::create_dir_all(&legacy).unwrap();
    fs::write(legacy.join("blacklist.json"), r#"["oldbot"]"#).unwrap();

    let store = JsonStore::open(prepare_folder(base.path())).unwrap();
    assert_eq!(store.load().state.blacklist, ["oldbot"]);

    fs::write(legacy.join("blacklist.json"), r#"["newer"]"#).unwrap();
    let again = JsonStore::open(prepare_folder(base.path())).unwrap();
    assert_eq!(again.load().state.blacklist, ["oldbot"], "not copied twice");
}
