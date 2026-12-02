//! `client` mode against a fake `ISteamUGC`. Nothing here talks to Steam:
//! CI has no Steam client, and a real call would publish on someone's
//! account.

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};

use pdx_ws::change_note::ChangeNoteInput;
use pdx_ws::client::{
    self, Created, Error, Event, ItemUpdate, LEGAL_AGREEMENT_URL, LocalizedUpdate, Submitted,
    Workshop, drift,
};
use pdx_ws::config::{Config, Visibility};
use pdx_ws::item_id::ItemId;
use pdx_ws::plan::{ModPlan, Plan};

/// What one `submit_update` got, with the published copy's descriptor read
/// while the copy still existed.
#[derive(Debug)]
struct Submission {
    app_id: u32,
    item: ItemId,
    update: ItemUpdate,
    descriptor: Option<String>,
}

#[derive(Default)]
struct FakeWorkshop {
    next_id: u64,
    needs_agreement: bool,
    fail_submit: bool,
    fail_localized: bool,
    install_dir: Option<PathBuf>,
    created: RefCell<Vec<u32>>,
    submissions: RefCell<Vec<Submission>>,
    /// The localized updates, each with the number of main updates before
    /// it.
    localized: RefCell<Vec<(usize, ItemId, LocalizedUpdate)>>,
}

impl Workshop for FakeWorkshop {
    fn create_item(&mut self, app_id: u32) -> Result<Created, Error> {
        self.created.borrow_mut().push(app_id);
        Ok(Created {
            item_id: ItemId::try_from(self.next_id).unwrap(),
            needs_agreement: self.needs_agreement,
        })
    }

    fn submit_update(
        &mut self,
        app_id: u32,
        item: ItemId,
        update: &ItemUpdate,
        events: &mut dyn FnMut(Event),
    ) -> Result<Submitted, Error> {
        if self.fail_submit {
            return Err(Error::Steam {
                action: "upload the item",
                reason: "k_EResultFail".to_owned(),
            });
        }
        events(Event::Progress {
            stage: client::Stage::UploadingContent,
            done: 50,
            total: 100,
        });
        self.submissions.borrow_mut().push(Submission {
            app_id,
            item,
            update: update.clone(),
            descriptor: update
                .content
                .as_ref()
                .and_then(|content| fs::read_to_string(content.join("descriptor.mod")).ok()),
        });
        Ok(Submitted {
            needs_agreement: self.needs_agreement,
        })
    }

    fn submit_localized(
        &mut self,
        _app_id: u32,
        item: ItemId,
        update: &LocalizedUpdate,
    ) -> Result<(), Error> {
        if self.fail_localized {
            return Err(Error::Steam {
                action: "set a localized title and description",
                reason: format!("k_EResultFail ({})", update.language),
            });
        }
        let after = self.submissions.borrow().len();
        self.localized
            .borrow_mut()
            .push((after, item, update.clone()));
        Ok(())
    }

    fn install_dir(&self, _app_id: u32) -> Option<PathBuf> {
        self.install_dir.clone()
    }
}

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

/// A scratch copy of a fixture, because `init` writes into the repository.
fn scratch(name: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    copy_dir(&fixture(name), dir.path());
    dir
}

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

fn load(dir: &Path) -> (Config, ModPlan) {
    let config = Config::load(&dir.join("workshop.toml")).unwrap();
    let mut plan = Plan::build(&config, &[]).unwrap();
    (config, plan.mods.remove(0))
}

fn id(value: u64) -> ItemId {
    ItemId::try_from(value).unwrap()
}

#[test]
fn init_creates_writes_back_and_uploads_a_descriptor_mod() {
    let repo = scratch("eu4-unpublished");
    let (config, plan) = load(repo.path());
    let mut workshop = FakeWorkshop {
        next_id: 3_900_000_001,
        ..FakeWorkshop::default()
    };
    let mut events = Vec::new();
    let created = client::init(
        &mut workshop,
        &config,
        &plan,
        &ChangeNoteInput::default(),
        &mut |event| events.push(event.to_string()),
    )
    .unwrap();

    assert_eq!(created.item_id, id(3_900_000_001));
    assert_eq!(created.write_back, "descriptor.mod");
    assert!(!created.needs_agreement);
    assert_eq!(*workshop.created.borrow(), [236850]);

    // The repository's descriptor got the ID, as the launcher writes it.
    let descriptor = fs::read_to_string(repo.path().join("descriptor.mod")).unwrap();
    assert!(
        descriptor.ends_with("remote_file_id=\"3900000001\"\n"),
        "{descriptor}"
    );

    let submissions = workshop.submissions.borrow();
    let [submission] = &submissions[..] else {
        panic!("one upload expected");
    };
    assert_eq!(submission.app_id, 236850);
    assert_eq!(submission.item, id(3_900_000_001));
    let update = &submission.update;
    assert_eq!(update.title, "Unpublished Fixture");
    assert_eq!(update.tags, ["Graphics"]);
    // A new item is private unless workshop.toml says otherwise.
    assert_eq!(update.visibility, Some(Visibility::Private));
    assert_eq!(update.preview, None);
    assert_eq!(update.change_note.as_deref(), Some("Version 0.1.0"));
    assert!(update.content.as_deref().unwrap().is_absolute());
    // The published copy's descriptor carries the new ID too.
    let copied = submission.descriptor.as_deref().unwrap();
    assert!(copied.contains("remote_file_id=\"3900000001\""), "{copied}");

    assert!(events[0].starts_with("created Workshop item 3900000001"));
    assert!(
        events
            .iter()
            .any(|event| event.contains("uploading the content: 50 of 100 bytes (50%)"))
    );
}

#[test]
fn init_writes_item_id_into_workshop_toml_for_metadata_json_games() {
    let repo = scratch("eu5");
    let (config, plan) = load(repo.path());
    let mut workshop = FakeWorkshop {
        next_id: 77,
        needs_agreement: true,
        ..FakeWorkshop::default()
    };
    let mut events = Vec::new();
    let created = client::init(
        &mut workshop,
        &config,
        &plan,
        &ChangeNoteInput::default(),
        &mut |event| events.push(event.to_string()),
    )
    .unwrap();
    assert_eq!(created.write_back, "workshop.toml");
    assert!(created.needs_agreement);
    assert!(
        events
            .iter()
            .any(|event| event.contains(LEGAL_AGREEMENT_URL)),
        "{events:?}"
    );

    let toml = fs::read_to_string(repo.path().join("workshop.toml")).unwrap();
    assert!(toml.contains("item_id = 77"), "{toml}");
    // The configured visibility wins over the private default.
    let submissions = workshop.submissions.borrow();
    assert_eq!(submissions[0].update.visibility, Some(Visibility::Private));
    assert_eq!(submissions[0].update.tags, ["Gameplay", "Map", "1.0"]);
    // The repository now plans to the new item.
    let (_, replanned) = load(repo.path());
    assert_eq!(replanned.item.id, Some(id(77)));
}

#[test]
fn a_failed_upload_after_create_keeps_the_written_id() {
    let repo = scratch("eu4-unpublished");
    let (config, plan) = load(repo.path());
    let mut workshop = FakeWorkshop {
        next_id: 9,
        fail_submit: true,
        ..FakeWorkshop::default()
    };
    let error = client::init(
        &mut workshop,
        &config,
        &plan,
        &ChangeNoteInput::default(),
        &mut |_| {},
    )
    .unwrap_err();
    assert!(matches!(error, Error::AfterCreate { .. }), "{error}");
    assert_eq!(error.exit_code(), 1);
    let message = error.to_string();
    assert!(message.contains("Workshop item 9 exists"), "{message}");
    assert!(
        message.contains("pdx-ws publish --mode client"),
        "{message}"
    );
    let descriptor = fs::read_to_string(repo.path().join("descriptor.mod")).unwrap();
    assert!(descriptor.contains("remote_file_id=\"9\""));
}

#[test]
fn init_refuses_a_mod_that_has_an_item() {
    let (config, plan) = load(&fixture("eu4"));
    let mut workshop = FakeWorkshop::default();
    let error = client::init(
        &mut workshop,
        &config,
        &plan,
        &ChangeNoteInput::default(),
        &mut |_| {},
    )
    .unwrap_err();
    assert!(matches!(error, Error::AlreadyExists(_)), "{error}");
    assert_eq!(error.exit_code(), 2);
    assert!(workshop.created.borrow().is_empty());
}

#[test]
fn publish_updates_the_existing_item_with_tags() {
    let (_, plan) = load(&fixture("eu4"));
    let mut workshop = FakeWorkshop::default();
    let published = client::publish(&mut workshop, &plan, &mut |_| {}).unwrap();
    assert_eq!(published.item_id, id(2948217283));
    assert!(!published.created);
    assert!(workshop.created.borrow().is_empty());

    let submissions = workshop.submissions.borrow();
    let update = &submissions[0].update;
    assert_eq!(submissions[0].item, id(2948217283));
    assert_eq!(update.title, "Fixture Mod");
    assert_eq!(update.tags, ["Gameplay", "Missions and Decisions"]);
    assert_eq!(update.visibility, Some(Visibility::Public));
    assert_eq!(update.description, plan.metadata.description);
    assert_eq!(update.change_note, plan.metadata.change_note);
    let preview = update.preview.as_deref().unwrap();
    assert!(preview.is_absolute() && preview.ends_with("thumbnail.png"));
    // The copy, not the repository, is uploaded.
    let copied = submissions[0].descriptor.as_deref().unwrap();
    assert!(!copied.lines().any(|line| line.starts_with("path=")));
}

/// A scratch copy of a fixture with `client_content = false` at the end of
/// its `[[mod]]`.
fn texts_only(name: &str) -> tempfile::TempDir {
    let repo = scratch(name);
    let config = repo.path().join("workshop.toml");
    let mut text = fs::read_to_string(&config).unwrap();
    text.push_str("client_content = false\n");
    fs::write(&config, text).unwrap();
    repo
}

#[test]
fn texts_only_publish_leaves_the_content_and_the_change_note_out() {
    let repo = texts_only("eu4");
    let (_, plan) = load(repo.path());
    assert!(!plan.client_content);
    let mut workshop = FakeWorkshop::default();
    let mut events = Vec::new();
    client::publish(&mut workshop, &plan, &mut |event| {
        events.push(event.to_string())
    })
    .unwrap();

    let submissions = workshop.submissions.borrow();
    let [submission] = &submissions[..] else {
        panic!("one update expected");
    };
    let update = &submission.update;
    assert_eq!(submission.item, id(2948217283));
    assert_eq!(update.content, None);
    // A change note describes content, which this update does not carry.
    assert_eq!(update.change_note, None);
    assert!(plan.metadata.change_note.is_some());
    // Everything else is sent as in a full publish.
    assert_eq!(update.title, "Fixture Mod");
    assert_eq!(update.tags, ["Gameplay", "Missions and Decisions"]);
    assert_eq!(update.description, plan.metadata.description);
    assert_eq!(update.visibility, Some(Visibility::Public));
    assert!(
        update
            .preview
            .as_deref()
            .unwrap()
            .ends_with("thumbnail.png")
    );
    assert!(
        events
            .iter()
            .any(|event| event.contains("the item keeps its content")),
        "{events:?}"
    );
}

#[test]
fn texts_only_publish_still_sends_each_language() {
    let repo = texts_only("localized");
    let (_, plan) = load(repo.path());
    let mut workshop = FakeWorkshop::default();
    client::publish(&mut workshop, &plan, &mut |_| {}).unwrap();
    assert_eq!(workshop.submissions.borrow()[0].update.content, None);
    let languages: Vec<String> = workshop
        .localized
        .borrow()
        .iter()
        .map(|(after, _, update)| {
            assert_eq!(*after, 1);
            update.language.clone()
        })
        .collect();
    assert_eq!(languages, ["japanese", "koreana", "schinese"]);
}

#[test]
fn texts_only_init_refuses_a_plugin_folder_before_creating_the_item() {
    for folder in ["anvil", "Anvil"] {
        let repo = texts_only("eu4-unpublished");
        let plugin = repo.path().join(folder).join("my-plugin");
        fs::create_dir_all(&plugin).unwrap();
        fs::write(plugin.join("plugin.toml"), "id = \"my-plugin\"\n").unwrap();
        let (config, plan) = load(repo.path());
        assert_eq!(
            client::check_init_content(&plan).unwrap_err().to_string(),
            format!(
                "the published copy has `{folder}/`, and `client_content = false` lets `init` \
                 upload only placeholder content; leave the plugin folder out of the mod folder \
                 and let CI upload it"
            )
        );
        let mut workshop = FakeWorkshop {
            next_id: 3_900_000_001,
            ..FakeWorkshop::default()
        };
        let error = client::init(
            &mut workshop,
            &config,
            &plan,
            &ChangeNoteInput::default(),
            &mut |_| {},
        )
        .unwrap_err();
        assert!(matches!(error, Error::PluginFolder(_)), "{error}");
        assert_eq!(error.exit_code(), 2);
        assert!(workshop.created.borrow().is_empty());
        let descriptor = fs::read_to_string(repo.path().join("descriptor.mod")).unwrap();
        assert!(!descriptor.contains("remote_file_id"), "{descriptor}");
    }
}

#[test]
fn texts_only_init_uploads_placeholder_content() {
    // A file named like the folder, a deeper `anvil/` and an excluded one
    // are not a plugin folder at the top of the copy.
    let repo = texts_only("eu4-unpublished");
    fs::write(repo.path().join("anvil.txt"), "notes").unwrap();
    fs::create_dir_all(repo.path().join("gfx/anvil")).unwrap();
    fs::write(repo.path().join("gfx/anvil/icon.dds"), "x").unwrap();
    let (config, plan) = load(repo.path());
    client::check_init_content(&plan).unwrap();
    let mut workshop = FakeWorkshop {
        next_id: 3_900_000_001,
        ..FakeWorkshop::default()
    };
    client::init(
        &mut workshop,
        &config,
        &plan,
        &ChangeNoteInput::default(),
        &mut |_| {},
    )
    .unwrap();
    let submissions = workshop.submissions.borrow();
    // init sets the content even with client_content = false: an item
    // needs some, and this one is a placeholder.
    assert!(submissions[0].update.content.is_some());
    assert_eq!(submissions[0].update.visibility, Some(Visibility::Private));
}

#[test]
fn the_plugin_folder_is_allowed_by_default_and_when_excluded() {
    let repo = scratch("eu4-unpublished");
    fs::create_dir_all(repo.path().join("anvil/my-plugin")).unwrap();
    fs::write(repo.path().join("anvil/my-plugin/plugin.toml"), "").unwrap();
    let (_, plan) = load(repo.path());
    assert!(plan.client_content);
    client::check_init_content(&plan).unwrap();

    let config = repo.path().join("workshop.toml");
    let mut text = fs::read_to_string(&config).unwrap();
    text.push_str("exclude = [\"anvil/**\"]\nclient_content = false\n");
    fs::write(&config, text).unwrap();
    let (_, plan) = load(repo.path());
    client::check_init_content(&plan).unwrap();
}

#[test]
fn publish_needs_an_item_and_keeps_visibility_when_unset() {
    let (_, plan) = load(&fixture("eu4-unpublished"));
    let error = client::publish(&mut FakeWorkshop::default(), &plan, &mut |_| {}).unwrap_err();
    assert!(matches!(error, Error::NoItemId));
    assert_eq!(error.exit_code(), 2);

    let (_, plan) = load(&fixture("vic3"));
    let mut workshop = FakeWorkshop::default();
    client::publish(&mut workshop, &plan, &mut |_| {}).unwrap();
    assert_eq!(workshop.submissions.borrow()[0].update.visibility, None);
}

#[test]
fn one_game_per_run() {
    let config = Config::load(&fixture("multi").join("workshop.toml")).unwrap();
    let plan = Plan::build(&config, &[]).unwrap();
    let error = client::single_game(&plan).unwrap_err();
    assert_eq!(
        error.to_string(),
        "client mode publishes the mods of one game per run, and this selection has eu4, \
         hoi4; pick mods with --mod"
    );
    let plan = Plan::build(&config, &["alpha".to_owned()]).unwrap();
    assert_eq!(
        client::single_game(&plan).unwrap(),
        Some(pdx_ws::game::Game::Eu4)
    );
}

#[test]
fn the_checksum_cross_check_reads_the_installed_manifest() {
    let (_, plan) = load(&fixture("eu4"));
    let install = tempfile::tempdir().unwrap();
    let mut workshop = FakeWorkshop {
        install_dir: Some(install.path().to_owned()),
        ..FakeWorkshop::default()
    };
    let warnings = drift::cross_check(&workshop, &plan);
    assert_eq!(warnings.len(), 1);
    assert!(warnings[0].starts_with("cannot read "), "{warnings:?}");

    fs::write(
        install.path().join(drift::MANIFEST),
        "directory = {\n\tname = \"common\"\n\tsub_directories = yes\n\tfile_extension = \".txt\"\n}\n",
    )
    .unwrap();
    let warnings = drift::cross_check(&workshop, &plan);
    assert!(
        warnings
            .iter()
            .all(|warning| warning.starts_with("the bundled EU4 1.37 rules count")),
        "{warnings:?}"
    );
    assert_eq!(warnings.len(), 12);

    workshop.install_dir = None;
    assert_eq!(
        drift::cross_check(&workshop, &plan),
        [
            "Europa Universalis IV is not installed, so its checksum_manifest.txt was not \
          compared with the checksum rules"
        ]
    );

    // Games without checksum rules are not checked.
    let (_, vic3) = load(&fixture("vic3"));
    assert!(drift::cross_check(&workshop, &vic3).is_empty());
}

#[test]
fn publish_sends_each_language_after_the_main_update() {
    let (_, plan) = load(&fixture("localized"));
    let mut workshop = FakeWorkshop::default();
    let mut events = Vec::new();
    client::publish(&mut workshop, &plan, &mut |event| {
        events.push(event.to_string())
    })
    .unwrap();

    let submissions = workshop.submissions.borrow();
    assert_eq!(submissions.len(), 1);
    // The main update stays in English.
    assert_eq!(submissions[0].update.title, "Unicode Fixture");
    assert_eq!(
        submissions[0].update.description.as_deref(),
        Some("A fixture with [b]localized[/b] texts.")
    );

    let english = Some("A fixture with [b]localized[/b] texts.".to_owned());
    let localized = workshop.localized.borrow();
    let item = id(3_900_000_042);
    assert_eq!(
        *localized,
        [
            (
                1,
                item,
                LocalizedUpdate {
                    language: "japanese".to_owned(),
                    title: "ユニコードパッチ".to_owned(),
                    description: english.clone(),
                }
            ),
            (
                1,
                item,
                LocalizedUpdate {
                    language: "koreana".to_owned(),
                    title: "Unicode Fixture".to_owned(),
                    description: Some("[b]한국어[/b] 설명\n".to_owned()),
                }
            ),
            (
                1,
                item,
                LocalizedUpdate {
                    language: "schinese".to_owned(),
                    title: "统一码补丁".to_owned(),
                    description: Some("[h1]简介[/h1]\n支持[b]中文[/b]文本。".to_owned()),
                }
            ),
        ]
    );
    assert!(
        events
            .iter()
            .any(|event| event == "setting the schinese title and description"),
        "{events:?}"
    );
}

#[test]
fn a_language_without_a_description_keeps_it_when_description_is_unset() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(
        dir.path().join("workshop.toml"),
        "schema = 1\n[[mod]]\ngame = \"eu4\"\ntitles = { tchinese = \"統一碼補丁\" }\n",
    )
    .unwrap();
    fs::write(
        dir.path().join("descriptor.mod"),
        "name=\"A\"\nremote_file_id=\"5\"\n",
    )
    .unwrap();
    let (_, plan) = load(dir.path());
    assert_eq!(
        client::localized_updates(&plan),
        [LocalizedUpdate {
            language: "tchinese".to_owned(),
            title: "統一碼補丁".to_owned(),
            description: None,
        }]
    );
    let mut workshop = FakeWorkshop::default();
    let mut events = Vec::new();
    client::publish(&mut workshop, &plan, &mut |event| {
        events.push(event.to_string())
    })
    .unwrap();
    assert!(
        events.contains(&"setting the tchinese title".to_owned()),
        "{events:?}"
    );
}

#[test]
fn a_failed_localized_update_fails_the_publish() {
    let (_, plan) = load(&fixture("localized"));
    let mut workshop = FakeWorkshop {
        fail_localized: true,
        ..FakeWorkshop::default()
    };
    let error = client::publish(&mut workshop, &plan, &mut |_| {}).unwrap_err();
    assert_eq!(
        error.to_string(),
        "Steam could not set a localized title and description: k_EResultFail (japanese)"
    );
    assert_eq!(error.exit_code(), 1);
    // The main update went through first.
    assert_eq!(workshop.submissions.borrow().len(), 1);
}

#[test]
fn init_sends_the_localized_texts_too() {
    let repo = scratch("localized");
    let descriptor = repo.path().join("descriptor.mod");
    let text = fs::read_to_string(&descriptor).unwrap();
    fs::write(
        &descriptor,
        text.replace("remote_file_id=\"3900000042\"\n", ""),
    )
    .unwrap();
    let (config, plan) = load(repo.path());
    let mut workshop = FakeWorkshop {
        next_id: 3_900_000_043,
        ..FakeWorkshop::default()
    };
    client::init(
        &mut workshop,
        &config,
        &plan,
        &ChangeNoteInput::default(),
        &mut |_| {},
    )
    .unwrap();
    let localized = workshop.localized.borrow();
    let languages: Vec<_> = localized
        .iter()
        .map(|(after, item, update)| (*after, item.get(), update.language.as_str()))
        .collect();
    assert_eq!(
        languages,
        [
            (1, 3_900_000_043, "japanese"),
            (1, 3_900_000_043, "koreana"),
            (1, 3_900_000_043, "schinese")
        ]
    );
}

/// Steam's request to accept the legal agreement, in `events`.
fn agreement_notices(events: &[String]) -> usize {
    events
        .iter()
        .filter(|event| event.contains(LEGAL_AGREEMENT_URL))
        .count()
}

#[test]
fn a_failed_localized_update_keeps_the_agreement_notice_of_a_publish() {
    let (_, plan) = load(&fixture("localized"));
    let mut workshop = FakeWorkshop {
        needs_agreement: true,
        fail_localized: true,
        ..FakeWorkshop::default()
    };
    let mut events = Vec::new();
    client::publish(&mut workshop, &plan, &mut |event| {
        events.push(event.to_string());
    })
    .unwrap_err();
    assert_eq!(agreement_notices(&events), 1, "{events:?}");
}

#[test]
fn a_failed_upload_keeps_the_agreement_notice_of_init() {
    let repo = scratch("eu5");
    let (config, plan) = load(repo.path());
    let mut workshop = FakeWorkshop {
        next_id: 77,
        needs_agreement: true,
        fail_submit: true,
        ..FakeWorkshop::default()
    };
    let mut events = Vec::new();
    client::init(
        &mut workshop,
        &config,
        &plan,
        &ChangeNoteInput::default(),
        &mut |event| events.push(event.to_string()),
    )
    .unwrap_err();
    assert_eq!(agreement_notices(&events), 1, "{events:?}");
}

#[test]
fn init_gives_the_agreement_notice_once() {
    let repo = scratch("eu5");
    let (config, plan) = load(repo.path());
    let mut workshop = FakeWorkshop {
        next_id: 77,
        needs_agreement: true,
        ..FakeWorkshop::default()
    };
    let mut events = Vec::new();
    client::init(
        &mut workshop,
        &config,
        &plan,
        &ChangeNoteInput::default(),
        &mut |event| events.push(event.to_string()),
    )
    .unwrap();
    assert_eq!(agreement_notices(&events), 1, "{events:?}");
}
