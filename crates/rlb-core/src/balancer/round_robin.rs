use std::sync::atomic::AtomicUsize;

use crate::balancer::Balancer;
use crate::balancer::Host;

#[derive(Debug, Default)]
pub struct RoundRobin {
    next: AtomicUsize,
}

/// Just a simple round-robin algo.
///
/// Distributing ingress traffic requests one by one in a repeating loop: A → B → C → A.
impl Balancer for RoundRobin {
    fn select<'a>(&self, hosts: &'a [Host]) -> Option<&'a Host> {
        if hosts.is_empty() {
            return None;
        }

        let len = hosts.len();

        for _ in 0..len {
            // increment here, and remember it for next entry
            let idx = self.next.fetch_add(1, std::sync::atomic::Ordering::Relaxed) % len;

            if hosts[idx].is_healthy() {
                return Some(&hosts[idx]);
            }
        }

        None // no host is healthy
    }
}
