use final_project::{TaskError, TaskStore};
use std::fs;
use std::path::PathBuf;

fn tmp_path(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("final_project_{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    dir.join(format!("{name}.txt"))
}

#[test]
fn test_add_complete_remove() {
    let mut store = TaskStore::new();
    let id = store.add("belajar rust").unwrap();
    assert_eq!(store.list().len(), 1);
    assert!(!store.list()[0].done);

    store.complete(id).unwrap();
    assert!(store.list()[0].done);

    store.remove(id).unwrap();
    assert!(store.list().is_empty());
}

#[test]
fn test_reject_empty_title() {
    let mut store = TaskStore::new();
    assert!(matches!(store.add("   "), Err(TaskError::EmptyTitle)));
}

#[test]
fn test_not_found() {
    let mut store = TaskStore::new();
    assert!(matches!(store.complete(99), Err(TaskError::NotFound(99))));
    assert!(matches!(store.remove(99), Err(TaskError::NotFound(99))));
}

#[test]
fn test_clear_done_and_stats() {
    let mut store = TaskStore::new();
    let a = store.add("a").unwrap();
    let _b = store.add("b").unwrap();
    store.complete(a).unwrap();
    assert_eq!(store.stats(), (1, 2));
    let removed = store.clear_done();
    assert_eq!(removed, 1);
    assert_eq!(store.stats(), (0, 1));
}

#[test]
fn test_persistence_round_trip() {
    let path = tmp_path("persist");
    let _ = fs::remove_file(&path);

    let mut store = TaskStore::load(&path).unwrap();
    let id = store.add("task 1").unwrap();
    store.complete(id).unwrap();
    store.save().unwrap();

    let mut store2 = TaskStore::load(&path).unwrap();
    assert_eq!(store2.list().len(), 1);
    assert_eq!(store2.list()[0].title, "task 1");
    assert!(store2.list()[0].done);

    let id2 = store2.add("task 2").unwrap();
    assert_eq!(id2, id + 1); // next id preserved

    let _ = fs::remove_file(&path);
}

#[test]
fn test_invalid_file_format() {
    let path = tmp_path("invalid");
    fs::write(&path, "garbage\n").unwrap();
    assert!(TaskStore::load(&path).is_err());
    let _ = fs::remove_file(&path);
}
