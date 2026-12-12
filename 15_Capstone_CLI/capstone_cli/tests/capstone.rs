use capstone_cli::TaskList;

#[test]
fn test_add_list() {
    let mut list = TaskList::new();
    let id = list.add("belajar rust");
    assert_eq!(id, 1);
    assert_eq!(list.list().len(), 1);
    assert_eq!(list.list()[0].title, "belajar rust");
}

#[test]
fn test_complete_and_remove() {
    let mut list = TaskList::new();
    let id = list.add("task");
    assert!(list.complete(id));
    assert!(list.list()[0].done);
    assert!(list.remove(id));
    assert!(list.list().is_empty());
}
