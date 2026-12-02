use std::process::{Command, Output};

fn pdx_ws(args: &[&str]) -> Output {
    // Without credentials, `publish` stops before it would install steamcmd.
    Command::new(env!("CARGO_BIN_EXE_pdx-ws"))
        .args(args)
        .env_remove("PDX_WS_STEAM_USERNAME")
        .env_remove("PDX_WS_STEAM_SESSION")
        .output()
        .expect("pdx-ws runs")
}

#[test]
fn init_skips_mods_that_have_an_item() {
    // Every selected mod has an item, so init stops before connecting to
    // Steam. Tests never reach a real Steam client.
    let config = fixture_config("eu4");
    let output = pdx_ws(&["init", "--config", &config]);
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("already has Workshop item 2948217283; nothing to create"),
        "{stderr}"
    );
}

fn fixture_config(name: &str) -> String {
    format!(
        "{}/tests/fixtures/{name}/workshop.toml",
        env!("CARGO_MANIFEST_DIR")
    )
}

#[test]
fn github_report_writes_the_summary_outputs_and_annotations() {
    let dir = tempfile::tempdir().unwrap();
    let plan = pdx_ws(&["plan", "--config", &fixture_config("eu4"), "--json"]);
    assert_eq!(plan.status.code(), Some(0));
    let plan_json = dir.path().join("plan.json");
    std::fs::write(&plan_json, &plan.stdout).unwrap();
    let summary = dir.path().join("summary.md");
    let outputs = dir.path().join("outputs");
    let copy = dir.path().join("copy.md");

    let output = Command::new(env!("CARGO_BIN_EXE_pdx-ws"))
        .args(["github-report", "--plan"])
        .arg(&plan_json)
        .args([
            "--config",
            "tests/fixtures/eu4/workshop.toml",
            "--dry-run",
            "--summary-copy",
        ])
        .arg(&copy)
        .env("GITHUB_STEP_SUMMARY", &summary)
        .env("GITHUB_OUTPUT", &outputs)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");

    let summary = std::fs::read_to_string(&summary).unwrap();
    assert!(
        summary.starts_with("## pdx-ws plan (dry run)\n"),
        "{summary}"
    );
    assert!(summary.contains("### `.`: Fixture Mod"), "{summary}");
    assert_eq!(std::fs::read_to_string(&copy).unwrap(), summary);
    assert_eq!(
        std::fs::read_to_string(&outputs).unwrap(),
        "item-id=2948217283\n\
         item-url=https://steamcommunity.com/sharedfiles/filedetails/?id=2948217283\n"
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains(
            "::warning file=tests/fixtures/eu4/common/ideas/fixture_ideas.txt,title=Checksum \
             change::"
        ),
        "{stdout}"
    );
}

#[test]
fn plan_prints_text() {
    let output = pdx_ws(&["plan", "--config", &fixture_config("eu4")]);
    assert_eq!(output.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Title:          Fixture Mod"), "{stdout}");
    assert!(stdout.contains("descriptor.mod (without path)"), "{stdout}");
    assert!(stdout.contains("changes the EU4 checksum"), "{stdout}");
    assert!(
        stdout.contains(
            "  Description:    replaces the Workshop description (docs/description.md, \
             215 of 8000 bytes)\n    | [h1]Fixture Mod[/h1]\n    | Adds [b]missions[/b]"
        ),
        "{stdout}"
    );
    assert!(
        stdout.contains(
            "  Change note:    from docs/CHANGELOG.md, version 1.4.2\n    | [b]Version 1.4.2[/b]\n    | [b]Fixes[/b]\n"
        ),
        "{stdout}"
    );
}

#[test]
fn plan_takes_the_change_note_option() {
    let config = fixture_config("eu4");
    let output = pdx_ws(&[
        "plan",
        "--config",
        &config,
        "--change-note",
        "Hotfix for **Riga**",
        "--json",
    ]);
    assert_eq!(output.status.code(), Some(0));
    let json: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let metadata = &json["mods"][0]["metadata"];
    assert_eq!(metadata["change_note"], "Hotfix for [b]Riga[/b]");
    assert_eq!(metadata["change_note_source"]["kind"], "explicit");
    assert_eq!(metadata["description_source"], "docs/description.md");
    let description = metadata["description"].as_str().unwrap();
    assert!(
        description.starts_with("[h1]Fixture Mod[/h1]"),
        "{description}"
    );
}

#[test]
fn plan_prints_json() {
    let config = fixture_config("multi");
    let output = pdx_ws(&["plan", "--config", &config, "--mod", "beta", "--json"]);
    assert_eq!(output.status.code(), Some(0));
    let json: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["schema"], 1);
    assert_eq!(json["mods"].as_array().unwrap().len(), 1);
    assert_eq!(json["mods"][0]["id"], "beta");
    assert_eq!(json["mods"][0]["game"], "hoi4");
    assert_eq!(json["mods"][0]["item"]["id"], serde_json::Value::Null);
    assert_eq!(json["mods"][0]["checksum"]["status"], "ignored");
    let metadata = &json["mods"][0]["metadata"];
    assert_eq!(metadata["description"], serde_json::Value::Null);
    assert_eq!(metadata["change_note_source"]["kind"], "fallback");
    // In CI the fallback also links the commit.
    let note = metadata["change_note"].as_str().unwrap();
    assert!(note.starts_with("Version 2.0.0"), "{note}");
}

#[test]
fn plan_errors_exit_with_code_2() {
    let missing = format!("{}/no-such-workshop.toml", env!("CARGO_MANIFEST_DIR"));
    let config = fixture_config("multi");
    for args in [
        &["plan", "--config", missing.as_str()][..],
        &["plan", "--config", config.as_str(), "--mod", "gamma"],
    ] {
        let output = pdx_ws(args);
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        assert!(output.stdout.is_empty(), "{args:?}");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.starts_with("error: "), "{stderr}");
    }
}

#[test]
fn publish_refuses_a_missing_item_before_anything_else() {
    let config = fixture_config("eu4-unpublished");
    let output = pdx_ws(&["publish", "--config", &config]);
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("run `pdx-ws init` in client mode first"),
        "{stderr}"
    );
}

#[test]
fn publish_without_a_session_exits_with_3() {
    let config = fixture_config("eu4");
    let output = pdx_ws(&["publish", "--config", &config]);
    assert_eq!(output.status.code(), Some(3));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("PDX_WS_STEAM_USERNAME is not set"),
        "{stderr}"
    );

    let output = Command::new(env!("CARGO_BIN_EXE_pdx-ws"))
        .args(["publish", "--config", &config])
        .env("PDX_WS_STEAM_USERNAME", "modder")
        .env_remove("PDX_WS_STEAM_SESSION")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(3));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("pdx-ws session export"), "{stderr}");
}

#[test]
fn publish_checks_only_the_selected_mods() {
    let config = fixture_config("multi");
    // `beta` has no item, so publishing every mod stops before any upload.
    let output = pdx_ws(&["publish", "--config", &config, "--fail-fast", "--json"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("error: mod `beta`: "), "{stderr}");

    // `alpha` alone gets as far as the missing credentials.
    let output = pdx_ws(&["publish", "--config", &config, "--mod", "alpha"]);
    assert_eq!(output.status.code(), Some(3));
}

#[test]
fn plan_shows_every_selected_mod() {
    let config = fixture_config("multi");
    let output = pdx_ws(&["plan", "--config", &config]);
    assert_eq!(output.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&output.stdout);
    let alpha = stdout.find("Mod `alpha`: Europa Universalis IV").unwrap();
    let beta = stdout.find("Mod `beta`: Hearts of Iron IV").unwrap();
    assert!(alpha < beta, "{stdout}");
}

#[test]
fn client_mode_checks_the_items_before_connecting() {
    // Both stop before connecting to Steam.
    let config = fixture_config("eu4-unpublished");
    let output = pdx_ws(&["publish", "--config", &config, "--mode", "client"]);
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("create it with `pdx-ws init`"), "{stderr}");

    let config = fixture_config("eu4");
    let output = pdx_ws(&[
        "publish",
        "--config",
        &config,
        "--mode",
        "client",
        "--allow-create",
    ]);
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("--allow-create is for steamcmd mode"),
        "{stderr}"
    );
}

#[test]
fn session_export_needs_a_user_name_without_a_terminal() {
    // stdout is a pipe here, so the session may go there; without --user and
    // without a terminal to ask on, it stops before installing steamcmd.
    let output = Command::new(env!("CARGO_BIN_EXE_pdx-ws"))
        .args(["session", "export"])
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("--user"), "{stderr}");
}

#[test]
fn help_lists_every_command() {
    let output = pdx_ws(&["--help"]);
    assert_eq!(output.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&output.stdout);
    for command in ["plan", "publish", "init", "session"] {
        assert!(stdout.contains(command), "--help does not list {command}");
    }
}

#[test]
fn version_matches_the_crate() {
    let output = pdx_ws(&["--version"]);
    assert_eq!(output.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(
        stdout.trim_end(),
        format!("pdx-ws {}", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn missing_command_is_a_usage_error() {
    let output = pdx_ws(&[]);
    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn plan_lists_the_localized_texts() {
    let output = pdx_ws(&["plan", "--config", &fixture_config("localized")]);
    assert_eq!(output.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains(
            "  Localized:      japanese, koreana, schinese (client mode only)\n    \
             japanese:     title ユニコードパッチ\n                  description in English\n    \
             koreana:      title in English\n                  description from \
             workshop/description.koreana.bbcode (24 of 8000 bytes)\n    | [b]한국어[/b] 설명\n    \
             schinese:     title 统一码补丁\n                  description from \
             workshop/description.schinese.md (44 of 8000 bytes)\n    | [h1]简介[/h1]\n    | \
             支持[b]中文[/b]文本。\n"
        ),
        "{stdout}"
    );

    let output = pdx_ws(&["plan", "--config", &fixture_config("localized"), "--json"]);
    let plan: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let localized = &plan["mods"][0]["metadata"]["localized"];
    assert_eq!(localized[2]["language"], "schinese");
    assert_eq!(
        localized[2]["description_source"],
        "workshop/description.schinese.md"
    );
    assert_eq!(localized[1]["title"], serde_json::Value::Null);
}

#[test]
fn steamcmd_publish_warns_that_it_leaves_the_localized_texts_out() {
    let output = pdx_ws(&["publish", "--config", &fixture_config("localized")]);
    // No credentials, so it stops before installing steamcmd.
    assert_eq!(output.status.code(), Some(3));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains(
            "warning: the mod at `.`: steamcmd mode cannot set the localized titles and \
             descriptions (japanese, koreana, schinese), so Steam keeps the ones it has; send \
             them with `pdx-ws publish --mode client`"
        ),
        "{stderr}"
    );
}

/// The `eu4-unpublished` fixture in a scratch folder, with
/// `client_content = false` and a plugin folder in the mod.
fn texts_only_with_plugin() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let fixture = format!(
        "{}/tests/fixtures/eu4-unpublished",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::copy(
        format!("{fixture}/descriptor.mod"),
        dir.path().join("descriptor.mod"),
    )
    .unwrap();
    let config = std::fs::read_to_string(format!("{fixture}/workshop.toml")).unwrap();
    std::fs::write(
        dir.path().join("workshop.toml"),
        format!("{config}client_content = false\n"),
    )
    .unwrap();
    std::fs::create_dir_all(dir.path().join("anvil/my-plugin")).unwrap();
    std::fs::write(dir.path().join("anvil/my-plugin/plugin.toml"), "").unwrap();
    dir
}

#[test]
fn texts_only_init_refuses_a_plugin_folder_before_connecting() {
    let dir = texts_only_with_plugin();
    let config = dir.path().join("workshop.toml");
    let output = pdx_ws(&["init", "--config", config.to_str().unwrap()]);
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("the published copy has `anvil/`"),
        "{stderr}"
    );
    assert!(!stderr.contains("Creating the Workshop item"), "{stderr}");
    let descriptor = std::fs::read_to_string(dir.path().join("descriptor.mod")).unwrap();
    assert!(!descriptor.contains("remote_file_id"), "{descriptor}");
}

#[test]
fn plan_says_when_client_mode_sends_texts_only() {
    let dir = texts_only_with_plugin();
    let config = dir.path().join("workshop.toml");
    let config = config.to_str().unwrap();
    let text = pdx_ws(&["plan", "--config", config]);
    assert_eq!(text.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&text.stdout);
    assert!(
        stdout.contains("Client mode:    texts, tags and preview only (client_content = false)"),
        "{stdout}"
    );
    let json = pdx_ws(&["plan", "--config", config, "--json"]);
    let plan: serde_json::Value = serde_json::from_slice(&json.stdout).unwrap();
    assert_eq!(plan["mods"][0]["client_content"], false);

    let default = pdx_ws(&["plan", "--config", &fixture_config("eu4")]);
    assert!(!String::from_utf8_lossy(&default.stdout).contains("Client mode:"));
}
