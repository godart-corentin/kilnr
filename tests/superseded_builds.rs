use kilnr::ops_runtime::{mark_superseded, run_cancellable, superseding_push, Run};
use serde_json::{json, Value};
use std::fs;
use std::path::Path;
use std::process::Command;
use std::thread;
use std::time::Duration;

const MAIN: &str = "refs/heads/main";

fn push(id: &str, reference: &str) -> Value {
    json!({"id":id,"project":"app","type":"ci","ref":reference,"old_sha":"a","new_sha":"b"})
}

fn queue(root: &Path, job: &Value) {
    let name = format!("{}.json", job["id"].as_str().unwrap());
    fs::write(root.join(name), job.to_string()).unwrap();
}

#[test]
fn newest_push_of_the_same_branch_supersedes() {
    let incoming = tempfile::tempdir().unwrap();
    queue(incoming.path(), &push("2", "refs/heads/topic"));
    queue(incoming.path(), &push("3", "refs/heads/topic"));
    fs::write(incoming.path().join("partial.tmp"), "{").unwrap();
    assert_eq!(
        superseding_push(&push("1", "refs/heads/topic"), incoming.path(), MAIN),
        Some("3".into())
    );
}

#[test]
fn other_work_never_supersedes() {
    let incoming = tempfile::tempdir().unwrap();
    let older = push("0", "refs/heads/topic");
    let mut other_project = push("2", "refs/heads/topic");
    other_project["project"] = json!("other");
    let mut rerun = push("3", "refs/heads/topic");
    rerun["old_sha"] = json!("b");
    for job in [
        older,
        other_project,
        rerun,
        push("4", "refs/heads/elsewhere"),
    ] {
        queue(incoming.path(), &job);
    }
    assert_eq!(
        superseding_push(&push("1", "refs/heads/topic"), incoming.path(), MAIN),
        None
    );
}

#[test]
fn default_branch_releases_and_reruns_are_kept() {
    let incoming = tempfile::tempdir().unwrap();
    queue(incoming.path(), &push("2", MAIN));
    queue(incoming.path(), &push("3", "refs/heads/topic"));
    queue(incoming.path(), &push("4", "refs/tags/v1.0.0"));
    let mut release = push("1", "refs/tags/v1.0.0");
    release["type"] = json!("release");
    let mut rerun = push("1", "refs/heads/topic");
    rerun["old_sha"] = json!("b");
    for job in [push("1", MAIN), release, rerun] {
        assert_eq!(superseding_push(&job, incoming.path(), MAIN), None);
    }
}

#[test]
fn cancelling_kills_grandchildren_too() {
    let root = tempfile::tempdir().unwrap();
    let marker = root.path().join("survived");
    let mut command = Command::new("/bin/sh");
    command
        .args(["-c", "(sleep 2; touch \"$0\") & wait"])
        .arg(&marker);
    let outcome = run_cancellable(command, || Some("newer".into())).unwrap();
    assert_eq!(outcome, Run::Cancelled("newer".into()));
    thread::sleep(Duration::from_secs(3));
    assert!(!marker.exists());
}

#[test]
fn uncancelled_command_reports_its_exit_code() {
    let mut command = Command::new("/bin/sh");
    command.args(["-c", "exit 7"]);
    assert_eq!(run_cancellable(command, || None).unwrap(), Run::Exited(7));
}

#[test]
fn superseded_build_is_recorded_as_aborted() {
    let dir = tempfile::tempdir().unwrap();
    let status = json!({
        "state":"running",
        "started_at":"2026-01-01T00:00:00Z",
        "prepare":{"state":"success"},
        "pipeline":{"jobs":{
            "done":{"state":"success"},
            "busy":{"state":"running","started_at":"2026-01-01T00:00:00Z"},
            "next":{"state":"pending"}
        }}
    });
    fs::write(dir.path().join("status.json"), status.to_string()).unwrap();
    assert_eq!(mark_superseded(dir.path(), "new").unwrap(), ["busy"]);
    let saved: Value =
        serde_json::from_slice(&fs::read(dir.path().join("status.json")).unwrap()).unwrap();
    assert_eq!(saved["state"], "aborted");
    assert_eq!(saved["error"], "superseded by build new");
    assert_eq!(saved["prepare"]["state"], "success");
    assert_eq!(saved["pipeline"]["jobs"]["done"]["state"], "success");
    assert_eq!(saved["pipeline"]["jobs"]["busy"]["state"], "aborted");
    assert_eq!(saved["pipeline"]["jobs"]["next"]["state"], "skipped");
    assert!(saved["finished_at"].is_string());
}
