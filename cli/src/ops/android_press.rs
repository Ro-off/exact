//! `exact press android`: a development build answers `dumpsys activity <record> press` by
//! running the press through the element's accessibility node (LLP 1114.008).
use exact_diag::{ids, Applicability, Diagnostic, Fix, Id};
use exact_op::{Outcome, Request};
use exact_session::test_driver::{ambiguous_action, disabled_action, unoffered_action};
use serde_json::json;
use std::process::Command;

pub(super) fn run(request: &Request) -> Outcome {
    pressed(request).unwrap_or_else(|refused| Outcome::refused(vec![*refused]))
}

type Refusal = Box<Diagnostic>;

fn refusal(id: Id, message: impl Into<String>) -> Refusal {
    let title = format!("Read the rule for {}", id.name);
    let fix = Fix::command(title, Applicability::None, ["exact", "explain", id.name]);
    Box::new(Diagnostic::new(id, message).lost("Nothing ran.").fix(fix))
}

fn pressed(request: &Request) -> Result<Outcome, Refusal> {
    if !request.cwd.join("app.contract").is_file() {
        let message = "no app.contract in the current directory";
        return Err(refusal(ids::SESSION_NO_APP, message));
    }
    let package = exact_android_tool::app_package(&request.cwd)
        .map_err(|why| refusal(ids::SESSION_NO_APP, why))?;
    let target = request.target.as_deref().unwrap_or_default();
    let name = request.string("action");
    let activities = shell("dumpsys activity activities")?;
    let Some(activity) = in_front(&activities, &package) else {
        let message = format!("{package} is not in front on the Android device. Install its development build and open it");
        return Err(refusal(ids::SESSION_NOT_RUNNING, message));
    };
    let mut line = format!("dumpsys activity {activity} press {}", quoted(target));
    if let Some(name) = name {
        line.push(' ');
        line.push_str(&quoted(name));
    }
    answered(&shell(&line)?, target, name)?;
    let text = format!("pressed {target} in {package}\n");
    let result = json!({ "package": package, "through": "platform" });
    Ok(Outcome::new(result, text))
}

/// Runs one line in the shell of the device that `adb` selects.
fn shell(line: &str) -> Result<String, Refusal> {
    let sdk = exact_toolchain_api::android_sdk::root();
    let adb = sdk
        .map(|sdk| {
            let name = format!("adb{}", std::env::consts::EXE_SUFFIX);
            sdk.join("platform-tools").join(name)
        })
        .filter(|adb| adb.is_file())
        .unwrap_or_else(|| "adb".into());
    let failed = |why: String| {
        let message = format!("{why}. Connect one device or start one emulator, or name one of several in ANDROID_SERIAL");
        refusal(ids::SESSION_REFUSED, message)
    };
    let output = Command::new(&adb).args(["shell", line]).output();
    let output = output.map_err(|why| failed(format!("{}: {why}", adb.display())))?;
    if !output.status.success() {
        let why = String::from_utf8_lossy(&output.stderr);
        return Err(failed(why.trim().trim_end_matches('.').into()));
    }
    Ok(String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n"))
}

/// One word of the device's shell.
fn quoted(word: &str) -> String {
    format!("'{}'", word.replace('\'', r"'\''"))
}

/// The record of the package's activity in front. An app can have several activities, and
/// `dumpsys activity <package>` would press in each.
fn in_front<'a>(activities: &'a str, package: &str) -> Option<&'a str> {
    let resumed = activities
        .lines()
        .filter(|line| line.contains("ResumedActivity"));
    let mut records = resumed.filter_map(|line| line.split_once("ActivityRecord{"));
    records.find_map(|(_, record)| {
        let mut words = record.split_whitespace();
        let id = words.next()?;
        let ours = |word: &str| word.split_once('/').is_some_and(|(of, _)| of == package);
        words.any(ours).then_some(id)
    })
}

fn answered(dump: &str, target: &str, name: Option<&str>) -> Result<(), Refusal> {
    let mut lines = dump.lines().map(str::trim_start);
    let Some(answer) = lines.find_map(|line| line.strip_prefix("press ")) else {
        // The system waits a few seconds for the app, whose main thread may still run the press.
        if dump.contains("Failure while dumping the activity: java.io.IOException: Timeout") {
            let message = format!("the app did not answer the press of {target:?} in time. Read the screen before you press again");
            let late = refusal(ids::SESSION_REFUSED, message);
            return Err(Box::new(late.lost("The press may still run.")));
        }
        let message = "the installed app does not answer `exact press`. Install a development build, which `exact build android` makes without --profile";
        return Err(refusal(ids::SESSION_REFUSED, message));
    };
    let details: Vec<_> = lines
        .filter_map(|line| line.strip_prefix("press-detail "))
        .collect();
    let action = name.map_or_else(String::new, |name| format!(" action {name:?}"));
    let why = match (answer.trim_end(), name) {
        ("done", _) => return Ok(()),
        ("missing", _) => {
            let message = format!("no node carries the test id `{target}`");
            return Err(refusal(ids::SESSION_NO_TARGET, message));
        }
        ("hidden", _) => format!("press `{target}`: no screen reader reaches the element now"),
        ("unoffered", Some(name)) => unoffered_action(target, name, &details),
        ("ambiguous", Some(name)) => ambiguous_action(target, name),
        ("disabled", Some(name)) => disabled_action(target, name),
        ("disabled", None) => format!("{target:?} is disabled"),
        ("unpressable", _) => format!("{target:?} takes no press"),
        ("refused", _) => format!("{target:?}{action} was refused: {}", details.join(" ")),
        _ => format!("Android refused the press of {target:?}{action}"),
    };
    Err(refusal(ids::SESSION_REFUSED, why))
}
