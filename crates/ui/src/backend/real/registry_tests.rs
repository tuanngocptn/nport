use super::*;

/// Stands in for a `Tunnel`, which cannot be constructed without provisioning one.
struct Stub {
    subdomain: String,
    url: String,
}

impl Stub {
    fn new(subdomain: &str) -> Stub {
        Stub {
            subdomain: subdomain.to_owned(),
            url: format!("https://{subdomain}.nport.link"),
        }
    }
}

impl Described for Stub {
    fn url(&self) -> &str {
        &self.url
    }
    fn subdomain(&self) -> &str {
        &self.subdomain
    }
    fn expires_at(&self) -> i64 {
        1_786_000_000_000
    }
}

fn names(registry: &Registry<Stub>) -> Vec<String> {
    registry.list().into_iter().map(|s| s.subdomain).collect()
}

#[test]
fn a_tunnel_is_listed_once_it_is_inserted() {
    let registry = Registry::default();
    let (summary, _, displaced) = registry.insert(Stub::new("myapp"), 3000, None);
    assert!(displaced.is_none());
    assert_eq!(summary.url, "https://myapp.nport.link");
    assert_eq!(summary.local_port, 3000);
    assert_eq!(registry.list(), vec![summary]);
}

#[test]
fn inserting_the_same_subdomain_hands_back_what_it_replaced() {
    let registry = Registry::default();
    registry.insert(Stub::new("myapp"), 3000, None);
    let (summary, _, displaced) = registry.insert(Stub::new("myapp"), 4000, None);
    assert!(displaced.is_some(), "the replaced tunnel would have leaked");
    assert_eq!(summary.local_port, 4000);
    assert_eq!(registry.list().len(), 1);
    assert_eq!(registry.list()[0].local_port, 4000);
}

#[test]
fn a_pump_can_remove_its_own_tunnel_when_it_ends() {
    let registry = Registry::default();
    let (_, id, _) = registry.insert(Stub::new("myapp"), 3000, None);
    assert!(registry.remove_if("myapp", id).is_some());
    assert!(registry.list().is_empty());
}

#[test]
fn a_stale_pump_cannot_evict_the_tunnel_that_replaced_it() {
    let registry = Registry::default();
    let (_, old, _) = registry.insert(Stub::new("myapp"), 3000, None);
    let (_, new, _) = registry.insert(Stub::new("myapp"), 4000, None);
    assert!(registry.remove_if("myapp", old).is_none());
    assert_eq!(registry.list().len(), 1);
    assert!(registry.remove_if("myapp", new).is_some());
}

#[test]
fn ids_are_not_reused_between_tunnels() {
    let registry = Registry::default();
    let (_, first, _) = registry.insert(Stub::new("a"), 1, None);
    let (_, second, _) = registry.insert(Stub::new("b"), 2, None);
    registry.remove("a");
    let (_, third, _) = registry.insert(Stub::new("a"), 3, None);
    assert_ne!(first, second);
    assert_ne!(second, third);
    assert_ne!(first, third);
}

#[test]
fn removing_a_tunnel_that_is_not_running_is_none() {
    let registry: Registry<Stub> = Registry::default();
    assert!(registry.remove("nothing-here").is_none());
}

#[test]
fn removing_takes_it_out_of_the_list() {
    let registry = Registry::default();
    registry.insert(Stub::new("a"), 1, None);
    registry.insert(Stub::new("b"), 2, None);
    assert!(registry.remove("a").is_some());
    assert_eq!(names(&registry), vec!["b"]);
}

#[test]
fn the_list_is_ordered_by_subdomain() {
    let registry = Registry::default();
    for name in ["zeta", "alpha", "mid"] {
        registry.insert(Stub::new(name), 3000, None);
    }
    assert_eq!(names(&registry), vec!["alpha", "mid", "zeta"]);
}

#[test]
fn draining_empties_the_registry_and_returns_everything() {
    let registry = Registry::default();
    registry.insert(Stub::new("a"), 1, None);
    registry.insert(Stub::new("b"), 2, None);
    assert_eq!(registry.drain().len(), 2);
    assert!(registry.list().is_empty());
}
