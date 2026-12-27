use fleet_coordinator::{FleetCoordinator, NodeStatus};

#[test]
fn reusing_a_task_id_replaces_the_old_load() {
    let mut f = FleetCoordinator::new();
    f.register("n", "a", 100, vec![]);
    f.assign_task("t", vec![], 60);
    assert_eq!(f.assign_task("t", vec![], 50), Some("n".into()));
    assert_eq!(f.utilization(), 50.0);
    assert_eq!(f.assign_task("t", vec![], 101), None);
    assert_eq!(f.utilization(), 50.0);
}

#[test]
fn huge_weights_and_capacities_do_not_overflow() {
    let mut f = FleetCoordinator::new();
    f.register("a", "a", u32::MAX, vec![]);
    f.register("b", "b", u32::MAX, vec![]);
    f.assign_task("t", vec![], 1);
    assert!(f.find_node(&[], u32::MAX).is_some());
    f.assign_task("u", vec![], u32::MAX);
    assert!(f.find_node(&[], u32::MAX).is_none());
    assert!((f.utilization() - 50.0).abs() < 0.001);
}

#[test]
fn registering_again_keeps_the_load_of_live_tasks() {
    let mut f = FleetCoordinator::new();
    f.register("n", "a", 100, vec![]);
    f.assign_task("t", vec![], 60);
    f.register("n", "b", 100, vec![]);
    assert_eq!(f.utilization(), 60.0);
}

#[test]
fn an_offline_node_gives_up_its_tasks() {
    let mut f = FleetCoordinator::new();
    f.register("n", "a", 100, vec![]);
    f.assign_task("t", vec![], 60);
    f.set_status("n", NodeStatus::Offline);
    assert_eq!(f.utilization(), 0.0);
}

#[test]
fn equal_loads_pick_the_smallest_id() {
    for _ in 0..50 {
        let mut f = FleetCoordinator::new();
        for id in ["c", "a", "b"] {
            f.register(id, "x", 10, vec![]);
        }
        assert_eq!(f.assign_task("t", vec![], 1), Some("a".into()));
    }
}
