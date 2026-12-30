use std::{
    net::SocketAddr,
    sync::atomic::{AtomicBool, AtomicUsize, Ordering},
};

#[derive(Debug)]
pub struct Host {
    /// static fields:
    pub addr: SocketAddr,
    pub weight: u32,
    /// dynamic fields:
    healthy: AtomicBool,
    active_con: AtomicUsize,
}

impl Host {
    pub fn new(addr: SocketAddr, weight: u32) -> Self {
        Self {
            addr: addr,
            weight: weight,
            healthy: AtomicBool::new(true),
            active_con: AtomicUsize::new(0),
        }
    }

    pub fn is_healthy(&self) -> bool {
        self.healthy.load(Ordering::Relaxed)
    }

    pub fn set_healthy(&self, state: bool) {
        self.healthy.store(state, Ordering::Relaxed);
    }

    pub fn active_connections(&self) -> usize {
        self.active_con.load(Ordering::Relaxed)
    }

    pub fn connection_opened(&self) {
        self.active_con.fetch_add(1, Ordering::Relaxed);
    }
    pub fn connection_closed(&self) {
        self.active_con.fetch_sub(1, Ordering::Relaxed);
    }
}
