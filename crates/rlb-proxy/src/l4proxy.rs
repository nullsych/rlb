use std::sync::Arc;

use tokio::{
    io,
    net::{TcpListener, TcpStream},
};

use crate::manager::Manager;
use arc_swap::ArcSwap;

pub async fn run(listener: TcpListener, manager: Arc<ArcSwap<Manager>>) -> io::Result<()> {
    loop {
        // note: for now - only one listener. not scalable.
        let (client, peer) = match listener.accept().await {
            Ok(acc) => acc,
            Err(e) => {
                eprintln!("accept failed {e}");
                continue;
            }
        };

        // one task per one client, and each of them has clone of manager
        let manager = Arc::clone(&manager);
        tokio::spawn(async move {
            match handle(client, &manager).await {
                Ok(()) => {}
                // peer went away, not interesting
                Err(e)
                    if matches!(
                        e.kind(),
                        io::ErrorKind::ConnectionReset | io::ErrorKind::BrokenPipe
                    ) => {}
                Err(e) => eprintln!("{peer}: {e}"),
            }
        });
    }
}

async fn handle(mut client: TcpStream, manager: &ArcSwap<Manager>) -> io::Result<()> {
    let sp: Arc<Manager> = manager.load_full();

    let Some(active) = sp.pick() else {
        return Err(io::Error::other("woah, no healthy backend"));
    };

    let mut upstream = TcpStream::connect(active.addr()).await?;

    if sp.is_tcp_nodelay_enabled() {
        client.set_nodelay(true)?;
        upstream.set_nodelay(true)?;
    }

    // copies both directions until both sides are done
    io::copy_bidirectional(&mut client, &mut upstream).await?;

    Ok(())
}
