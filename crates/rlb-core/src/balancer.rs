mod round_robin;

pub use round_robin::RoundRobin;

use crate::host::Host;

pub trait Balancer: Send + Sync {
    fn select<'a>(&self, hosts: &'a [Host]) -> Option<&'a Host>;
}
