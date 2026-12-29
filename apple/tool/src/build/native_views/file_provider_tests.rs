use super::*;

#[test]
fn provider_reads_only_its_sessions_picks_until_the_operation_ends() {
    let (dir, pkg) = dictionary_app();
    let root = root();
    let provider = dir.path().join("modules/dictionary/ios/Dictionary.swift");
    let swift_source = fs::read_to_string(&provider).unwrap() + &pkg.providers[0].bindings;
    fs::write(
        &provider,
        swift_source.replace("import ExactAppModules\n", ""),
    )
    .unwrap();
    run_file_provider(
        &dir,
        &provider,
        &root.join("apple/tool/tests/PickedFileTest.swift"),
    );
}

#[test]
fn vision_reads_labels() {
    let app = root().join("modules/packages/vision/tests");
    compile("ios", &packages_for(&app.join("labels"), "ios"));
    let pkg = packages_for(&app.join("labels"), "macos");
    let module = &pkg.providers[0];
    let dir = tempfile::tempdir().unwrap();
    let provider = dir.path().join("VisionProvider.swift");
    let mut source = module.bindings.clone();
    for file in &module.sources {
        source.push_str(&fs::read_to_string(file).unwrap());
    }
    fs::write(&provider, source.replace("import ExactAppModules", "")).unwrap();
    run_file_provider(&dir, &provider, &app.join("Read.swift"));
}

fn run_file_provider(dir: &tempfile::TempDir, provider: &Path, test: &Path) {
    use std::process::Command;
    let root = root();
    let sdk = root.join("modules/apple-runtime");
    let modules = dir.path().join("ExactModules.o");
    let program = dir.path().join("picked");
    let swift = || {
        let mut cmd = Command::new("xcrun");
        cmd.current_dir(dir.path())
            .args(["swiftc", "-swift-version", "6"]);
        cmd
    };
    assert!(swift()
        .args([
            "-parse-as-library",
            "-emit-module",
            "-emit-object",
            "-module-name",
            "ExactModules"
        ])
        .arg(sdk.join("ExactModules.swift"))
        .arg("-o")
        .arg(&modules)
        .status()
        .unwrap()
        .success());
    assert!(swift()
        .args(["-I", "."])
        .arg(modules)
        .arg(provider)
        .arg(sdk.join("ExactAppModules.swift"))
        .arg(sdk.join("ExactSDK.swift"))
        .arg(sdk.join("UnsafeInteger.swift"))
        .arg(sdk.join("ExactTemporaryFiles.swift"))
        .arg(sdk.join("ExactFileSnapshot.swift"))
        .arg(sdk.join("ExactPickedFiles.swift"))
        .arg(root.join("apple/image-pipeline/ExactAppFiles.swift"))
        .arg(root.join("apple/scene/PickedFiles.swift"))
        .arg(test)
        .arg("-o")
        .arg(&program)
        .status()
        .unwrap()
        .success());
    assert!(Command::new(program).status().unwrap().success());
}
