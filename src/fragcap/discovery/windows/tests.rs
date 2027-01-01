use super::*;
use crate::fragcap::discovery::tests::{GENERATION, NEXT, RECORD};

fn expect_change(discovery: &mut Discovery) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
    while !discovery.changed() {
        assert!(std::time::Instant::now() < deadline, "missing notification");
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}

fn publish(directory: &Path, id: &str) -> File {
    let lock = OpenOptions::new()
        .create_new(true)
        .write(true)
        .read(true)
        .share_mode(0)
        .open(directory.join(format!("{id}.lock")))
        .unwrap();
    fs::write(
        directory.join(format!("{id}.json")),
        RECORD.replace(GENERATION, id),
    )
    .unwrap();
    lock
}

#[test]
fn watch_before_start_and_reconcile_expiry_ambiguity_and_same_address_replacement() {
    let root = tempfile::tempdir().unwrap();
    let plugin = root.path().join("local/plugins/eso.private");
    fs::create_dir_all(plugin.join("runs")).unwrap();
    let mut discovery = Discovery::at(Some(plugin.clone()));
    assert!(matches!(discovery.scan(), Err(Status::Waiting)));
    let directory = plugin.join("discovery");
    owner::create_fixture(&directory);
    let first = publish(&directory, GENERATION);
    expect_change(&mut discovery);
    let descriptor = discovery.scan().unwrap();
    let file = plugin.join("runs/access.token");
    assert!(discovery.token_for(&descriptor).is_err());
    fs::write(&file, "A".repeat(48)).unwrap();
    assert!(discovery.token_for(&descriptor).is_ok());

    // Simulate a missed notification. Two live claims are never tie-broken.
    let next = publish(&directory, NEXT);
    assert!(matches!(discovery.scan(), Err(Status::Unavailable(_))));
    drop(first);
    assert!(discovery.token_for(&descriptor).is_err());
    let replacement = discovery.scan().unwrap();
    assert_eq!(replacement.port, descriptor.port);
    assert_eq!(replacement.generation, NEXT);
    assert!(discovery.token_for(&replacement).is_ok());
    fs::hard_link(&file, root.path().join("alias")).unwrap();
    assert!(discovery.token_for(&replacement).is_err());
    drop(next);
    assert!(matches!(discovery.scan(), Err(Status::Waiting)));
    assert!(directory.join(format!("{NEXT}.json")).is_file());
}

#[test]
fn observes_install_after_start_and_already_running_at_start() {
    let root = tempfile::tempdir().unwrap();
    let plugin = root.path().join("local/plugins/eso.private");
    fs::create_dir_all(plugin.parent().unwrap()).unwrap();
    let mut early = Discovery::at(Some(plugin.clone()));
    assert!(matches!(early.scan(), Err(Status::Waiting)));
    fs::create_dir(&plugin).unwrap();
    let directory = plugin.join("discovery");
    owner::create_fixture(&directory);
    let _lock = publish(&directory, GENERATION);
    expect_change(&mut early);
    let mut late = Discovery::at(Some(plugin));
    assert!(early.scan().unwrap() == late.scan().unwrap());
}

#[test]
fn only_published_complete_records_with_a_matching_live_witness_count() {
    let root = tempfile::tempdir().unwrap();
    let plugin = root.path().join("local/plugins/eso.private");
    fs::create_dir_all(&plugin).unwrap();
    let directory = plugin.join("discovery");
    owner::create_fixture(&directory);
    let mut discovery = Discovery::at(Some(plugin));
    let publication = directory.join(format!("{GENERATION}.json"));
    let temporary = publication.with_extension("tmp");
    fs::write(&temporary, RECORD).unwrap();
    assert!(matches!(discovery.scan(), Err(Status::Waiting)));
    fs::rename(temporary, &publication).unwrap();
    assert!(discovery.scan().is_err());
    let lock = publish(&directory, GENERATION);
    fs::write(&publication, "{").unwrap();
    assert!(discovery.scan().is_err());
    fs::write(&publication, RECORD).unwrap();
    assert!(discovery.scan().is_ok());
    for n in 0..63 {
        fs::write(directory.join(format!("{n}.tmp")), []).unwrap();
    }
    assert!(matches!(discovery.scan(), Err(Status::Unavailable(_))));
    drop(lock);
}

#[test]
fn an_unprotected_listing_with_a_busy_witness_is_untrusted() {
    let root = tempfile::tempdir().unwrap();
    let plugin = root.path().join("local/plugins/eso.private");
    let directory = plugin.join("discovery");
    fs::create_dir_all(&directory).unwrap();
    let _owner = publish(&directory, GENERATION);
    let mut discovery = Discovery::at(Some(plugin));
    assert!(matches!(discovery.scan(), Err(Status::Unavailable(_))));
}
