use std::net::SocketAddr;

use crate::config::{BalanceAlgorithm, Config};

use rlb_core::{
    balancer::{Balancer, RoundRobin},
    host::Host,
};

pub struct ActiveConnection<'a> {
    host: &'a Host, // mark that Host stays alive till Connection using it's addr
}

impl ActiveConnection<'_> {
    pub fn addr(&self) -> SocketAddr {
        self.host.addr
    }
}

impl Drop for ActiveConnection<'_> {
    fn drop(&mut self) {
        self.host.connection_closed();
    }
}

pub struct Manager {
    hosts: Vec<Host>,
    balancer: Box<dyn Balancer>,
    tcp_nodelay: bool,
}

pub enum ManagerErr {
    UnsupportedAlgorithm,
    WroungConfig,
}

impl Manager {
    pub fn from_config(config: &Config) -> Result<Manager, ManagerErr> {
        let hosts: Vec<Host> = config
            .backends
            .iter()
            .map(|b| Host::new(b.addr, b.weight))
            .collect();

        let balancer: Box<dyn Balancer> = match &config.algorithm {
            BalanceAlgorithm::RoundRobin => Box::new(RoundRobin::default()),
            _ => {
                return Err(ManagerErr::UnsupportedAlgorithm);
            }
        };

        Ok(Manager {
            hosts,
            balancer,
            tcp_nodelay: config.tcp_nodelay,
        })
    }

    pub fn hosts(&self) -> &[Host] {
        &self.hosts
    }

    pub fn is_tcp_nodelay_enabled(&self) -> bool {
        self.tcp_nodelay
    }

    pub fn pick(&self) -> Option<ActiveConnection<'_>> {
        let host = self.balancer.select(self.hosts())?;
        host.connection_opened(); // +1
        Some(ActiveConnection { host })
    }
}
